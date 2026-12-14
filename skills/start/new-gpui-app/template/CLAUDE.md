# __APP_NAME__

A native macOS app in Rust with GPUI and GPUI Kit. It runs on this Mac
only, with a local SQLite database and no server.

## Layout

- `src/lib.rs` the app as a library, with the run modes (env vars and flags) at the top.
- `src/app.rs` `AppModel` (all app state and every change to it), actions, key bindings, menus, startup.
- `src/core.rs` rules and data types with no UI. Unit tests sit at its bottom.
- `src/store.rs` the SQLite database (rusqlite) and its migrations. `src/prefs.rs` small settings as JSON.
- `src/ui/` one file per window (`main_window.rs`, `settings_window.rs`), plus `theme.rs` (accent) and `grid.rs` (spacing, probes).
- `tests/app.rs` headless UI tests: the real model and views, clicks and typing, no display.
- `build.sh` builds, signs, and installs `~/Applications/__APP_NAME__.app`.
- `Icon/AppIcon.icon` the app icon, an Icon Composer file. `build.sh` compiles it with `tools/make_icon.sh`; `tools/icon_review.sh` renders every look into one PNG.
- `docs/` the brief, the screen index, and the user stories, when they exist.

## Build and check

- Build and install: `./build.sh`. Add `--open` to restart the app with the new build. Fix every warning.
- Tests: `source tools/env.sh && cargo test`. Logic goes in `core.rs` tests; behavior through views goes in `tests/app.rs` with `#[gpui_kit::test]`.
- Self-test (the real app on a /tmp store): `tools/selftest.sh`. Exit 0 when every check passes.
- After every UI change, take snapshots with sample data and look at them: `tools/snap.sh`.
  It writes `/tmp/__APP_NAME__-shots/<page>-light.png` and `-dark.png` for every sidebar page, and `settings-<tab>-light.png` and `-dark.png` for every Settings tab. `PAGES=all,settings tools/snap.sh` limits the pages.
  It drives the debug build through the GPUI Kit driver: no Screen Recording permission, and the app stays in the background.
- Drive the running app by hand (click, type, screenshot): see `tools/drive.sh`.
- Snapshots, seed data, and the self-test refuse to run without `APP_STORE`.
- Never test against the real database in `~/Library/Application Support/__APP_NAME__/`.
- Then check the grid: `tools/grid-lint.sh` and `cargo run -q --bin check-layout -- /tmp/__APP_NAME__-shots/*-layout.json`. Both print PASS.
- A change is done when the build has no warnings, `cargo test` passes, the grid checks pass, and you looked at the light and dark snapshots.

## Code rules

- State lives in `AppModel`. Views read it and call its methods; they never write to the store. Each change ends with `cx.notify()`.
- Every action is an `actions!` type with a key binding and a menu item in `app.rs`.
- Every element a test or the driver must find has an id and `.test_support()`, or is a GPUI Kit component with an id. Give rows `.role(...)` and `.aria_label(...)`.
- Slow work (file reads, queries over large tables, network) runs in `cx.background_spawn`, never in `render`.
- Long lists use `uniform_list` or GPUI Kit's `v_virtual_list`, not a `div` with one child per row.

## Design rules

- Use GPUI Kit components (`gpui_kit::component::*`) for controls: Button, Input, Switch, Sidebar, TabBar, Table, Empty. Only the accent is custom: `ui/theme.rs` (`DEFAULT_ACCENT`). People change it in Settings > Appearance. Light and dark follow the Mac.
- Colors come from `cx.theme()` and `Palette` (accent, accent_text, on_accent). Never hard-code a color, radius, or duration in a view.
- Compare accents: add `APP_ACCENT=<id>` before a run.
- Spacing comes from `Space` in `ui/grid.rs`, on a 4 px grid. Mark pages and cards with `.grid_area` and their parts with `.grid_probe`.
- Windows use `TitleBar::window_options()` and draw a `TitleBar`; the title sits in it.
- Every action has a menu item and a keyboard shortcut.
- `Empty` for empty states. Lucide icons through `IconName`; icons outside the default set need `icon_assets!`.

## Skills

The bama-gpui plugin has a skill for each step: `mac-design`, `design-system`,
`layout-grid`, `ux-design`, `rust-gpui`, `os-integrations`, `performance`,
`design-kit`, `agent-cli`, `build-and-verify`, `test-gpui-app`, `app-icon`,
`user-stories`, and `improve-loop`. Use them.

## Git

- Commit after each working change, with a message that says what the user can now do.
