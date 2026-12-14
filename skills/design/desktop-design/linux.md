# Linux

What a GPUI app on Linux does to feel at home. GPUI runs on Wayland and X11
and renders with Vulkan. GNOME and KDE are the two desktops to test; others
follow one of them.

## Contents

- Title bar and menus
- Keys
- Files and install
- The desktop entry
- Notifications and the tray
- Words
- Checks

## Title bar and menus

- GPUI Kit's `TitleBar` draws its own window buttons (client-side
  decorations). GNOME shows only close by default; keep minimize and
  maximize available through the keyboard and double-click on the title bar.
- Menus sit in the title bar (`AppMenuBar`), as on Windows. File ends with
  Quit. GNOME apps often fold rare actions into one menu button at the right
  of the title bar; that is fine for an app with few menus.
- A right-click context menu for every selectable thing.

## Keys

- Control is the primary modifier: `shortcut!("q")` is `ctrl-q` for Quit.
- Delete deletes the selection. F2 renames. Control-Shift-Z redoes.
  Control-Comma opens Settings (Preferences in older apps).
- The Super key belongs to the desktop: never bind it.

## Files and install

- Data: `$XDG_DATA_HOME/<App>`, `~/.local/share/<App>` when unset, from
  `dirs::data_dir()`. Settings that are not data can go in
  `dirs::config_dir()` (`~/.config/<App>`).
- `cargo xtask build` installs the binary to `~/.local/bin`, the icon to
  `~/.local/share/icons/hicolor/512x512/apps/<bundle-id>.png`, and a
  `.desktop` entry to `~/.local/share/applications`.
- Building needs the system libraries listed in the template's
  `CLAUDE.md` (xkbcommon, wayland, xcb, fontconfig, vulkan).

## The desktop entry

The `.desktop` file makes the app show in the launcher with its name and
icon. Its `StartupWMClass` must equal the window's `app_id` (the bundle id,
set in `ui/main_window.rs`), or the dock shows a generic icon and a second
entry for the running app. `Icon=` names the icon file without its
extension.

## Notifications and the tray

- Notifications: `notify-rust` speaks the freedesktop notification protocol.
- Tray: the `tray-icon` crate uses StatusNotifierItem (KDE, and GNOME with
  the AppIndicator extension). Plain GNOME has no tray: never make the
  tray the only way into the app.
- Start at login: the `auto-launch` crate writes
  `~/.config/autostart/<App>.desktop`. Off by default.

## Words

- Quit, not Exit. Preferences or Settings: GNOME uses Preferences, KDE and
  newer apps Settings. Pick one.
- Files (the file manager), not Finder or Explorer. Trash.

## Checks

On a Linux computer, a VM, or the CI snapshots (`xvfb-run`, X11):

- The title bar shows the menus and the window buttons in light and dark.
- Cantarell or Noto Sans text fits every label and row.
- After `cargo xtask build`, the launcher shows the app with its icon, and
  the running window groups under that entry in the dock.
- Run once under Wayland and once under X11 when the app uses windows
  beyond the main one (panels, popups): their placement differs.

Done when the checks above pass on GNOME, and on KDE when the app targets it.
