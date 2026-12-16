---
name: new-gpui-app
description: Create a native desktop app for macOS, Windows, and Linux in Rust with GPUI and GPUI Kit from a working template (cargo workspace, SQLite, cargo xtask tools, icon, snapshots, headless UI tests, CI on all three platforms, git). Use when the user wants to start a new desktop app in Rust or GPUI, or scaffold a GPUI project.
argument-hint: "<AppName> <bundle-id> [parent-folder]"
allowed-tools: Bash(*/new-app.sh *) Bash(git *) Bash(cargo *) Read Write Edit
---

# New GPUI app

The template builds, tests, snapshots, and installs as is on macOS, Windows,
and Linux. The first build proves the toolchain works before you write
feature code.

## What the template is

A cargo workspace: the app (a library plus a thin `main.rs`, so tests and
the self-test use the same views) and `xtask/`, the project tools. One
dependency for the UI: `gpui-kit`, which pins a GPUI release and re-exports
GPUI, `gpui-component` (styled controls and themes), and the Lucide icons.
The tools are Rust, so the same `cargo xtask <command>` works in every
terminal on every platform.

```text
<AppName>/
  Cargo.toml             gpui-kit, rusqlite (bundled), serde, dirs; `driver` feature for agents
  build.rs               Windows: the icon into the .exe
  Info.plist.in          macOS: bundle id, name, icon, minimum macOS
  Icon/AppIcon.icon      the app icon: Icon Composer file, JSON plus SVG layers
  CLAUDE.md              platforms, build, check, code, and design rules for agents
  .cargo/config.toml     the `cargo xtask` alias
  .github/workflows/ci.yml  every check on macOS, Windows, and Linux
  src/
    lib.rs               run modes (env vars and flags) at the top
    main.rs              calls run()
    app.rs               AppModel (all state and every change), actions, shortcut!, menus, startup
    core.rs              rules with no UI, with unit tests
    store.rs             SQLite in the platform's data folder, APP_STORE override, migrations
    prefs.rs             small settings as JSON
    seed.rs              APP_SEED sample data for snapshots
    selftest.rs          --selftest: the real app on a temp store, PASS or FAIL per check
    ui/main_window.rs    TitleBar (menus on Windows and Linux), Sidebar, list, detail
    ui/settings_window.rs  Settings: one tab per topic
    ui/theme.rs          accent colors on top of GPUI Kit's light and dark themes
    ui/grid.rs           the 4 px spacing scale, layout probes, grid overlay
  tests/app.rs           #[gpui_kit::test]: model and views in a headless window
  xtask/src/
    package.rs           cargo xtask build: install the way each platform expects
    snap.rs              cargo xtask snap: every page and Settings tab, light and dark
    driver.rs            cargo xtask drive: the GPUI Kit driver over stdin, kept running between commands
    grid_lint.rs         cargo xtask grid-lint: px() values and half-steps off the 4 px grid
    check_layout.rs      cargo xtask check-layout: the layout files from snap
    icons.rs             cargo xtask icons / icon-review: PNG, ICO, and on macOS actool
```

| | macOS | Windows | Linux |
| --- | --- | --- | --- |
| `cargo xtask build` installs | `~/Applications/<App>.app`, signed | `%LOCALAPPDATA%\Programs\<App>`, Start menu | `~/.local/bin`, `.desktop` entry |
| Data folder | `~/Library/Application Support/<App>` | `%APPDATA%\<App>` | `~/.local/share/<App>` |
| Menus | menu bar | title bar (`AppMenuBar`) | title bar (`AppMenuBar`) |
| Shortcuts | `cmd-` | `ctrl-` | `ctrl-` |

## Steps

1. Check the toolchain:

   ```bash
   cargo --version            # stable Rust; GPUI tracks the latest stable
   ```

   No Rust? macOS and Linux: `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y`.
   Windows: `winget install Rustlang.Rustup`, plus Visual Studio Build
   Tools with "Desktop development with C++" (the MSVC linker and the
   Windows SDK).

   Per platform:
   - macOS: Xcode (`xcode-select -p`) for the Metal toolchain, `actool`, and
     Icon Composer. macOS 26 or later for the Liquid Glass icon; on macOS 15,
     set `LSMinimumSystemVersion` to 15 in `Info.plist.in`.
   - Linux (Debian, Ubuntu): `sudo apt-get install libxkbcommon-dev
     libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev
     libfontconfig-dev libfreetype-dev libvulkan1`. Fedora has the same
     libraries with `-devel` names.
   - Windows: nothing more.

2. Pick the name (one UpperCamelCase word) and bundle id (reverse DNS). If
   `docs/BRIEF.md` exists, use its name. The crate name is derived:
   `DailyLog` becomes `daily_log`.

3. Run the script with the parent folder. It copies the template, fills in
   the names, runs `git init`, and commits. It keeps a folder that holds
   only a brief. It runs in bash: Terminal on macOS and Linux, Git Bash on
   Windows.

   ```bash
   "${CLAUDE_SKILL_DIR}/scripts/new-app.sh" Tasks com.yourname.tasks ~/Developer
   ```

4. Run the checks. The first build compiles GPUI and takes a few minutes;
   run it in the background. Later builds take seconds.

   ```bash
   cd ~/Developer/Tasks
   cargo test                 # unit tests and headless UI tests
   cargo xtask selftest       # PASS per check, exit 0
   cargo xtask snap           # sample data, light and dark PNGs, no permissions needed
   cargo xtask build --open   # release build, install, open
   ```

5. Look at the snapshots (`build-and-verify` skill).

6. Push to GitHub when the user wants a remote. CI runs every check on the
   two platforms you are not on. Look at their snapshot artifacts too.

7. If `docs/BRIEF.md` exists, rename `Item` and `Page` to the brief's main
   type and pages, and update `seed.rs`. Nothing else: features go through
   `improve-loop`, one story at a time. Test, snapshot, commit.

## Pinning

`gpui-kit` is pinned with `=`. GPUI is pre-1.0 and breaks its API between
releases. Upgrade on purpose: bump the version, run `cargo test` and
`cargo xtask snap`, and fix what moved, in one commit.

## Signing

- macOS: `cargo xtask build` signs with the first "Apple Development"
  certificate in the keychain, or ad hoc without one. Permissions
  (Accessibility, Screen Recording, Input Monitoring) are stored per
  signature and path. Ad hoc builds ask again after every rebuild. Install
  to the same path every time.
- Windows: unsigned builds run on the computer that built them. Builds
  given to others need an Authenticode certificate, or SmartScreen warns
  (`build-and-verify` skill, packaging.md).
- Linux: no signing.

## A CLI for agents

The template already lets an agent click, type, and screenshot the debug
build (`cargo xtask drive`). To let Claude Code, Codex, or scripts read and
change the app's data in a running release build, call the Skill tool with
`agent-cli`.

## When the build fails

- Read the first error. Later errors often come from it.
- `no method named when` or `font_semibold`: import the extension traits
  (`gpui_kit::prelude::FluentBuilder as _`, `gpui_kit::component::StyledExt as _`).
- Borrow errors around `cx`, `update`, or closures: call the Skill tool with `rust-gpui`.
- `InvalidKeystrokeError`: GPUI key names are `cmd-n`, `ctrl-shift-z`,
  `cmd-enter`, `cmd-backspace`. Use `shortcut!("n")` for the primary
  modifier. `secondary-` does not parse in `KeyBinding::new`.
- Linux: `failed to run custom build command for wayland-backend` or
  `xkbcommon`: install the libraries in step 1.
- Windows: `NotAttempted("llvm-rc")` or a linker error: install Visual
  Studio Build Tools with the C++ workload, then open a new terminal.

Done when `cargo test` and `cargo xtask selftest` pass, the snapshots show
every page in light and dark, the app opens from its installed place, and
the first commit exists.
