---
name: mac-design
description: Design rules that make a Rust and GPUI app look and feel like a native Mac app, from Apple's eight design principles to the window shell, title bar, sidebar, menus, keyboard, type, color, and dark mode, built from GPUI Kit parts. Use when building or reviewing any window, sidebar, title bar, menu, panel, or settings screen, or when the user asks for a more native, Apple-like, or better designed app.
---

# Mac design

GPUI draws every pixel itself. It gives you no AppKit controls, no SF
Symbols, and no Liquid Glass. A GPUI app feels native through the Mac's
structure and behavior: where things sit, what the keyboard does, what the
menus hold, how windows open and close. Get those right and people stop
noticing the controls are drawn.

- The full checklist with sources: [design-rules.md](design-rules.md).
  Use it for reviews.
- Copyable GPUI code (shell, title bar, list, empty state, context menu,
  drop, status bar): [patterns.md](patterns.md).
- The window frame: sidebar, list, detail, inspector, title bar, and which
  button goes where: [app-shell.md](app-shell.md).
- The Settings window: [settings.md](settings.md).
- The menu bar, context menus, and the Dock menu: [menus.md](menus.md).
- Apple's current text on one topic, when a rule here is not enough:
  `"${CLAUDE_SKILL_DIR}/scripts/hig.sh" <topic>` (for example `toolbars`,
  `sheets`). It prints the HIG page as plain text.
- App-wide tokens (accent, radii, motion): call the Skill tool with
  `design-system`.
- How a feature works and what it says: call the Skill tool with `ux-design`.
- Spacing, alignment, and the checks that catch misalignment: call the
  Skill tool with `layout-grid`.
- Parts and a feel of your own instead of GPUI Kit's: call the Skill tool
  with `design-kit`, or `design-from-app` to match an app the user names.

## Apple's eight principles

Use them as the review lens for every screen (HIG Design principles, 2026):

1. **Purpose**: each feature costs people time, attention, and trust. Cut what does not earn it.
2. **Agency**: people choose their path. Undo forgives mistakes. No forced tours.
3. **Responsibility**: ask for permissions at first use, keep data private, guard AI output.
4. **Familiarity**: things that look the same work the same. Standard places, standard shortcuts.
5. **Flexibility**: keyboard, pointer, and resizing all work. People can customize what they use daily.
6. **Simplicity**: simple is not minimal. Hierarchy comes from order, space, and contrast.
7. **Craft**: instant response, smooth scrolling, aligned edges, layouts that survive resizing.
8. **Delight**: the sum of the other seven, aimed at one feeling. Never decoration added at the end.

Every screen answers: Where am I? What can I do? Where can I go?

## Before you write views

Write these under `## Design plan` in `docs/BRIEF.md`, or in
`docs/DESIGN.md` when the brief would pass one page:

1. **Archetype**: sidebar window, single-window document, menu bar item, or
   quick-capture panel. Most personal apps are a sidebar window plus one
   quick-capture entry point.
2. **Information architecture**: sidebar pages, at most two levels.
3. **Command map**: every action, its menu, its shortcut.
4. **Empty states**: what each page shows before there is data.
5. **Feeling**: the one feeling the app aims for (calm, quick, confident).
   Motion, words, and color all reinforce it.

## Entry points first

A Mac app is used through its small entry points: a global shortcut, the
menu bar, a quick panel, drag and drop, the Dock menu. Design those first
(`os-integrations` skill).

- Quick capture: one `WindowKind::PopUp` window, one input, opened by a
  global shortcut, closed by Escape or Return.
- **Optimistic UI**: on Return, close and show the result at once. Save in
  the background. Offer Undo, not a spinner.

## Layout

- The shell: GPUI Kit `TitleBar` on top, then a row of `Sidebar`, the list,
  and the detail. The list and detail sit in `h_resizable` panels so
  people can drag the divider. Code: [patterns.md](patterns.md).
- Selection details in the detail column or a trailing inspector panel
  that folds away. The rules: [app-shell.md](app-shell.md).
- The UI frames the user's content. Ask what the least UI is that lets it
  stand out.
- Progressive disclosure: an empty page shows one `Empty` with the first
  action. Filters appear once there is content.
- The title bar is the window's drag area: leave empty space in it, and
  never put a text field across its whole width.
- Spacing from `Space`, on a 4 px grid: 20 px window margins, 8 px between
  related controls, 20 px between groups (`layout-grid` skill).

## Surfaces instead of glass

- Two surface levels: the sidebar (`theme.sidebar`) and the content
  (`theme.background`). Panels and popovers use `theme.popover` with a
  1 px border and a soft shadow. No third gray.
- A floating panel can blur what is behind it:
  `window_background: WindowBackgroundAppearance::Blurred`, with a
  translucent background color. Only on panels, never on the main window's
  content.
- Content (rows, cards, documents) sits flat on the content surface.
- Custom chrome dims when the window is inactive: read
  `window.is_window_active()` and use muted colors for the title and
  title bar buttons.

## Title bar and menus

- Each title bar button sits over the column it acts on: the sidebar
  toggle over the sidebar, New and Sort over the list, actions on the
  selection over the detail, the inspector toggle at the trailing edge.
  Full rules: [app-shell.md](app-shell.md).
- At most three groups. Ghost icon buttons (`.ghost().small()`), each with
  a `.tooltip("Name (⌘N)")`. At most one primary button, only for a
  completing action like Done or Send.
- Every title bar button and feature also lives in the menu bar with a key
  binding (`cx.set_menus`, `rust-gpui` skill). Apple's menu order and
  labels: [menus.md](menus.md).
- Standard shortcuts keep their meaning: Command-C, V, X, Z, W, Q, N, comma.
- Disable buttons that do not apply (`.disabled(true)`); keep them visible.
- Window titles name the content ("Today", the file name), not the app.

## Windows open calm

- Nothing is focused when a window opens: no focus ring, no blinking
  cursor, no selected text. GPUI focuses nothing unless you call `focus`,
  so do not call it in `new`. The exception is a window whose only job is
  typing, like a search or quick-add panel: it focuses its field.
- A list may take focus at launch, shown as a selected row, so the arrow
  keys work at once.
- A dialog grows to fit its content and scrolls only past about 640 px.
- Scroll bars show only while scrolling or on hover, as GPUI Kit draws
  them. Do not add a permanent track.

## Keyboard first

- Every frequent action is an action with a key binding, and shows
  feedback in the same frame.
- Return is the default action, Escape cancels, Delete removes, Space
  previews, arrows move.
- A new item gets focus so the user can type at once.
- Teach shortcuts in menus and tooltips, and list them in Settings.

## Color, type, dark mode

- Text is `theme.foreground`, `theme.muted_foreground`. Backgrounds and
  borders from the theme. No fixed white, black, or gray.
- One accent color. Status color always comes with an icon or a word.
- Type: the system font (GPUI Kit's default), body 13 to 14 px, nothing
  under 11 px, numbers in tables with tabular figures or the mono font.
  Two weights: regular and semibold.
- Dark mode is its own palette with more distance between tones. Check
  both in every snapshot.
- Accent-colored text uses a deep shade in light mode and a light shade
  in dark mode (`Palette::accent_text`). Text and icons on an accent fill
  use `Palette::on_accent`, never a fixed white.
- Hover and press never lower contrast.
- Icons: Lucide through GPUI Kit's `Icon` and `IconName`, one stroke
  weight, 16 px in rows and buttons. Never SF Symbols: GPUI cannot draw
  them, and their license limits them to Apple's own frameworks.

## Interaction

- A context menu on everything a user can act on (`.context_menu`). It
  holds only items that apply.
- Hover states on every clickable part. Mac controls are 24 to 32 px tall,
  not 44.
- Files dropped from Finder land through `.on_drop(|paths: &ExternalPaths, ...)`.
- Relaunch brings back the window frame, the selection, and the open page:
  save them in prefs on change, restore in `run`. Quit never asks unless
  typed work would be lost.
- Undo for every destructive or bulk action.
- Settings: its own window, Command-comma, a segmented tab bar, one group
  of rows per tab, sized to its content: [settings.md](settings.md).
- Respect Reduce Motion: skip `with_animation` when `cx.reduce_motion()`
  is true. Label icon-only buttons with a tooltip and `aria_label`.

## When to customize

Custom parts are fine when they make the app clearly better at its one
job, like a quick-add field or a calendar grid. Write why in a code
comment, and match the rest: theme colors, the radius scale, the spacing
scale.

## Review set

Snapshot every surface in light and dark: each page, each panel and
overlay, editors, and each Settings tab (`cargo xtask snap` does pages and
Settings tabs; add steps for panels and dialogs). Look for focus rings,
selected text, scroll bars with nothing to scroll, empty bands under short
content, and controls caught mid-animation.

Done when every rule in [design-rules.md](design-rules.md) holds on the
light and dark snapshots of every surface, or has a comment saying why not.
