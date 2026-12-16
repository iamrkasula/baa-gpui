# Windows

What a GPUI app on Windows 10 and 11 does to feel at home. The template
covers the first four.

## Contents

- Title bar and menus
- Keys
- Files and install
- Notifications and the tray
- Words
- Checks

## Title bar and menus

- GPUI Kit's `TitleBar` draws minimize, maximize, and close on the right,
  and supports Snap Layouts on hover over maximize. Keep the title bar's
  drag area clear of controls except the menus and a few icon buttons.
- The menus sit at the left of the title bar (`AppMenuBar`): File, Edit,
  View, then the app's own, then Help. File ends with Exit. Settings goes
  under File, or Tools > Options in apps with a Tools menu.
- Alt opens the menus from the keyboard: the template's `AppMenuBar`
  handles Left, Right, and Escape inside them.
- A right-click context menu for every selectable thing, with the same
  actions as the menus.

## Keys

- Control is the primary modifier: `shortcut!("s")` is `ctrl-s`.
- Delete deletes the selection. F2 renames. F5 refreshes. Alt-F4 closes the
  window (the system handles it). Control-Y redoes; bind `ctrl-shift-z` too.
- F1 opens help, when the app has it.

## Files and install

- Data: `%APPDATA%\<App>` (roaming) from `dirs::data_dir()`. Caches:
  `%LOCALAPPDATA%\<App>` from `dirs::data_local_dir()`.
- `cargo xtask build` installs to `%LOCALAPPDATA%\Programs\<App>` with a
  Start menu shortcut, so Windows Search finds the app. No admin rights.
- The `.exe` carries the icon (`build.rs`, `Resources/AppIcon.ico`).
- Paths have backslashes and drive letters: build them with `Path::join`,
  and show them with `path.display()`.
- Two copies of the app write one SQLite file badly. Single-instance apps
  check a named mutex or a lock file in the data folder at launch.

## Notifications and the tray

- The notification area (tray) icon: `tray-icon` crate, same as the macOS
  menu bar item (`os-integrations` skill).
- Toast notifications: `notify-rust` (works on Windows, Linux, macOS) or
  `winrt-notification`. Only for something people asked to hear about.
- Start at login: the `auto-launch` crate writes the Run registry key. Off
  by default, a switch in Settings.

## Words

- Settings (Windows 11) or Options (older apps with Tools). Exit, not Quit.
- Folder, not directory. Recycle Bin, not Trash. File Explorer, not Finder.
- Sentence case everywhere, like the template.

## Checks

On a Windows computer or the CI snapshots:

- The title bar shows the menus on the left and three window buttons on the
  right, in light and dark.
- Segoe UI text fits every label and row.
- Every shortcut in a tooltip reads "Ctrl+…".
- The app appears in Start after `cargo xtask build`.

Done when the checks above pass on Windows.
