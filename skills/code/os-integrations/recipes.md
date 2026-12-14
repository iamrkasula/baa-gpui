# Integration recipes

Short shapes, each checked to compile on macOS 27 with the crate versions
named. Every AppKit and Carbon call runs on the main thread: inside GPUI's
`run` closure or an `update` on the main thread, never in
`background_spawn`.

## Contents

- Global hotkey
- Event tap
- Menu bar item
- Panel that keeps the other app in front
- Accessibility: move a window, paste
- Screen capture
- Clipboard history
- Launch at login
- URL scheme
- CLI and pings
- Driving the app

## Global hotkey

`global-hotkey = "0.11"`. No permission, and the key never reaches the front
app. Keep the manager alive for the life of the app.

```rust
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState, hotkey::{Code, HotKey, Modifiers}};

struct Hotkeys { _manager: GlobalHotKeyManager, show: u32 }
impl Global for Hotkeys {}

fn register_hotkeys(cx: &mut App) -> anyhow::Result<()> {
    let manager = GlobalHotKeyManager::new()?;
    let show = HotKey::new(Some(Modifiers::ALT), Code::Space);
    manager.register(show)?;                       // Err: another app owns the combo
    cx.set_global(Hotkeys { _manager: manager, show: show.id() });
    // Events arrive on a channel. Drain it on the main thread.
    cx.spawn(async move |cx| loop {
        cx.background_executor().timer(Duration::from_millis(50)).await;
        let _ = cx.update(|cx| {
            while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
                if event.id == cx.global::<Hotkeys>().show && event.state == HotKeyState::Pressed {
                    panel::toggle(cx);
                }
            }
        });
    })
    .detach();
    Ok(())
}
```

Show a failed `register` in Settings next to the shortcut, with the reason.

## Event tap

`core-graphics = "0.25"`, `core-foundation = "0.10"`. For hold-to-show and
modifier tricks. Needs Accessibility (Input Monitoring for `ListenOnly`).

```rust
use core_graphics::event::{CGEventTap, CGEventTapLocation, CGEventTapOptions, CGEventTapPlacement, CGEventType, CallbackResult};
use core_foundation::runloop::{CFRunLoop, kCFRunLoopCommonModes};

let tap = CGEventTap::new(
    CGEventTapLocation::Session,
    CGEventTapPlacement::HeadInsertEventTap,
    CGEventTapOptions::Default,                    // ListenOnly to watch without changing
    vec![CGEventType::KeyDown, CGEventType::FlagsChanged],
    |_proxy, kind, event| {
        // TapDisabledByTimeout: the callback was too slow. Re-enable and keep it short.
        CallbackResult::Keep                        // or Drop to swallow the key
    },
);
match tap {
    Ok(tap) => {
        let source = tap.mach_port().create_runloop_source(0).unwrap();
        CFRunLoop::get_main().add_source(&source, unsafe { kCFRunLoopCommonModes });
        tap.enable();
        std::mem::forget(tap);                      // or keep it in a global
    }
    Err(()) => { /* no Accessibility: show the permission row */ }
}
```

The callback runs on the main run loop. Send what it saw to the app over a
channel; do no work in it.

## Menu bar item

`tray-icon = "0.28"`. Build it inside `run` and keep it in a global.

```rust
use tray_icon::{Icon, TrayIcon, TrayIconBuilder, menu::{Menu, MenuEvent, MenuItem}};

struct Tray(TrayIcon);
impl Global for Tray {}

fn add_tray(cx: &mut App) {
    let menu = Menu::new();
    menu.append_items(&[
        &MenuItem::with_id("open", "Open Tasks", true, None),
        &MenuItem::with_id("quit", "Quit Tasks", true, None),
    ]).unwrap();
    let icon = Icon::from_rgba(template_rgba(), 36, 36).unwrap();    // black shape + alpha, @2x
    let tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_icon(icon)
        .with_icon_as_template(true)               // follows light, dark, and tinted menu bars
        .with_tooltip("Tasks")
        .build()
        .unwrap();
    cx.set_global(Tray(tray));
    // Drain MenuEvent::receiver() on the main thread, like the hotkey channel.
}
```

A live label (a timer) goes through `tray.set_title(Some("12:04"))`.

For a menu-bar-only app, set `LSUIElement` to `true` in `Info.plist.in` and
quit only from the menu, not when the last window closes.

## Panel that keeps the other app in front

A launcher or quick-add panel: a GPUI window that floats over every app and
does not activate yours.

```rust
let options = WindowOptions {
    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(None, size(px(640.), px(420.)), cx))),
    titlebar: None,
    kind: WindowKind::PopUp,
    focus: true,                     // false keeps keys in the other app
    is_movable: false,
    window_background: WindowBackgroundAppearance::Blurred,
    ..Default::default()
};
```

Close it on Escape and when it loses focus (`window.observe_window_activation`).
Show it in the same frame as the hotkey; load results after.

## Accessibility: move a window, paste

`accessibility-sys = "0.2"`, or `objc2-application-services` for typed
bindings. Check trust before every use:

```rust
let trusted = unsafe { accessibility_sys::AXIsProcessTrusted() };
```

Move a window: `AXUIElementCreateApplication(pid)`, read
`kAXFocusedWindowAttribute`, then `AXUIElementSetAttributeValue` with
`kAXPositionAttribute` and `kAXSizeAttribute` (values from
`AXValueCreate(kAXValueTypeCGPoint, ...)`). Every AX call can block on a hung
app: call it on a background thread with a timeout
(`AXUIElementSetMessagingTimeout(element, 0.5)`), never in render.

Paste into the front app: write the clipboard, wait one run loop turn, post
Command-V.

```rust
use core_graphics::event::{CGEvent, CGEventFlags, CGEventTapLocation};
use core_graphics::event_source::{CGEventSource, CGEventSourceStateID};

cx.write_to_clipboard(ClipboardItem::new_string(text));
let source = CGEventSource::new(CGEventSourceStateID::HIDSystemState).unwrap();
for down in [true, false] {
    let event = CGEvent::new_keyboard_event(source.clone(), 9, down).unwrap();   // kVK_ANSI_V
    event.set_flags(CGEventFlags::CGEventFlagCommand);
    event.post(CGEventTapLocation::HID);
}
```

## Screen capture

`screencapturekit = "12"` wraps ScreenCaptureKit: `SCShareableContent` lists
displays and windows, `SCScreenshotManager` takes one image,
`SCStream` records. Needs Screen Recording. Run captures in
`background_spawn` and hand the frame to the UI as an `Arc<RenderImage>`.

For a one-off capture, `screencapture -x -l <window id> out.png` through
`std::process::Command` is shorter and needs the same permission.

## Clipboard history

`objc2-app-kit = { version = "0.3", features = ["NSPasteboard"] }`. Poll the
change count; read the clipboard only when it changes.

```rust
let count = unsafe { objc2_app_kit::NSPasteboard::generalPasteboard().changeCount() };
if count != self.last_count {
    self.last_count = count;
    if let Some(item) = cx.read_from_clipboard() { self.remember(item, cx); }
}
```

Poll every 0.5 s with a GPUI timer. Skip items marked
`org.nspasteboard.ConcealedType` (password managers).

## Launch at login

`objc2-service-management = { version = "0.3", features = ["SMAppService"] }`.
Works only from the signed `.app` in `/Applications` or `~/Applications`.

```rust
fn set_launch_at_login(on: bool) -> Result<(), String> {
    let service = unsafe { objc2_service_management::SMAppService::mainAppService() };
    let result = unsafe { if on { service.registerAndReturnError() } else { service.unregisterAndReturnError() } };
    result.map_err(|error| error.localizedDescription().to_string())
}
```

Read the state back with `service.status()` when Settings opens: the user
can turn it off in System Settings.

## URL scheme

In `Info.plist.in`:

```xml
<key>CFBundleURLTypes</key>
<array><dict>
  <key>CFBundleURLName</key><string>__BUNDLE_ID__</string>
  <key>CFBundleURLSchemes</key><array><string>tasks</string></array>
</dict></array>
```

In `run`, on the application before it runs:

```rust
let (urls_tx, urls_rx) = std::sync::mpsc::channel::<String>();
app.on_open_urls(move |urls| for url in urls { let _ = urls_tx.send(url); });
app.run(move |cx| {
    // ...
    cx.spawn(async move |cx| loop {
        cx.background_executor().timer(Duration::from_millis(100)).await;
        while let Ok(url) = urls_rx.try_recv() {
            let _ = cx.update(|cx| crate::urls::handle(&url, cx));
        }
    })
    .detach();
});
```

Map `tasks://action/<name>` to the same action table the menus use. Test:
`open 'tasks://action/new-item'`.

## CLI and pings

The app binary doubles as a CLI: `Tasks.app/Contents/MacOS/Tasks list` talks
to the running app over a Unix socket in the app's support folder, or reads
the SQLite file directly when the app is not running. Shapes and rules:
`agent-cli` skill.

## Driving the app

The GPUI Kit driver replaces a hand-written debug bridge: clicks, typing,
keys, screenshots, and window control from a script, in debug builds
(`test-gpui-app` skill). Add app-specific commands (status, probes) to the
agent CLI instead.
