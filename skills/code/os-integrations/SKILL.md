---
name: os-integrations
description: OS integrations for a Rust and GPUI app on macOS, Windows, and Linux, such as global hotkeys, menu bar and tray items, floating panels, window control, screen capture, clipboard, URL schemes, login items, notifications, a CLI, and the permission each one needs, through GPUI and cross-platform crates. Use when an app must reach outside its own window or control other apps.
---

# OS integrations

A desktop app is a set of entry points around the system, not one window.
This skill picks the API for each entry point, on each platform, and the
permission it costs. Start from the cross-platform table: one crate for
all three platforms beats three platform APIs.

- macOS code for every row: [recipes.md](recipes.md).
- Windows and Linux APIs, limits, and gotchas: [windows-linux.md](windows-linux.md).

## Cross-platform first

| Want | One API for macOS, Windows, Linux |
| --- | --- |
| Open a link, a file, or reveal a file | `cx.open_url`, `cx.open_with_system`, `cx.reveal_path` (GPUI) |
| File open and save dialogs | `cx.prompt_for_paths`, `cx.prompt_for_new_path` (GPUI) |
| Clipboard text | `cx.write_to_clipboard`, `cx.read_from_clipboard` (GPUI) |
| Links from scripts (`<app>://`) | `Application::on_open_urls` (GPUI); registration differs: see each platform |
| Global shortcut | `global-hotkey` (on Linux, X11 only: see windows-linux.md) |
| Menu bar item or tray icon | `tray-icon` |
| Notifications | `notify-rust` |
| Launch at login | `auto-launch` (on macOS, prefer `SMAppService` below) |
| Keep the computer awake | `keepawake` |
| System stats | `sysinfo` |
| Screenshot of a screen or window | `xcap`. For a live stream: `cx.screen_capture_sources()` with GPUI's `screen-capture` feature (add `gpui = { version = "=0.3.0", features = ["screen-capture"] }` next to `gpui-kit`) |
| Agent or script reads and changes data | The app binary as a CLI (`agent-cli` skill) |
| Light, dark changed | `window.observe_window_appearance` (GPUI) |

## macOS

GPUI covers windows, menus, the Dock, the clipboard, URLs, and file dialogs.
The rest goes through small crates or `objc2` bindings to Apple's
frameworks. Versions are the ones checked in December 2026; check docs.rs
before you add one.

| Want | API | Permission |
| --- | --- | --- |
| Global shortcut (key combo) | `global-hotkey` crate (Carbon `RegisterEventHotKey` inside) | None |
| Hold-to-show (hold Option, press Tab) or key remapping | Event tap: `core-graphics` `CGEventTap` | Accessibility |
| Watch keys without changing them (keystroke overlay) | Listen-only `CGEventTap` | Input Monitoring |
| List other apps' windows | `CGWindowListCopyWindowInfo` (`objc2-core-graphics`) | None (titles need Screen Recording) |
| Menu bar item | `tray-icon` crate (`NSStatusItem` inside) | None |
| Menu-bar-only app, no Dock icon | `LSUIElement = YES` in `Info.plist.in` | None |
| Spotlight-style panel that keeps the other app in front | GPUI window with `WindowKind::PopUp`, `focus: false` | None |
| Floating palette over the app's own window | `WindowKind::Floating` | None |
| Move and resize other apps' windows | `AXUIElement` (`accessibility-sys` or `objc2-application-services`) | Accessibility |
| Paste into the front app | `cx.write_to_clipboard`, then post Command-V with `CGEvent` | Accessibility |
| Screenshot, window thumbnails, recording | `screencapturekit` crate (`SCScreenshotManager`, `SCStream`) | Screen Recording |
| Clipboard history | Poll `NSPasteboard::generalPasteboard().changeCount()` (`objc2-app-kit`) every 0.5 s | None |
| Launch at login | `SMAppService::mainAppService().registerAndReturnError()` (`objc2-service-management`) | User approves once |
| Links from scripts, Stream Deck, Raycast | `CFBundleURLTypes` in `Info.plist.in` + `Application::on_open_urls` | None |
| Shortcuts app and Spotlight actions | App Intents need Swift: a small Swift extension target that opens the app's URLs. Most apps stop at URLs | None |
| Agent or script reads and changes data | The app binary as a CLI, talking to the running app (`agent-cli` skill) | None |
| Keep the Mac awake | `keepawake` crate (`IOPMAssertionCreateWithName` inside) | None |
| System stats | `sysinfo` crate, or `host_statistics64` through `libc` / `mach2` | None |
| Notifications | `objc2-user-notifications` (`UNUserNotificationCenter`); needs a signed `.app` with a bundle id | User approves once |
| Dock menu | `cx.set_dock_menu(items)` | None |
| Dock click with no window open | `Application::on_reopen` | None |
| Open a link or reveal a file | `cx.open_url(url)`, `cx.reveal_path(path)` | None |
| Light, dark, or the accent changed | `window.observe_window_appearance`, `Theme::sync_system_appearance` | None |
| Thermal pressure: slow down work | `cx.thermal_state()` | None |

Prefer the row with no permission when two rows solve the same job.

## Permissions

macOS asks for most of them. Windows asks for almost none (UAC only for
admin work, which a desktop app avoids). Linux on Wayland blocks some jobs
outright: global key capture, reading other windows, moving them. Design so
the app still works without the integration.

- Ask at the moment of use. Explain in one line what breaks without it.
  The exception: an app whose core job needs the permission (a window
  manager needs Accessibility) shows its permissions page on first launch.
- Show the state of every permission on one Settings page, with a button
  that opens the right pane:
  `x-apple.systempreferences:com.apple.preference.security?Privacy_Accessibility`
  (or `Privacy_ScreenCapture`, `Privacy_AllFiles`).
- The user grants it in System Settings, and nothing calls your app back.
  Check every 1 to 2 seconds while a permission is missing or a view that
  shows it is open. Otherwise check every 20 seconds, with a timer
  tolerance. Check once more right when such a view opens.
- Every `NS...UsageDescription` key (camera, microphone, Apple Events)
  must be in Info.plist before the first request, or the app crashes.

## Menu bar items, widgets, and snippets

- A menu bar item shows a menu, unless the feature is too complex for one.
  Its icon is a template image (`with_icon_as_template(true)` in
  `tray-icon`): a black shape with alpha, 18 pt tall. People can turn it
  off in Settings, and nothing is reachable only through it: the Dock menu
  and the main window offer the same actions. A status item that opens a
  custom window must work with the keyboard too.
- Widgets and App Intent snippets need Swift (WidgetKit, App Intents).
  Add them as a separate Swift target that reads the app's SQLite file
  read-only and opens the app's URLs. Skip them until the brief asks.
- Badge the Dock icon only with a count of unread notifications.

## Signing keeps grants (macOS)

macOS stores Accessibility and Screen Recording grants per code signature
and path. To keep them across rebuilds:

- Sign with one stable "Apple Development" certificate. Ad hoc signing asks
  again after every build.
- Install to the same path every time (`/Applications/<App>.app` or
  `~/Applications/<App>.app`).
- No App Sandbox for apps that use Accessibility, event taps, or other
  apps' windows. The sandbox blocks them.
- `tray-icon`, `global-hotkey`, and every AppKit call run on the main
  thread. GPUI's `run` closure is on the main thread; create them there
  and keep the handles in a global, or they are dropped and vanish.
- After an install, refresh Launch Services so the Dock shows the new icon:
  `lsregister -f -R -trusted /Applications/<App>.app` (the tool lives in
  `/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/`).

If a grant looks on but the API fails, the signature changed. Remove the
app from the list in System Settings, add it again, restart the app.

## Make every feature reachable three ways

Each feature gets: an action with a menu item and a key binding, a URL
(`<app>://action/<name>`), and a CLI command (`agent-cli` skill). One table
maps the action name to the GPUI action, so a new action shows up in all
three at once. Add a self-test check that every row has a menu item, a key
binding, and a URL that round-trips. The URL also lets `test-gpui-app`
drive the feature from a script.

Done when every entry point in the brief's "System hooks" works from a
clean install, and Settings shows the state of every permission it needs.
