---
name: new-gpui-app
description: Create a native macOS app in Rust with GPUI and GPUI Kit from a working template (cargo package, SQLite, build script, icon, snapshot script, headless UI tests, git). Use when the user wants to start a new Mac app in Rust or GPUI, or scaffold a GPUI project.
argument-hint: "<AppName> <bundle-id> [parent-folder]"
allowed-tools: Bash(*/new-app.sh *) Bash(git *) Bash(cargo *) Bash(./build.sh*) Bash(tools/*) Read Write Edit
---

# New GPUI app

The template builds, tests, and snapshots as is. The first build proves the
toolchain works before you write feature code.

## What the template is

One cargo package: the app as a library plus a thin `main.rs`, so tests and
the self-test use the same views. One dependency for the UI: `gpui-kit`,
which pins a GPUI release and re-exports GPUI, `gpui-component` (styled
controls and themes), and the Lucide icons.

```text
<AppName>/
  Cargo.toml             gpui-kit, rusqlite (bundled), serde; `driver` feature for agents
  Info.plist.in          bundle id, name, icon, minimum macOS
  Icon/AppIcon.icon      the app icon: Icon Composer file, JSON plus SVG layers
  build.sh               cargo build --release -> .app bundle -> codesign -> ~/Applications
  CLAUDE.md              build, check, code, and design rules for agents
  src/
    lib.rs               run modes (env vars and flags) at the top
    main.rs              calls run()
    app.rs               AppModel (all state and every change), actions, keys, menus, startup
    core.rs              rules with no UI, with unit tests
    store.rs             SQLite: path, APP_STORE override, migrations by user_version
    prefs.rs             small settings as JSON
    seed.rs              APP_SEED sample data for snapshots
    selftest.rs          --selftest: the real app on a /tmp store, PASS or FAIL per check
    ui/main_window.rs    TitleBar, Sidebar, list, detail
    ui/settings_window.rs  Settings: one tab per topic
    ui/theme.rs          accent colors on top of GPUI Kit's light and dark themes
    ui/grid.rs           the 4 px spacing scale, layout probes, grid overlay
  tests/app.rs           #[gpui_kit::test]: model and views in a headless window
  tools/
    env.sh               app name, CARGO_TARGET_DIR in ~/Library/Developer/<AppName>
    snap.sh              every page and Settings tab, light and dark, through the GPUI Kit driver
    drive.sh             start the app with the driver and send it one command at a time
    selftest.sh          the self-test on a fresh /tmp store
    grid-lint.sh         flags px() values and half-step helpers off the 4 px grid
    check_layout.rs      `cargo run --bin check-layout`: checks the layout files from snap.sh
    make_icon.sh         Icon/AppIcon.icon -> Resources/Assets.car + AppIcon.icns (actool)
    icon_review.sh       renders every icon look into one PNG (ictool)
```

## Steps

1. Check the toolchain:

   ```bash
   cargo --version            # stable Rust; GPUI tracks the latest stable
   xcode-select -p            # Xcode, for actool, ictool, and the Metal toolchain
   sw_vers -productVersion    # macOS 26 or later for the Icon Composer icon
   ```

   No Rust? `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y`.
   On macOS 15, set `LSMinimumSystemVersion` to 15 in `Info.plist.in` and
   use a flat `AppIcon.icns` instead of `make_icon.sh` (`app-icon` skill).

2. Pick the name (one UpperCamelCase word) and bundle id (reverse DNS). If
   `docs/BRIEF.md` exists, use its name. The crate name is derived:
   `DailyLog` becomes `daily_log`.

3. Run the script with the parent folder. It copies the template, fills in
   the names, runs `git init`, and commits. It keeps a folder that holds
   only a brief.

   ```bash
   "${CLAUDE_SKILL_DIR}/scripts/new-app.sh" Tasks com.yourname.tasks ~/Developer
   ```

4. Run the checks. The first build compiles GPUI and takes a few minutes;
   run it in the background. Later builds take seconds.

   ```bash
   cd ~/Developer/Tasks && source tools/env.sh
   cargo test                 # unit tests and headless UI tests
   tools/selftest.sh          # PASS per check, exit 0
   tools/snap.sh              # sample data, light and dark PNGs, no permissions needed
   ./build.sh --open          # release build, install, open
   ```

5. Look at the snapshots (`build-and-verify` skill).

6. If `docs/BRIEF.md` exists, rename `Item` and `Page` to the brief's main
   type and pages, and update `seed.rs`. Nothing else: features go through
   `improve-loop`, one story at a time. Test, snapshot, commit.

## Pinning

`gpui-kit` is pinned with `=`. GPUI is pre-1.0 and breaks its API between
releases. Upgrade on purpose: bump the version, run `cargo test` and
`tools/snap.sh`, and fix what moved, in one commit.

## Signing

`build.sh` signs with the first "Apple Development" certificate in the
keychain, or ad hoc without one. Permissions (Accessibility, Screen
Recording, Input Monitoring) are stored per signature and path. Ad hoc
builds ask again after every rebuild. Install to the same path every time.

## A CLI for agents

The template already lets an agent click, type, and screenshot the debug
build (`tools/drive.sh`). To let Claude Code, Codex, or scripts read and
change the app's data in a running release build, call the Skill tool with
`agent-cli`.

## When the build fails

- Read the first error. Later errors often come from it.
- `no method named when` or `font_semibold`: import the extension traits
  (`gpui_kit::prelude::FluentBuilder as _`, `gpui_kit::component::StyledExt as _`).
- Borrow errors around `cx`, `update`, or closures: call the Skill tool with `rust-gpui`.
- `InvalidKeystrokeError`: GPUI key names are `cmd-n`, `cmd-shift-z`, `cmd-enter`, `cmd-backspace`.

Done when `cargo test` and `tools/selftest.sh` pass, the snapshots show every
page in light and dark, the app opens from `~/Applications`, and the first
commit exists.
