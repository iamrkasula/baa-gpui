---
name: test-gpui-app
description: Test a Rust and GPUI desktop app (macOS, Windows, Linux) at four levels, from unit tests and headless UI tests with #[gpui_kit::test] to an in-app self-test and the GPUI Kit driver that clicks, types, and screenshots the running app. Use when adding logic, fixing a bug, before a release, or when the user asks for tests, end-to-end checks, or "make sure it works".
---

# Test a GPUI app

Four levels, cheapest first. Each new story gets the cheapest level that
can prove its acceptance criteria. A bug fix starts with a test that fails.

| Level | Proves | Speed |
| --- | --- | --- |
| Unit tests (`#[test]` in `core.rs`, `db.rs`) | Rules, parsing, queries | Milliseconds |
| UI tests (`#[gpui_kit::test]` in `tests/`) | The model and real views: clicks, keys, typing, focus | Milliseconds |
| Self-test (`--selftest`) | The real app on a real file: menus, windows, the store on disk | Seconds |
| Driver (`cargo xtask drive`) and computer use | The running app as a person sees it; other apps, permissions | Seconds to minutes |

Snapshots (`build-and-verify` skill) prove how it looks. This skill proves
how it behaves.

## 1. Unit tests

Logic lives in modules with no GPUI types, so tests need no window.

```rust
#[test]
fn natural_dates() {
    let now = fixed_now();
    for (phrase, day_offset, hour) in [("tomorrow 9am", 1, Some(9)), ("next fri", 5, None)] {
        let parsed = parse_date(phrase, now).unwrap_or_else(|| panic!("{phrase}"));
        assert_eq!((parsed.day_offset, parsed.hour), (day_offset, hour), "{phrase}");
    }
}
```

- Fix the clock (pass `now`) and the store (`Store::in_memory()`) in every test.
- A parser that removes text from what the user typed needs at least 20
  negative rows: real titles that contain date words ("Watch Friday Night
  Lights").
- **Table tests** for anything with many cases. Keep the table in
  `docs/research/<topic>.md` too, and add a row there before changing behavior.

## 2. UI tests

`#[gpui_kit::test]` gives a `TestAppContext`: a headless app with a
deterministic clock. Build the model, open the real view in a test window,
and act through the UI.

```rust
use gpui_kit::component::Root;
use gpui_kit::test::TestWindowExt as _;
use tasks::shortcut;                           // the app crate: cmd- on macOS, ctrl- elsewhere

#[gpui_kit::test]
fn clicking_a_row_selects_it(cx: &mut TestAppContext) {
    let model = model(cx);                     // gpui_kit::init, actions, globals, an in-memory store
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| MainWindow::new(window, cx));
        Root::new(view, window, cx)            // dialogs and popovers need Root
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click("item-3", cx);            // by ElementId
        window.press(shortcut!("d"), cx);      // a key binding: cmd-d or ctrl-d
    });
    model.read_with(cx, |model, _| assert!(model.items().iter().all(|i| i.id != 3)));
}
```

- Register key bindings and action handlers in the test too
  (`app::bind_keys(cx)`): a button that dispatches an action does nothing
  without its handler.
- Typing: focus the input (`input.update(cx, |i, cx| i.focus(window, cx))`),
  then `cx.simulate_keystrokes("a b")` or `window.input("text", cx)`. Never
  set the model's text instead: that skips focus, and a field that never
  gets the keyboard still passes.
- Async work: `cx.run_until_parked()` runs every spawned task;
  `cx.executor().advance_clock(duration)` moves timers.
- A test that opens a window through `gpui_kit::open_window` gets it on the
  next tick. Prefer `add_window_view` in tests.
- Keep tests out of the real settings: `model()` calls
  `prefs::detach_for_tests()` first. Without it, `AppModel` loads the
  user's `prefs.json`, and any test that saves a preference writes it
  there (a real app got a test's startup SQL in its settings this way).

### Making elements findable

Tests and the driver find elements through GPUI Kit's observation:

- GPUI Kit components with an id (`Button::new("save")`, `Switch::new("starred")`)
  are found by id and label already.
- A plain `div` needs an id, then `.test_support()` as its last call:
  `h_flex().id("item-3").role(Role::ListItem).aria_label(title)...test_support()`.
- `.test_support()` changes the element type, so call it after every
  style and handler, and wrap it in a `div` if a parent needs `Styled`.
- Cells of a GPUI Kit `DataTable` are not observed; click them by
  position in the driver, and test them through the model.

## 3. Self-test

A launch flag that runs the same model methods the UI calls, on a real
file in the temp folder, prints PASS or FAIL per step, and exits 0 or 1:

```bash
cargo xtask selftest
# PASS New Item adds one item
# PASS the edit waits for Write Changes
# SELFTEST PASS 11 checks
```

Use it for what UI tests cannot reach: the store on disk, migrations from
an old file, triggers and constraints, the seed data. Always point it at
the temp folder. Never at the user's data.

Checks worth adding:

- Every action has a key binding and a menu item (walk `Menu` values
  from `set_menus` and the `KeyBinding` list).
- A database written by the previous release opens and migrates.
- **Smoke step**: start every background task, timer, and watcher for a few
  seconds, then print PASS. It catches panics on background threads.

## 4. Driver

The GPUI Kit driver controls the running debug build from inside its own
process: clicks, typing, keys, scrolling, drags, screenshots, recordings.
It never moves the pointer or takes the foreground. Build with the
`driver` feature; it starts only in debug builds and only when
`GPUI_KIT_DRIVER` is set.

```bash
cargo xtask drive start                       # fresh temp store with seed data
cargo xtask drive 'find role:button'          # what is on screen, with bounds
cargo xtask drive 'click label:"New Item"'
cargo xtask drive 'type Buy milk'
cargo xtask drive 'key cmd-s'                 # ctrl-s on Windows and Linux
cargo xtask drive 'click 650 205'             # window points, for cells and canvas
cargo xtask drive 'record start flow.mp4'     # needs ffmpeg
cargo xtask drive 'screenshot after.png'
cargo xtask drive stop
```

Selectors: `id:save`, `label:Save`, `role:button`, `within=sidebar`,
`nth=0`. An ambiguous selector fails and lists the matches; narrow it with
`within=` or `role:`. Every reply is one JSON line with `"ok"`.

The driver talks to the app over its stdin, which works on every platform;
`drive start` keeps a small relay running so each command reaches the same
app. The macOS menu bar, AppKit key equivalents, and input method
composition are outside the driver: test those through the action they
dispatch, or with computer use. The title-bar menus on Windows and Linux
are GPUI elements, so the driver can click them.

## Every platform

A test that passes here can fail elsewhere: a key binding behind `#[cfg]`,
a path, a font that measures wider. CI runs `cargo test`, the self-test,
and the snapshots on macOS, Windows, and Linux. A test that presses a
platform-only key (Delete, Command-Backspace) sits behind the same `#[cfg]`
as the binding.

## 5. Computer use

Last resort, for what only a person can do: a global shortcut in another
app, drag and drop from Finder, a permission prompt, the real menu bar.
See the `clone` skill for setup. Tell the user to keep off the mouse while
it runs. Capture your own window, never the full screen.

## Debug output

Write debug lines with `eprintln!` behind an environment flag
(`APP_DEBUG=1`). Panics print to stderr; run with `RUST_BACKTRACE=1` to see
where.

Done when every acceptance line of the story maps to a passing test,
self-test step, driver script, or a named manual check, and the bug fix has
a test that failed before the fix.
