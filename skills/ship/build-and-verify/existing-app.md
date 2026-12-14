# An app not made from the template

Map each template command to the app you have. Add what is missing, in this
order, each in its own commit.

| Template | What to find or add |
| --- | --- |
| `cargo xtask` | Copy `xtask/` and `.cargo/config.toml` from the template and set `NAME` and `BUNDLE_ID` in `xtask/src/main.rs`. Add `xtask` to the workspace members. |
| `cargo xtask build` | Builds `--release` and installs per platform: `<App>.app` with an `Info.plist`, signed (macOS); the `.exe` and a Start menu entry (Windows); the binary and a `.desktop` entry (Linux). |
| `cargo test` | Logic in a module without GPUI types, with `#[test]`s. Views tested with `#[gpui::test]` (plain GPUI) or `#[gpui_kit::test]`. |
| `cargo xtask snap` | Needs the GPUI Kit driver. On plain GPUI, see below. |
| `APP_STORE` | One environment variable that moves every file the app writes to a temp folder. Add it first: no test may touch real data. |
| `APP_SEED=1` | A function that fills an empty test store. |
| `--pages` | Prints one line per page (`page<TAB>id<TAB>title<TAB>container-id`). |

## Plain GPUI, without GPUI Kit

The GPUI Kit driver is the shortest way to snapshots: add `gpui-kit` with
its `driver` feature and open windows through `gpui_kit::open_window`.

Without it, two ways work:

1. **Offscreen in a test.** With GPUI's `test-support` feature,
   `VisualTestAppContext` (macOS) opens a real window at -10000, -10000 and
   `capture_screenshot(window)` returns an `image::RgbaImage` rendered with
   Metal. Save it with `image.save(path)`. Run it as a `[[bin]]` with
   `required-features`, not as a `#[test]`: AppKit needs the main thread.
2. **The real window.** Get the window number through `raw-window-handle`
   (`window.window_handle()` gives the `NSView`; its `window().windowNumber()`
   through `objc2-app-kit`) and run `screencapture -x -o -l <number> out.png`.
   This needs Screen Recording permission for the terminal, and a display
   that is awake (`caffeinate -u -t 2`).

## A menu bar utility or a single-instance app

A second copy cannot start while the first runs. Run snapshots and the
self-test against a test copy with its own bundle id and store, or send
them to the running copy as commands (`agent-cli` skill).
