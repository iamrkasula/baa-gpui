---
name: layout-grid
description: Grid and alignment rules for a Rust and GPUI macOS app, with three checks that catch misalignment (a lint for off-grid numbers, layout probes that measure real bounds in every snapshot, and a grid overlay). Use when building or reviewing a custom page, card, row, form, or dialog, after every build that touched layout, or when the user says something looks misaligned, crooked, cramped, or unevenly spaced.
---

# Layout grid

Agents guess numbers. A guessed `.p(px(13.))` looks almost right and
leaves every screen a little off. The fix is a small scale and checks that
measure the real layout.

The template has everything in place: `src/ui/grid.rs`,
`cargo xtask grid-lint` (`xtask/src/grid_lint.rs`), and
`cargo xtask check-layout` (`xtask/src/check_layout.rs`). For an app made
before this skill, copy those three files from the `new-gpui-app` template,
add the two commands to `xtask/src/main.rs`, and put
`grid::overlay("<window>")` last in each window's root element.

## The rules

1. Every padding, gap, and size comes from `Space`: `XS 4`, `SM 8`,
   `MD 12`, `LG 16`, `XL 20`, `XXL 24`, `SECTION 32`. GPUI's helpers on the
   same scale are fine (`p_1` 4, `p_2` 8, `p_3` 12, `p_4` 16, `p_5` 20,
   `p_6` 24, `p_8` 32). Raw `px()` values are 0, 1, 2, or a multiple of 4.
   No half-step helpers (`p_0p5`, `gap_1p5`, `p_2p5`).
2. Pages and windows have a 20 px margin (`Space::MARGIN`). Cards pad 16
   (`Space::LG`). Related controls sit 8 apart, groups 20 to 24, sections 32.
3. Each column has one leading edge. Titles, text, cards, and buttons in a
   column start on the same x. Indent on purpose, by a step of the scale.
4. Let flex do the aligning:
   - A label with a control: `h_flex().justify_between()`, one row height.
   - Labels over a column of values: fixed label width from a token, values in `flex_1()`.
   - Text of different sizes in one row: `.items_baseline()`.
   - Numbers in a column: tabular figures or the mono font, `text_right()`.
   - An icon with text: `h_flex().gap(Space::SM)` with a 16 px icon.
5. Dialogs are 360, 480, or 640 wide. Controls take their height from
   their size (`.small()`, default, `.large()`), never from a fixed `h()`.
6. Nested corners are concentric: inner radius = outer radius - padding.
7. `.absolute()` with `.top()` and `.left()` takes an element out of the
   flow, so nothing lines up with it. Use it only for overlays, badges, and
   drag previews, with `// grid: ok <why>` on the line.
8. Long text truncates (`.truncate()`) with its full value in a tooltip.
   Nothing clips.

## Check 1: lint the code

Run it after every build that touched views:

```bash
cargo xtask grid-lint
# src/ui/main_window.rs:142: off grid (px(10.)): .px(px(10.))
# FAIL grid-lint: 1 lines off the grid
```

Fix each line with a `Space` token.

## Check 2: probe the real layout

Mark what you lay out yourself: the page, its sections, cards, rows in a
card, dialog content. GPUI Kit's sidebar, table, and inputs align
themselves and need no probes. Your own rows beside them do.

A check only sees what has probes. A screen with two probes passes while
everything else is off, so read the count in the PASS line.

```rust
use crate::ui::grid::{GridExt as _, Space};

v_flex()
    .p(Space::MARGIN)
    .gap(Space::XXL)
    .grid_area("page", Space::MARGIN)
    .child(div().child("Today").grid_probe("title", "page", Some("lead")))
    .child(stats_row(cx).grid_probe("stats", "page", Some("lead")))
    .child(
        div()                                   // the probe goes on a wrapper: it measures inside borders
            .grid_probe("card", "page", Some("lead"))
            .child(task_card(cx).grid_area("card", Space::LG)),
    )
```

`grid_area(name, inset)` marks a container and its inset. `grid_probe(name,
area, edge)` marks an element in it. Probes with the same edge must share
one leading edge. Pass `None` for elements that sit side by side. Probes
cost nothing unless `APP_GRID` or `APP_LAYOUT` is set.

`cargo xtask snap` writes a `<page>-<mode>-layout.json` next to every PNG.
Check them:

```bash
cargo xtask check-layout
# PASS all-light-layout.json: 12 probes in 2 areas
# FAIL starred-light-layout.json
#   - edge page/lead has 2 leading edges: title 320, list 324
```

It checks that every probe:

1. Starts on a whole or half pixel, so its edges stay sharp.
2. Starts a multiple of 4 px from its area's edge.
3. Stays inside its area's inset on both sides.
4. Shares one leading edge with the others on its edge.
5. Sits a multiple of 4 px below the probe above it.
6. Never overlaps another probe in its area.

`--unit 8` checks an 8 px grid; a design kit measured from another app
passes its own step (`design-from-app` skill).

### Line up across areas

Rules 2 to 6 stay inside one area. Elements in different areas, like text in
a scroll view and an input outside it, need an edge that starts with `=`:

```rust
text_column(cx).grid_probe("column", "", Some("=reading"))
composer(cx).grid_probe("composer", "", Some("=reading"))
```

| Edge | Must match |
| --- | --- |
| `=name` | left and right |
| `=name<` | left |
| `=name>` | right |
| `=name\|` | center |
| `=name_` | bottom |

These probes skip rules 2 to 6. To check one element against two groups,
add a second probe with a different name: a probe with the same name
replaces the first.

## Check 3: look at the grid

When a check fails and the cause is not clear, draw the grid over the
window:

```bash
APP_GRID=1 cargo xtask snap
```

The PNGs show an 8 px grid, each area in blue with its inset dashed, and
each probe in pink with its name. Open them with the Read tool.

## Fix a failure

| Message | Usual cause | Fix |
| --- | --- | --- |
| starts 23 px into page | a raw padding on one child | remove it, use the parent's `Space` padding |
| 2 leading edges | `items_center()` on a column, or one child with extra padding | `items_start()` on the column |
| gap 10 px | `gap(px(10.))`, or a half-step helper | a `Space` token |
| inside its 20 px inset | a missing margin, or a fixed `w()` wider than the parent | `.p(Space::MARGIN)`, `max_w` or `flex_1` instead of `w` |
| overlap | `.absolute()`, or a fixed `h()` that is too small | remove it, let flex size the element |
| 1 px off on a bordered element | the probe is on the bordered element and measures inside the border | move the probe to a wrapper `div()` |
| x between pixels | a fractional number | a whole number from `Space` |
| `=name` has different left edges | different paddings inside and outside a scroll view | `mac-design`, app-shell.md, "Line up the content" |

Done when `cargo xtask grid-lint` passes, `check-layout` passes on the layout
files of every page you touched, and every custom page and card has a
`grid_area` with probes on its main parts.
