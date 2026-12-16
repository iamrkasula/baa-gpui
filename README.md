# baa-gpui: Build Any Desktop App, in Rust

Agent skills that take a native desktop app from idea to an installed app
on macOS, Windows, and Linux, written in Rust with [GPUI](https://www.gpui.rs) (the UI framework behind Zed) and
[GPUI Kit](https://gpui-kit.com). Local data in SQLite. No Xcode GUI.

A port of [BAMA](https://github.com/daveebbelaar/bama), which does the same
for Swift and SwiftUI. Same pipeline, same specs, same writing rules; every
stack-specific part rebuilt and tested on GPUI 0.3 and GPUI Kit 1.0.

**[Quick start](#quick-start) · [How it works](#how-it-works) · [Skills](#skills) · [Specs](#specs) · [Install](#install)**

## Quick start

Install the plugin (see [Install](#install)), then ask your agent:

```text
Clone my to-do app as a native desktop app in Rust and GPUI.
Screenshot every screen, write the user stories, and build milestone 1.
```

Not sure where to start? Type `/baa-gpui`. It looks at your project and
picks the next skill.

## How it works

1. **Clone.** Your agent opens the app you like and screenshots every
   screen. It writes a screen index.
2. **Plan.** It turns the screens into user stories with checkable
   acceptance criteria, in milestones.
3. **Build.** It builds one story per commit. Before each commit it runs
   the unit and headless UI tests, snapshots every page in light and dark
   mode through the GPUI Kit driver, and checks the layout grid.

What the template gives you on day one:

- One cargo package: the app as a library, a thin `main.rs`, and a
  `.app` bundle built, signed, and installed by `cargo xtask build`.
- `AppModel` with actions, key bindings, and menus; a sidebar window and a
  Settings window built from GPUI Kit; SQLite with migrations.
- `cargo test` with `#[gpui_kit::test]`: the real views in a headless
  window, with clicks, keys, and typing.
- `cargo xtask snap`: every page and Settings tab, light and dark, through
  the GPUI Kit driver. No Screen Recording permission; the app stays in
  the background.
- `cargo xtask drive`: click, type, and screenshot the running app from a
  script.
- A 4 px grid with a lint and a layout check that measures real bounds.
- An Icon Composer app icon, compiled with `actool`.

## Skills

| Stage | Skill | What it does |
| --- | --- | --- |
| Start | [`baa-gpui`](skills/start/baa-gpui/SKILL.md) | Router: finds where you are and calls the right skill |
| | [`app-brief`](skills/start/app-brief/SKILL.md) | Turns an idea into a one-page brief |
| | [`new-gpui-app`](skills/start/new-gpui-app/SKILL.md) | A working app from a template: cargo, GPUI Kit, SQLite, build script, tests, snapshots, git |
| Plan | [`research`](skills/plan/research/SKILL.md) | Parallel researcher agents: market, users, features, design, platform APIs |
| | [`clone`](skills/plan/clone/SKILL.md) | Screenshots every screen of any app with computer use or a browser, writes a screen index |
| | [`user-stories`](skills/plan/user-stories/SKILL.md) | A backlog with checkable acceptance criteria, in milestones |
| Code | [`rust-gpui`](skills/code/rust-gpui/SKILL.md) | Entities and contexts, render, actions and keys, async, lists, focus, and the borrow errors GPUI code meets |
| | [`os-integrations`](skills/code/os-integrations/SKILL.md) | Global hotkeys, menu bar, panels, window control, screen capture, URL schemes, permissions, through GPUI and `objc2` crates |
| | [`performance`](skills/code/performance/SKILL.md) | Measure, then fix: main thread, render cost, long lists, SQLite, images |
| | [`improve-architecture`](skills/code/improve-architecture/SKILL.md) | Finds hot spots as the app grows and refactors one step per commit |
| | [`agent-cli`](skills/code/agent-cli/SKILL.md) | Optional: the app binary as a CLI and MCP server, so Claude Code, Codex, and scripts can drive your app |
| Design | [`ux-design`](skills/design/ux-design/SKILL.md) | Names, flow, where each feature opens (inline, popover, dialog, window), words, and accessibility |
| | [`desktop-design`](skills/design/desktop-design/SKILL.md) | One app that feels right on macOS, Windows, and Linux: menus, title bar, shortcuts, dialogs, words |
| | [`mac-design`](skills/design/mac-design/SKILL.md) | The Mac's structure and behavior in GPUI: shell, title bar, menus, keyboard, type, dark mode |
| | [`design-system`](skills/design/design-system/SKILL.md) | An accent people pick in Settings on top of GPUI Kit's theme, then tokens and one rules page |
| | [`layout-grid`](skills/design/layout-grid/SKILL.md) | A 4 px grid with checks that fail on misalignment: a lint, layout probes, and an overlay |
| | [`design-kit`](skills/design/design-kit/SKILL.md) | Your own parts: theme overrides, token layers, type, icons, every part in every state, a gallery |
| | [`design-from-app`](skills/design/design-from-app/SKILL.md) | Rebuilds the look of an app you like from its screenshots, measured and compared pixel by pixel |
| | [`app-icon`](skills/design/app-icon/SKILL.md) | A Liquid Glass icon written as an Icon Composer file, checked in every look |
| Ship | [`build-and-verify`](skills/ship/build-and-verify/SKILL.md) | Build, install, snapshot every page in light and dark, look at them |
| | [`test-gpui-app`](skills/ship/test-gpui-app/SKILL.md) | Unit tests, headless UI tests, an in-app self-test, and the GPUI Kit driver |
| | [`improve-loop`](skills/ship/improve-loop/SKILL.md) | Works through the backlog one story per commit until a milestone is done |

## Specs

Not sure what to build? [specs/](specs/) has 12 build plans for small Mac
apps from the original BAMA: a window snapper, a window switcher, a
launcher, clipboard history, screenshots, a screen recorder, and more.
Copy one into an empty folder and tell your agent:

```text
Build the app in window-snapper.md with baa-gpui.
```

## Install

<details open>
<summary><b>Claude Code</b></summary>

```text
/plugin marketplace add iamrkasula/baa-gpui
/plugin install baa-gpui@baa-gpui
```

</details>

<details>
<summary><b>Codex</b></summary>

```bash
codex plugin marketplace add iamrkasula/baa-gpui
codex plugin add baa-gpui@baa-gpui
```

</details>

<details>
<summary><b>By hand</b></summary>

```bash
git clone https://github.com/iamrkasula/baa-gpui.git
baa-gpui/scripts/link-skills.sh   # links every skill into ~/.claude/skills and ~/.agents/skills
```

</details>

## Requirements

- Rust stable (`rustup`); GPUI tracks the latest stable release
- An agent that supports skills: Claude Code, Codex, Cursor, Gemini CLI
- For `clone` on native apps: computer use
- macOS: macOS 15 or later; Xcode 26 or later for the Metal toolchain,
  `actool`, and Icon Composer's `ictool` (you never open it). macOS 26
  shows the Liquid Glass icon; macOS 15 uses a flat `.icns`.
- Windows: Windows 10 or 11 with the MSVC build tools.
- Linux: X11 or Wayland, and the libraries GPUI links:
  `sudo apt-get install libxkbcommon-dev libxkbcommon-x11-dev libwayland-dev libx11-xcb-dev libxcb1-dev libfontconfig-dev libfreetype-dev libvulkan1`.
  Snapshots also need `xdotool` and `imagemagick`.

Every command is `cargo xtask <command>`, the same on all three, and CI
builds and checks the template on all three.

The first build compiles GPUI and takes a few minutes. Later builds take
seconds.

## Credits

- [BAMA](https://github.com/daveebbelaar/bama) by Dave Ebbelaar: the
  pipeline, the plan and UX skills, the specs, and the writing rules this
  port keeps.
- [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) by
  Zed Industries, and [GPUI Kit](https://gpui-kit.com), whose components,
  test support, and driver the template is built on.
- Skill format and writing rules follow Matt Pocock's
  [skills](https://github.com/mattpocock/skills) and his
  `writing-for-agents` skill.

## License

[MIT](LICENSE)
