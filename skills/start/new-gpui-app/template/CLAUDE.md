# __APP_NAME__

A native desktop app for macOS, Windows, and Linux, in Rust with GPUI and
GPUI Kit. It runs on the user's computer, with a local SQLite database and
no server.

## Layout

- `src/lib.rs` the app as a library, with the run modes (env vars and flags) at the top.
- `src/app.rs` `AppModel` (all app state and every change to it), actions, key bindings, menus, startup.
- `src/core.rs` rules and data types with no UI. Unit tests sit at its bottom.
- `src/store.rs` the SQLite database (rusqlite) and its migrations, in the platform's app data folder. `src/prefs.rs` small settings as JSON.
- `src/ui/` one file per window (`main_window.rs`, `settings_window.rs`), plus `theme.rs` (accent) and `grid.rs` (spacing, probes).
- `tests/app.rs` headless UI tests: the real model and views, clicks and typing, no display.
- `xtask/` the project tools, run as `cargo xtask <command>` on every platform. `cargo xtask` lists them.
- `Icon/AppIcon.icon` the app icon, an Icon Composer file. `cargo xtask icons` renders it to `Resources/` for each platform.
- `build.rs` puts the icon into the Windows `.exe`.
- `.github/workflows/ci.yml` tests, self-test, snapshots, grid checks, and packaging on macOS, Windows, and Linux.
- `docs/` the brief, the screen index, and the user stories, when they exist.

## Platforms

| | macOS | Windows | Linux |
| --- | --- | --- | --- |
| Install (`cargo xtask build`) | `~/Applications/__APP_NAME__.app`, signed | `%LOCALAPPDATA%\Programs\__APP_NAME__`, Start menu entry | `~/.local/bin`, `.desktop` entry |
| Data folder | `~/Library/Application Support/__APP_NAME__` | `%APPDATA%\__APP_NAME__` | `~/.local/share/__APP_NAME__` |
| Menus | the menu bar, app menu first | drawn in the title bar (`AppMenuBar`), Settings and Exit under File | as Windows, Quit under File |
| Primary modifier | Command (`cmd-`) | Control (`ctrl-`) | Control (`ctrl-`) |
| Icon | Icon Composer, Liquid Glass (actool) | `AppIcon.ico` in the `.exe` | `AppIcon.png` |

Linux needs these libraries to build: `libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev libfontconfig-dev libfreetype-dev libvulkan1` (Debian and Ubuntu names; CI installs them).

## Build and check

- Build and install: `cargo xtask build`. Add `--open` to restart the app with the new build. Fix every warning.
- Tests: `cargo test`. Logic goes in `core.rs` tests; behavior through views goes in `tests/app.rs` with `#[gpui_kit::test]`.
- Self-test (the real app on a temp store): `cargo xtask selftest`. Exit 0 when every check passes.
- After every UI change, take snapshots with sample data and look at them: `cargo xtask snap`.
  It writes `<page>-light.png` and `-dark.png` for every sidebar page, and `settings-<tab>-light.png` and `-dark.png` for every Settings tab, into the folder `cargo xtask snap-dir` prints. `PAGES=all,settings cargo xtask snap` limits the pages.
  It drives the debug build through the GPUI Kit driver: no Screen Recording permission, and the app stays in the background.
- Drive the running app by hand (click, type, screenshot): `cargo xtask drive start`, then `cargo xtask drive '<command>'`.
- Snapshots, seed data, and the self-test refuse to run without `APP_STORE`.
- Never test against the real database in the data folder.
- Then check the grid: `cargo xtask grid-lint` and `cargo xtask check-layout`. Both print PASS.
- A change is done when the build has no warnings, `cargo test` passes, the grid checks pass, and you looked at the light and dark snapshots.
- Push, then check CI: every platform green. Download the snapshot artifacts of the platforms you are not on and look at them.

## Code rules

- State lives in `AppModel`. Views read it and call its methods; they never write to the store. Each change ends with `cx.notify()`.
- Every action is an `actions!` type with a key binding and a menu item in `app.rs`.
- Shortcuts use `shortcut!("n")`: Command on macOS, Control elsewhere. Where the platforms disagree (Delete, Redo), bind each with `#[cfg(target_os = "macos")]`.
- Platform-only code sits behind `#[cfg(target_os = "...")]`, with a working path for the other two. Never call a macOS-only tool (`defaults`, `osascript`, `open`) without that guard.
- Paths come from `store::support_dir()` and `std::env::temp_dir()`, never `/tmp` or `~/Library`.
- Every element a test or the driver must find has an id and `.test_support()`, or is a GPUI Kit component with an id. Give rows `.role(...)` and `.aria_label(...)`.
- Slow work (file reads, queries over large tables, network) runs in `cx.background_spawn`, never in `render`.
- Long lists use `uniform_list` or GPUI Kit's `v_virtual_list`, not a `div` with one child per row.

## Design rules

- Use GPUI Kit components (`gpui_kit::component::*`) for controls: Button, Input, Switch, Sidebar, TabBar, Table, Empty. Only the accent is custom: `ui/theme.rs` (`DEFAULT_ACCENT`). People change it in Settings > Appearance. Light and dark follow the system.
- Colors come from `cx.theme()` and `Palette` (accent, accent_text, on_accent). Never hard-code a color, radius, or duration in a view.
- Compare accents: add `APP_ACCENT=<id>` before a run.
- Spacing comes from `Space` in `ui/grid.rs`, on a 4 px grid. Mark pages and cards with `.grid_area` and their parts with `.grid_probe`.
- Windows use `TitleBar::window_options()` and draw a `TitleBar`; the title sits in it. On Windows and Linux the title bar also holds the menus and the window buttons.
- Every action has a menu item and a keyboard shortcut. Tooltips name the shortcut with `tooltip_with_action`, so each platform shows its own keys.
- `Empty` for empty states. Lucide icons through `IconName`; icons outside the default set need `icon_assets!`.

## Skills

The baa-gpui plugin has a skill for each step: `desktop-design`, `mac-design`,
`design-system`, `layout-grid`, `ux-design`, `rust-gpui`, `os-integrations`,
`performance`, `design-kit`, `agent-cli`, `build-and-verify`,
`test-gpui-app`, `app-icon`, `user-stories`, and `improve-loop`. Use them.

## Git

- Commit after each working change, with a message that says what the user can now do.
