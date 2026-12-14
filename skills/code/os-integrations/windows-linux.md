# Windows and Linux

The same jobs as the macOS table in [SKILL.md](SKILL.md), on Windows and
Linux. Prefer the cross-platform crate when the SKILL.md table names one.
Platform code goes behind `#[cfg(target_os = "windows")]` or
`#[cfg(target_os = "linux")]`, with a working path for the others.

Windows APIs come from Microsoft's `windows` crate: enable only the
features you call (`Win32_UI_WindowsAndMessaging`,
`Win32_UI_Input_KeyboardAndMouse`, ...). Linux has two display servers:
X11 lets an app see and move other windows; Wayland does not, by design.
Check `std::env::var("WAYLAND_DISPLAY")` and degrade on Wayland.

## Contents

- Global shortcuts and key capture
- Other apps' windows
- Paste into the front app
- Tray and menu bar
- Panels that keep the other app in front
- Screen capture
- Clipboard history
- Launch at login
- URL schemes
- Notifications
- Signing and permissions

## Global shortcuts and key capture

| | Windows | Linux |
| --- | --- | --- |
| A key combo | `global-hotkey` (`RegisterHotKey` inside) | `global-hotkey` on X11. Wayland: the `org.freedesktop.portal.GlobalShortcuts` portal through `ashpd`, where the desktop supports it (KDE, GNOME 48+); the user confirms the keys |
| Hold-to-show, remapping | Low-level hook: `SetWindowsHookExW(WH_KEYBOARD_LL, ...)` | X11: `XRecord` through `x11rb`. Wayland: not possible for an app |

`global-hotkey` events arrive on its own channel: poll
`GlobalHotKeyEvent::receiver()` from a GPUI timer, as in recipes.md.

## Other apps' windows

| | Windows | Linux |
| --- | --- | --- |
| List | `EnumWindows`, `GetWindowTextW`, `IsWindowVisible` | X11: `_NET_CLIENT_LIST` and `_NET_WM_NAME` through `x11rb`. Wayland: not possible |
| Move, resize, focus | `SetWindowPos`, `SetForegroundWindow` (Windows limits stealing focus: call it while handling the user's hotkey) | X11: `_NET_MOVERESIZE_WINDOW`, `_NET_ACTIVE_WINDOW` client messages. Wayland: not possible; a window manager feature is a KWin script or GNOME extension, outside this app |

A window snapper or switcher on Linux supports X11 and says so on Wayland.

## Paste into the front app

- Windows: write the clipboard, then `SendInput` with Control down, V,
  V up, Control up. No permission.
- Linux X11: write the clipboard, then XTest (`x11rb` with the `xtest`
  extension) for Control-V. Wayland: the RemoteDesktop portal (`ashpd`),
  which asks the user; or put the text on the clipboard and tell the user
  to paste.

## Tray and menu bar

`tray-icon` on all three. On Linux it needs GTK and `libayatana-appindicator3-dev`
(or `libappindicator3-dev`) to build, and a GTK main loop: call
`gtk::init()` and run `gtk::main_iteration_do(false)` from a GPUI timer
every 50 ms. Plain GNOME shows no tray icons without the AppIndicator
extension: keep every action reachable from the main window.

## Panels that keep the other app in front

`WindowKind::PopUp` with `focus: false` works on Windows and X11. On
Wayland, GPUI's `layer_shell` support (wlr-layer-shell; KDE and wlroots
desktops, not GNOME) places overlays; elsewhere open a normal window.

## Screen capture

`xcap` lists monitors and windows and captures them on Windows and Linux
(X11, and Wayland through the screencast portal, which asks the user).
GPUI's `screen-capture` feature uses `scap` on Windows and Linux for live
streams.

## Clipboard history

- Windows: `AddClipboardFormatListener` and `WM_CLIPBOARDUPDATE`, or poll
  `GetClipboardSequenceNumber()` every 0.5 s like macOS `changeCount`.
- Linux: no change counter. Poll the clipboard contents (`arboard`) every
  0.5 s and compare a hash. On Wayland a background app cannot read the
  clipboard: history works only while the app has focus, unless the
  compositor supports `wlr-data-control`.
- Skip passwords: Windows marks them with the
  `ExcludeClipboardContentFromMonitorProcessing` format; Linux password
  managers set `x-kde-passwordManagerHint`.

## Launch at login

`auto-launch` on Windows (the Run key under
`HKCU\Software\Microsoft\Windows\CurrentVersion\Run`) and Linux
(`~/.config/autostart/<App>.desktop`). A switch in Settings, off by
default.

## URL schemes

`Application::on_open_urls` receives the URL on every platform, but the
scheme is registered differently:

- Windows: registry keys under `HKCU\Software\Classes\<scheme>` with
  `URL Protocol` and `shell\open\command` = `"<exe>" "%1"`. Write them at
  install (`cargo xtask build`) or first launch. The URL arrives as a
  command-line argument of a new process: forward it to the running copy
  (single-instance check, then the `agent-cli` socket) and exit.
- Linux: `MimeType=x-scheme-handler/<scheme>;` in the `.desktop` entry,
  `Exec=<exe> %u`, then `xdg-mime default <bundle-id>.desktop x-scheme-handler/<scheme>`.
  The URL arrives as an argument, as on Windows.

## Notifications

`notify-rust`. Windows needs an AppUserModelID for toasts to show the
app's name: a Start menu shortcut (which `cargo xtask build` makes) gives
one. Linux: any freedesktop notification server; GNOME and KDE have one.

## Signing and permissions

- Windows has no per-app privacy grants for keyboard hooks, window control,
  or screen capture. Antivirus tools may flag unsigned apps that install
  keyboard hooks: sign releases (`build-and-verify`, packaging.md).
- Linux on X11 has no grants. On Wayland, portals ask the user each time
  or once per app (screen capture, global shortcuts, remote input).
- Never run as administrator or root. Nothing in this table needs it.

Done when each integration works on the platforms the brief names, and
the app says what is missing on a platform that blocks it (Wayland).
