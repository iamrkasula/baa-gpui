---
name: build-and-verify
description: Build a Rust and GPUI desktop app (macOS, Windows, Linux) from the command line, install it, check light and dark snapshots of every page, and check CI on the other platforms before calling a change done. Use after any UI code change, when a build fails, when the user asks to run, screenshot, or check the app, or to package it for other people.
allowed-tools: Bash(cargo *) Bash(gh run *) Read
---

# Build and verify

A change is done when six things are true:

1. The build finishes with no errors and no warnings.
2. `cargo test` passes.
3. You looked at the light and dark snapshots of every page you touched.
4. The snapshots match what the user story or reference screenshot asks for.
5. The grid checks pass (`layout-grid` skill).
6. Once pushed, CI is green on macOS, Windows, and Linux.

App not made from the `new-gpui-app` template? Map the commands below with
[existing-app.md](existing-app.md) first.

Do not report a UI change as done from the code alone. GPUI code that
compiles can still render an empty sidebar, a zero-height list, clipped
text, or unreadable dark mode.

## 1. Build

```bash
cargo build                 # debug, seconds after the first build
cargo xtask build           # release build, then install for this platform
cargo xtask build --open    # also restarts the app so the user sees the new build
```

`cargo xtask build` installs to `~/Applications/<App>.app` (macOS, signed),
`%LOCALAPPDATA%\Programs\<App>` with a Start menu entry (Windows), or
`~/.local/bin` with a `.desktop` entry (Linux).

Fix the first error first: later errors often come from it. Fix every
warning; an unused variable is often a value you forgot to use. A warning
that shows only on one platform comes from code behind `#[cfg]`: CI shows it.

Build output goes to `target/` in the repo. A repo in Dropbox, OneDrive, or
iCloud Drive syncs gigabytes of it: set `CARGO_TARGET_DIR` to a folder
outside, or keep the repo outside.

## 2. Snapshot

```bash
cargo xtask snap
# SNAPSHOT $(cargo xtask snap-dir)/all-light.png
# ...
# SNAPSHOT done $(cargo xtask snap-dir)/
```

`cargo xtask snap` builds the debug app with the `driver` feature, starts it
on a fresh test store with sample data (`APP_STORE`, `APP_SEED=1`), and
drives it over its stdin: for each mode, `appearance light|dark`, a click on each
page's button, a short wait for animations, and `screenshot`. The app asks
which pages exist (`<App> --pages`), so a new page shows up without editing
the script.

It needs no Screen Recording permission and never takes the foreground:
the GPUI Kit driver renders each frame offscreen (Metal, Direct3D, or
Vulkan). It works while someone uses the computer. Linux without a display
(CI, SSH) runs it under `xvfb-run -a`.

`PAGES=all,settings cargo xtask snap` limits the pages. `SIZE=1280x800` sets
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
cargo xtask grid-lint
cargo xtask check-layout
```

Both print PASS. On a FAIL, call the Skill tool with `layout-grid`.

## 4. Look

Open every PNG with the Read tool and check, in this order:

- Nothing is blank, clipped, or overlapping. Text fits. Lists show rows.
- Dark mode is readable. No fixed white or black surfaces.
- The page matches the story or the reference screenshot (layout, labels, order).
- Selected tabs and rows show as selected. A segmented control caught
  mid-animation means the wait before `screenshot` is too short.
- The `desktop-design` rules hold for this platform (`mac-design` on macOS): one accent, Lucide icons in one weight,
  text from the theme, empty states that invite the first action.

Describe what you see in one or two sentences per page in your report, and
name the PNG paths so the user can open them.

## 5. Interaction checks

Snapshots show state, not behavior. Run `cargo test` and
`cargo xtask selftest`, and add a test for each new action (`test-gpui-app`
skill). To try a flow by hand, drive the debug build:

```bash
cargo xtask drive start
cargo xtask drive 'click label:"New Item"'
cargo xtask drive 'type Buy milk'
cargo xtask drive 'screenshot after.png'
cargo xtask drive stop
```

An element the driver cannot find needs an id plus `.test_support()`, or a
role and label (`test-gpui-app` skill).

Do not take full-screen captures to check your app: they show the user's
other windows.

## 6. Commit

When the build is clean and the snapshots look right, commit with a message
that says what the user can now do: "Add tasks from the quick-add panel",
not "Update views".

## 7. The other platforms

You can only run the platform you are on. CI
(`.github/workflows/ci.yml`) runs the tests, the self-test, the snapshots,
the grid checks, and packaging on macOS, Windows, and Linux. After a push:

```bash
gh run watch --exit-status                 # wait for the run
gh run download --name snapshots-windows-latest --dir ci-shots/windows
gh run download --name snapshots-ubuntu-latest --dir ci-shots/linux
```

Look at those PNGs as in step 4: fonts, the title bar with its menus and
window buttons, and spacing differ by platform. Keep `ci-shots/` out of git.

To give the app to other people (an installer, a signed and notarized
build, a package), read [packaging.md](packaging.md).

Done when the six conditions at the top hold and the change is committed.
