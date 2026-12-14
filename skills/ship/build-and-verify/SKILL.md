---
name: build-and-verify
description: Build a Rust and GPUI macOS app from the command line, install it, and check light and dark snapshots of every page before calling a change done. Use after any UI code change, when a build fails, or when the user asks to run, screenshot, or check the app.
allowed-tools: Bash(./build.sh*) Bash(cargo *) Bash(tools/*) Bash(open *) Read
---

# Build and verify

A change is done when five things are true:

1. The build finishes with no errors and no warnings.
2. `cargo test` passes.
3. You looked at the light and dark snapshots of every page you touched.
4. The snapshots match what the user story or reference screenshot asks for.
5. The grid checks pass (`layout-grid` skill).

App not made from the `new-gpui-app` template? Map the commands below with
[existing-app.md](existing-app.md) first.

Do not report a UI change as done from the code alone. GPUI code that
compiles can still render an empty sidebar, a zero-height list, clipped
text, or unreadable dark mode.

## 1. Build

```bash
source tools/env.sh       # PATH and CARGO_TARGET_DIR for this app
cargo build               # debug, seconds after the first build
./build.sh                # release build, installs ~/Applications/<AppName>.app
./build.sh --open         # also restarts the app so the user sees the new build
```

Fix the first error first: later errors often come from it. Fix every
warning; an unused variable is often a value you forgot to use.

`CARGO_TARGET_DIR` sits in `~/Library/Developer/<AppName>/target`, outside
the repo and outside Dropbox or iCloud Drive, which would try to sync
gigabytes of build output.

## 2. Snapshot

```bash
tools/snap.sh
# SNAPSHOT /tmp/<AppName>-shots/all-light.png
# ...
# SNAPSHOT done /tmp/<AppName>-shots
```

`snap.sh` builds the debug app with the `driver` feature, starts it on a
fresh test store with sample data (`APP_STORE`, `APP_SEED=1`), and drives
it over a socket: for each mode, `appearance light|dark`, a click on each
page's button, a short wait for animations, and `screenshot`. The app asks
which pages exist (`<App> --pages`), so a new page shows up without editing
the script.

It needs no Screen Recording permission and never takes the foreground:
the GPUI Kit driver renders each frame offscreen with Metal. It works while
the screen is locked or someone uses the Mac.

`PAGES=all,settings tools/snap.sh` limits the pages. `SIZE=1280x800` sets
the window size. A sheet, popover, or dialog needs its own step: add a
`click` that opens it and a `screenshot` after the Settings loop.

Never point `APP_STORE` at the user's real data.

### Seed data

Empty pages only show empty states. `src/seed.rs` fills an empty test store
when `APP_SEED=1` is set. Grow it with the app: 10 to 20 items with long and
short titles, dates in the past and future, every status, NULLs where a
field is optional, and only what a person can create in the app.

## 3. Check the grid

```bash
tools/grid-lint.sh
cargo run -q --bin check-layout -- /tmp/<AppName>-shots/*-layout.json
```

Both print PASS. On a FAIL, call the Skill tool with `layout-grid`.

## 4. Look

Open every PNG with the Read tool and check, in this order:

- Nothing is blank, clipped, or overlapping. Text fits. Lists show rows.
- Dark mode is readable. No fixed white or black surfaces.
- The page matches the story or the reference screenshot (layout, labels, order).
- Selected tabs and rows show as selected. A segmented control caught
  mid-animation means the wait before `screenshot` is too short.
- The `mac-design` rules hold: one accent, Lucide icons in one weight,
  text from the theme, empty states that invite the first action.

Describe what you see in one or two sentences per page in your report, and
name the PNG paths so the user can open them.

## 5. Interaction checks

Snapshots show state, not behavior. Run `cargo test` and
`tools/selftest.sh`, and add a test for each new action (`test-gpui-app`
skill). To try a flow by hand, drive the debug build:

```bash
tools/drive.sh start
tools/drive.sh 'click label:"New Item"'
tools/drive.sh 'type Buy milk'
tools/drive.sh 'screenshot /tmp/after.png'
tools/drive.sh stop
```

An element the driver cannot find needs an id plus `.test_support()`, or a
role and label (`test-gpui-app` skill).

Do not take full-screen captures to check your app: they show the user's
other windows.

## 6. Commit

When the build is clean and the snapshots look right, commit with a message
that says what the user can now do: "Add tasks from the quick-add panel",
not "Update views".

Done when the five conditions at the top hold and the change is committed.
