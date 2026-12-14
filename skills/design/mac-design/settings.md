# Settings window

How to build and structure the Settings window. The template already has
one: `src/ui/settings_window.rs`, with General and Appearance tabs and an
accent picker. Grow it; do not replace it.

## Contents

- Structure
- Tabs
- Rows
- Size and scrolling
- Focus
- Check

## Structure

- Its own window, opened with Command-comma from the app menu (the
  `OpenSettings` action). Opening it again brings the open one forward;
  never two Settings windows. Never a dialog or a page in the main window.
- A segmented `TabBar` with one tab per topic under the title bar. The
  window title follows the tab ("General"), so the driver can target it.
- Each tab is one column of grouped rows, 520 px wide, not resizable.
- Settings apply at once. No Save, Apply, or Cancel button.
- Settings reopens on the tab people last used (`prefs.settings_tab` in
  the template).
- With a single pane, no tabs: the window title is "<App> Settings".
- Settings live in `Prefs` on the app model. A change goes through
  `AppModel::update_prefs`, which saves and calls `cx.notify()`, so every
  view that reads a setting updates by itself.

## Tabs

Add a tab only when a topic has more than about three rows. Two to six tabs
in total. More than six topics (a suite of tools) needs a settings window
with a sidebar instead of tabs. Order:

| Tab | Holds |
| --- | --- |
| General | Startup, menu bar and Dock, default behavior |
| Appearance | Accent color, density. Light and dark follow the Mac; a System/Light/Dark choice only when the owner asks for one (Apple advises against it) |
| Shortcuts | Global shortcut, the list of key commands |
| One per feature | Options for one big feature (Capture, Sync) |
| Permissions | Each system permission with its state |
| Advanced | Data folder, export, reset, debug options |

The tab names come from `SettingsTab`. `--pages` lists every case, so
`cargo xtask snap` walks through them.

## Rows

- Group rows under a small semibold heading, in a bordered group with
  rounded corners. Put a short help text under the group in muted text,
  never in the row label.
- Labels say what the setting does, as a statement: "Show Brisk in the menu
  bar", not "Menu bar icon" or "Enable menu bar".
- On and off: a small `Switch` on the trailing edge of the row
  (`.small()`), so every row keeps the same height. A `Checkbox` only
  outside grouped rows, for a single option.
- Choices: a `Radio` group for two to five, a `Select` beyond that. A
  segmented control belongs in title bars and inspectors, not in rows.
- Every row is `h_flex().justify_between()`: label leading, control
  trailing, one fixed row height (32 to 36 px). Trailing controls line up.
- A permission row shows its state ("Allowed", "Not allowed") and one
  button that opens the right pane of System Settings.
- A setting that cannot be used right now is disabled, with the reason in
  the footer.
- Options that belong to one view (sort, filter, show/hide) live in that
  view or its View menu, not in Settings.
- Do not repeat a system setting (text size, accent, light or dark mode)
  unless the owner asks for it. Offer a button that opens the right System
  Settings pane instead.
- Destructive buttons (Reset, Delete All) go at the bottom of Advanced, as
  `.danger()` buttons with a confirmation dialog or Undo.

## Size and scrolling

- Size the window to the tallest tab, or resize it per tab with
  `window.resize(size)` after the tab changes. No empty band under a short
  tab, and no scroll bar it does not need.
- A tab taller than 640 px scrolls. Split it into two tabs before that.

## Focus

Focus nothing when the window opens. A text field, shortcut recorder, or
button never opens with a focus ring or selected text. The person clicks or
presses Tab to start.

## Check

`cargo xtask snap` writes `settings-<tab>-light.png` and `-dark.png` for every
tab. In each one:

- No control has a focus ring or selected text.
- No scroll bar, unless the tab is taller than 640 px.
- The window is as tall as its content: no empty band at the bottom.
- Every label is a statement, and trailing values line up.
