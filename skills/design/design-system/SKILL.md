---
name: design-system
description: Accent color and design system for a Rust and GPUI macOS app, from the app's accent and the accent picker in Settings to Rust tokens on top of the GPUI Kit theme plus a design/DESIGN-SYSTEM.md that says which token to use when. Use when the user wants a brand or accent color, wants people to pick a color, when an app has more than a few screens, when screens drift apart or animations feel inconsistent, or when the user asks for themes, a style guide, or design tokens.
---

# Design system

A design system is a short list of **tokens** in code and one page that
says which token to use when. Every screen uses tokens, never raw values.
Then a change in one place changes the whole app, and an agent can review a
screen against one page.

Start from `mac-design`. GPUI Kit's `Theme` already holds the base colors,
radii, and fonts for light and dark. Tokens cover only what it does not:
the accent, custom surfaces, motion, overlays, and custom controls.

The app keeps GPUI Kit's look with a Mac structure. Only the accent color
changes. For parts of
your own (a custom sidebar, buttons, icons), call the Skill tool with
`design-kit`. To copy the look of an app the user names, call it with
`design-from-app`.

The template already has the base in `src/ui/`:

- `theme.rs`: the accent colors (`ACCENTS`, each with `light`, `base`, and
  `deep` shades), the saved choice (`prefs.accent`), the tokens
  `Palette::accent`, `Palette::accent_text`, `Palette::on_accent`, and
  `apply_accent`, which writes the accent into GPUI Kit's `Theme`
  (primary, ring, selection, sidebar, links, caret) and runs again when
  the theme reloads for light or dark.
- `settings_window.rs`: Settings > Appearance, where people pick the
  accent. Light and dark mode follow the Mac. Apple advises against an
  app-specific mode setting; add a System/Light/Dark picker only when the
  owner asks for one, with System as the default. [HIG Dark Mode]
- `grid.rs`: spacing (see the `layout-grid` skill).

## 1. Pick the accent

Read `## Look` in `docs/BRIEF.md`. With no color named, keep `system`: it
follows the accent color the person set for their Mac.

For a brand color, set `BRAND` in `theme.rs` to an `Accent` with three
shades: `light` (accent text in dark mode), `base` (fills), and `deep`
(accent text in light mode). Set `dark_text: true` when white text on
`base` is hard to read (yellow, mint, cyan). Keep
`DEFAULT_ACCENT = "system"`. The brand then shows only while the
Mac's accent is Multicolor, as in Apple's apps. Any other accent the person
chose for their Mac wins, and so do sidebar icons, which people expect in
their own accent. [HIG Color, Sidebars]

Use brand color sparingly: the app icon, an empty state, one hero element
in the content. Keep it off most controls. [HIG Branding]

To compare colors, take snapshots with `APP_ACCENT=<id>` for two or three
of them and show the user the PNGs. Keep the picker in Settings, so people
can still choose their own color.

Check: `DEFAULT_ACCENT` is "system", and the snapshots show the accent on
buttons, switches, and selection in light and dark mode.

## 2. Collect

New app with no views yet? Skip this step: write the token files with the
defaults below before the first view.

Existing app: read every view. List each raw value you find: hex colors, opacities,
corner radii, paddings, frame widths, animation durations and curves,
custom button styles. Group them. Most apps have 3 to 5 of each where 1 or
2 are meant.

## 3. Write the tokens

Accent values live in `theme.rs`. The rest get one module per group in
`src/ui/`. Add each token when the app first needs it:

| File | Holds |
| --- | --- |
| `theme.rs` | the accents, `apply_accent`, and `Palette`: `accent`, `on_accent` (text and icons on accent fills), `accent_text` (accent-colored text: deep shade in light mode, light shade in dark mode) |
| `grid.rs` | the spacing scale (`Space`) and the layout probes |
| `surfaces.rs` | `Surface::raised(cx)`, `Surface::hover(cx)`, `hairline(cx)`, one warning color; each reads `cx.theme().mode` |
| `radius.rs` | `XS 6` chips and key caps, `SM 8` controls, `ROW 8` row hover fills, `MD 12` cards, `LG 16` panels. Or set `theme.radius` and `theme.radius_lg` and use those |
| `layout.rs` | `CONTENT_WIDTH`, fixed column and dialog widths |
| `motion.rs` | `Motion::QUICK` (presses, small flips), `UI`, `APPEAR`, `DISMISS`: a `Duration` and an easing each, plus `Motion::enabled(cx)` that is false under Reduce Motion |
| `components.rs` | parts of your own: a hover row, chips, a key cap (`design-kit` skill) |
| `overlay.rs` | one panel builder, one entrance, one exit |

Surfaces adapt to light and dark. Views read the accent through
`cx.theme().primary` or `Palette`, so a new choice in Settings redraws the
whole app.

## 4. Write design/DESIGN-SYSTEM.md

One section per file above. Each section says which token to use when, and
the rules that go with it. Keep it under 100 lines. Rules that transfer to
most apps:

- Never hard-code a hex accent. Use `cx.theme().primary` or `Palette::accent`.
- Every custom color has a light and a dark value, picked by
  `cx.theme().mode.is_dark()`. Add a stronger pair for Increase Contrast
  when the app's owner asks (read `defaults read -g com.apple.universalaccess increaseContrast`). [HIG Color]
- Never reuse a theme color for another job (`border` as text,
  `foreground` as a fill).
- A custom font only for headings. Body and captions stay in the system
  font, and every custom font has a bold weight for the Bold Text setting.
- Accent-colored text uses `Palette::accent_text`. Text on an accent fill
  uses `Palette::on_accent`, never a fixed white.
- Restyle GPUI Kit controls through the theme and their variants
  (`.ghost()`, `.outline()`, `.small()`). A part of your own keeps the
  keyboard: an id, `track_focus`, a key context, and `aria_label`.
- Inner corners are concentric: inner radius = outer radius - inset.
- Every animation goes through `Motion` (`with_animation(id, Animation::new(Motion::UI.0).with_easing(Motion::UI.1), ...)`),
  so Reduce Motion applies everywhere.
- Search results and switchers do not animate. Speed wins.
- Hover never moves a selection. Only a click or a key does.
- Units ("KB/s", "%") never move. Only the number changes, in tabular
  figures, so the width stays put.
- Never animate a view's first layout. Overlays animate opacity and a
  few pixels of travel.
- Leave room around a floating panel for its shadow (about 3 times the
  shadow's blur).
- One primary button per page or card.

## 5. Migrate

Replace raw values screen by screen, one commit per screen. After each,
build and snapshot (`build-and-verify` skill). The screen looks the same or
better, never worse.

## 6. Point agents at it

Add one line to the app's `CLAUDE.md` (create the file if it is missing):
"Design rules: `design/DESIGN-SYSTEM.md`. Use its tokens; never raw colors,
radii, or durations."

Done when this finds no hits outside the token files:

```bash
grep -rnE 'rgb\(0x|rgba\(0x|hsla\(|rounded\(px\(|Duration::from_millis' src/ \
  | grep -vE 'src/ui/(theme|surfaces|radius|motion)\.rs'
```

(hex strings in data and comments are fine), and DESIGN-SYSTEM.md has a section
for every token file.
