---
name: desktop-design
description: Rules for one Rust and GPUI app that feels right on macOS, Windows, and Linux at once - what stays the same, what each platform changes (menus, title bar, shortcuts, button order, words, files), and how to check all three. Use when building or reviewing any window, menu, shortcut, dialog, or settings screen in an app that ships on more than one platform, or when the user asks how the app should look on Windows or Linux.
---

# Desktop design

GPUI draws every pixel itself, on every platform. That makes one design
easy, and one design that ignores the platform easy too. People notice the
platform's habits, not its pixels: where the menus are, which key copies,
which button is on the right, what a window's buttons do. Keep the app's
look the same everywhere, and follow each platform's habits.

For the Mac in depth, call the Skill tool with `mac-design`. Windows:
[windows.md](windows.md). Linux: [linux.md](linux.md).

## The same on every platform

- The layout: sidebar, list, detail, toolbar actions in the title bar.
- The look: GPUI Kit's theme with the app's accent, light and dark from the
  system, the 4 px grid, Lucide icons.
- Every action: an `actions!` type, a key binding, and a menu item.
- The words, except the few in the table below.

## What each platform changes

| | macOS | Windows | Linux (GNOME, KDE) |
| --- | --- | --- | --- |
| Menus | Menu bar at the top of the screen, app menu first (About, Settings, Services, Hide, Quit) | In the window: `AppMenuBar` in the title bar. File, Edit, View, Help | As Windows. GNOME apps often fold menus into one "hamburger" button; a title-bar menu is fine |
| Window buttons | Left: close, minimize, zoom (traffic lights) | Right: minimize, maximize, close | Right, as the desktop sets them |
| Primary modifier | Command (`cmd-`) | Control (`ctrl-`) | Control (`ctrl-`) |
| Settings | App menu > Settings…, Command-Comma | File > Settings (or Tools > Options), Control-Comma | File > Preferences or Settings, Control-Comma |
| Quit | App menu > Quit, Command-Q | File > Exit, Alt-F4 closes the window | File > Quit, Control-Q |
| Delete selected item | Command-Delete | Delete | Delete |
| Redo | Command-Shift-Z | Control-Y (Control-Shift-Z too) | Control-Shift-Z |
| Find next | Command-G | F3 | Control-G or F3 |
| Dialog buttons | Confirm on the right, Cancel left of it | Confirm left, Cancel right ("OK" "Cancel") | GNOME: Cancel left, confirm right; KDE: as Windows |
| Window close of the last window | App may keep running (Dock) | App quits | App quits |
| Data folder | `~/Library/Application Support/<App>` | `%APPDATA%\<App>` | `~/.local/share/<App>` |
| "Show in folder" | Reveal in Finder | Show in Explorer | Show in Files (file manager) |
| Trash | Move to Trash | Move to Recycle Bin | Move to Trash |

The template already does menus, window buttons, shortcuts, Settings, Quit,
Delete, and the data folder. Add the rest as the app grows.

GPUI Kit's `AlertDialog` puts Cancel first and the confirm button last on
every platform: right for macOS and GNOME. For a Windows build where the
order matters (a destructive confirm), build the footer with
`DialogFooter` and put the confirm button first behind
`#[cfg(target_os = "windows")]`.

## How to write platform code

- One `#[cfg(target_os = "...")]` per difference, at the smallest place:
  a binding, a menu item, a label. Never fork a whole view.
- Shortcuts: `shortcut!("n")` gives `cmd-n` or `ctrl-n`. Keys that differ
  in more than the modifier get one binding per platform:

  ```rust
  #[cfg(target_os = "macos")]
  cx.bind_keys([KeyBinding::new("cmd-backspace", DeleteItem, None)]);
  #[cfg(not(target_os = "macos"))]
  cx.bind_keys([KeyBinding::new("delete", DeleteItem, None)]);
  ```

- Labels that name a key: `tooltip_with_action("New Item", &NewItem, None)`
  shows each platform's own keys. Never write "⌘N" or "Ctrl+N" in text.
- Words that differ (Exit or Quit, Settings or Preferences, Finder or
  Explorer): one function in `core.rs` that returns the platform's word, with
  a test per platform.
- Paths: `store::support_dir()`, `std::env::temp_dir()`, and `dirs` for
  Documents and Downloads. Never `/tmp`, `~/Library`, or `C:\`.
- Opening a file or link: `cx.open_url(url)`, `cx.open_with_system(path)`,
  and `cx.reveal_path(path)`, which do the right thing on each platform. Never `open` or `xdg-open`.
- Fonts: GPUI Kit's theme picks the system UI font (SF Pro, Segoe UI,
  Cantarell or Noto Sans). Text widths differ by up to 10%: leave room, and
  truncate with a tooltip, never clip.

## Steps

1. List the screens the change touches.
2. For each, check the table above: menus, buttons, keys, words, paths.
   Each row is a pass or a `#[cfg]` to add.
3. Build and snapshot here (`build-and-verify` skill).
4. Push, and look at the CI snapshots from the two other platforms: the
   title bar with menus and window buttons, text that fits, dialogs with
   buttons in that platform's order.

Done when every row of the table that applies to the change holds on all
three platforms, and the CI snapshots of each look right.
