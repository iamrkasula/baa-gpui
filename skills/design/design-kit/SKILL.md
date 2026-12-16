---
name: design-kit
description: Custom design system for a Rust and GPUI macOS app with its own parts, not GPUI Kit's defaults, covering theme overrides, three token layers, type, an icon set, every part in every state, custom window chrome, a parts gallery, and checks. Use when the user wants the app to have its own look and feel, a brand, or custom buttons, rows, and sidebars, when design-from-app has measured a reference app, or when the user asks for a design system or component library.
---

# Design kit

GPUI draws every pixel, so a custom look costs no more than a stock one. A
kit is your own parts (your sidebar row, your button, your icons), the
numbers behind them, and one page that shows every part in every state.

Most apps keep GPUI Kit's parts and only pick an accent color
(`design-system` skill). Build a kit when the parts themselves must change.
To copy the look of an existing app, call the Skill tool with
`design-from-app` first: it measures the app and then comes back here.

Everything lives in `src/kit/`. Code for every step: [parts.md](parts.md).

## 1. Write the spec

Write `design/KIT.md` from [kit-spec.md](kit-spec.md): three words for the
feel, the tokens, the type scale, the icon rules, and one section per part
with its sizes and states. Agents build from this page and review against it.

Check: every part the app's screens need has a section with its sizes and
its states.

## 2. Theme first

Change what GPUI Kit's own controls read before writing any part: radii,
font, font size, surfaces, borders (parts.md, "Theme first"). Inputs,
tables, menus, and dialogs then match the kit for free.

Check: a snapshot of Settings (all GPUI Kit controls) already shows the
kit's radii, font, and colors.

## 3. Tokens in three layers

`src/kit/tokens.rs`:

1. **Palette**: raw colors, named by hue and step (`GRAY_50`, `BLUE_600`).
   Only this file reads it.
2. **Meaning**: `Ink::text`, `Ink::accent`, `Ink::selection`,
   `Ink::divider`, each with a light and a dark value. Parts read only
   this layer.
3. **Scales**: `KitType` (type roles), `Metric` (sizes), `Motion` (named
   durations and easings).

A rebrand changes the palette. A dark mode fix changes the meaning layer.
Neither touches a part.

Check: `grep -rn 'palette::' src/ | grep -v src/kit/tokens.rs` finds nothing.

## 4. Type

Name styles by role (`Title`, `Body`, `Label`, `Section`, `Meta`), never by
size. Use the system font unless the brand needs its own; a bundled font
loads with `cx.text_system().add_fonts` and is used for headings only.

Check: `grep -rnE 'text_size\(|font_weight\(' src/ | grep -v src/kit/` finds nothing.

## 5. Icons

Icons decide the feel more than color does. Views name a `KitIcon`, never
an `IconName` or a file, so the whole set can change in one place. Lucide
through GPUI Kit, or SVGs of your own through the app's `AssetSource`.
One size, one stroke weight, one corner style. A selected row may switch
to the filled form.

Check: `grep -rn 'IconName::' src/ | grep -v src/kit/` finds nothing.

## 6. Parts

One file per family in `src/kit/`: sidebar, rows, buttons, fields. Each
part:

- Is a `RenderOnce` struct with builder methods, with an id, a `role`, and
  an `aria_label`, so the keyboard, tests, and the driver reach it.
- Has every state: rest, hover (`.hover`), pressed (`.active`), selected,
  focused (`track_focus` plus `.focus`), disabled, in light and dark.
- Takes a forced state for the gallery, so hover and pressed show up in a
  snapshot.
- Reads only `Ink`, `KitType`, `Metric`, `Motion`, and `KitIcon`.
- Text input stays GPUI Kit's `Input`, styled through the theme and
  `.appearance(false)` inside a kit frame. Never write your own text
  editing.

Check: the part matches its section in `design/KIT.md` in every state.

## 7. Window chrome

For a fully custom look, fill GPUI Kit's `TitleBar` with kit parts and
build the sidebar from kit rows. Keep the traffic lights, menus, context
menus, dialogs, and file pickers standard: users depend on them. Move the
traffic lights with `TitlebarOptions::traffic_light_position` (parts.md,
"Window chrome").

A custom sidebar matches the system one where people would notice: the
selected row's text gets heavier, the selection fill dims when the window
is inactive (`window.is_window_active()`), and row corners stay concentric
with the sidebar.

Check: the window opens at its default size, the traffic lights sit where
the spec says, the custom sidebar moves with the arrow keys, and its
selection dims when another window is in front.

## 8. Gallery

`src/kit/gallery.rs` shows every part in every state, in light and dark,
the way a storybook does. The app shows it instead of the main window when
`APP_KIT_GALLERY=1` is set, and `--pages` lists it, so `cargo xtask snap`
captures it. Review a new part here before it goes into a screen.

Check: the gallery snapshot shows every part from `design/KIT.md`, and the
user has seen it.

## 9. Checks

```bash
cargo xtask grid-lint
grep -rnE 'rgb\(0x|hsla\(|text_size\(|IconName::' src/ | grep -v src/kit/
```

Both come back clean (the lint skips `tokens.rs` and `typography.rs`, where type sizes sit off the grid on purpose). Then build, snapshot,
and run the `layout-grid` checks on the screens (`build-and-verify` skill).

Done when `design/KIT.md` covers every part, every part has an id, a role,
and every state, the gallery shows them all in light and dark, and the
checks above come back clean.
