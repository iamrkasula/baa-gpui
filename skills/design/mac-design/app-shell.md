# App shell

The frame of a GPUI window: title bar, left sidebar, list, detail, and an
optional right panel, and which button goes where. Code:
[patterns.md](patterns.md), "Window shell".

## Contents

- The parts
- Title bar areas
- Columns
- Toggles
- Labels
- Title and search
- Line up the content
- No top bar
- Sidebar rows
- Motion
- Traps
- Review

## The parts

```text
TitleBar (traffic lights, drag area, buttons per column)
h_flex
  Sidebar         212 px, theme.sidebar, folds away (Control-Command-S)
  h_resizable
    list panel    320 px, 240 to 480 px
    detail panel  the rest
    inspector     260 px, optional, folds away
StatusBar         optional: counts, sync state
```

- `TitleBar::window_options()` hides the system title bar and keeps the
  traffic lights. GPUI Kit's `TitleBar` leaves room for them and is the
  window's drag area.
- The sidebar is a fixed-width column outside the resizable group. The
  list, detail, and inspector are `resizable_panel()`s with a size and a
  `size_range`, so people can drag the dividers.
- Set `window_min_size` so every column fits at its minimum: sidebar +
  list minimum + about 320 px of detail. The content never slides past the
  window's edge.

## Title bar areas

| Area | What goes there |
|---|---|
| Leading, after the traffic lights | Sidebar toggle, back and forward |
| Over the list | The page title, New, Sort |
| Over the detail | Actions on the selection (Share, Flag, Delete) |
| Trailing | Search, the inspector toggle, the one primary action |

- At most three groups in the whole bar. Only frequent commands get a button.
- Every button also has a menu bar command and a key binding. The menu is
  the full list; the bar is the shortcut.
- No Settings button. Settings opens from the app menu with Command-comma.
- A More menu (ellipsis icon, `DropdownButton`) at the trailing edge may
  hold extra actions. The main actions never hide in it.
- Back and Close are icons (`ChevronLeft`, `Close`), never the words.

## Columns

A title bar button sits over the column it acts on. With resizable panels,
the title bar does not know where the dividers are: lay its children out
with the same widths as the columns below.

- Read the panel sizes from the `ResizableState`
  (`h_resizable("columns").with_state(&self.columns)`, then
  `self.columns.read(cx).sizes()`), and give the title bar's groups those
  widths.
- Or keep it simple: page title and New at the leading edge, selection
  actions and the inspector toggle at the trailing edge. That holds at
  every width.
- Check: snapshot with the sidebar folded and the inspector closed. Every
  button stays over its column, in the same order.

## Toggles

- Sidebar: one `PanelLeft` button leading, View > Hide Sidebar,
  Control-Command-S. The label in the View menu follows the state.
- Inspector: one `PanelRight` button at the trailing edge, View > Show
  Inspector, Control-Command-I. Put the shortcut in its tooltip.
- A folded panel takes no width. A toggle never draws twice.

## Labels

- An icon first. Text only when no icon fits ("Edit").
- Every icon button has a tooltip: what it does, then the shortcut
  ("New Note (⌘N)"), and an `aria_label`.
- A primary action (Done, Send) is one button, trailing, alone, `.primary()`.
  Most main windows have none. "New" is not a primary action.

## Title and search

- The title names the content in under 15 characters, never the app. A
  muted subtitle next to it holds a count or a date. Every page has one, or
  none does.
- The window title (`window.set_window_title`) follows the page, so the
  Window menu and the driver read it.
- Window-wide search: an `Input` with a search icon at the trailing edge,
  about 200 px wide, `cleanable(true)`. Command-F focuses it, Escape clears
  it and returns focus to the list. The subtitle shows the result count.
- Filtering only the sidebar: the search field sits at the top of the
  sidebar instead.
- At narrow widths (list under about 480 px), the field becomes a search
  icon that opens it in a popover. Check the bar at the window's minimum
  width with the inspector open and closed.

## Line up the content

- GPUI Kit's scroll bars float over content, so they never shift it. Keep
  that: no permanent scroll track.
- Views inside and outside a scroll view share one edge: give both the
  same horizontal padding token.
- Give the lowest control in each column one bottom (the status bar's
  top, or 20 px from the window).
- Probe these edges across areas so the check fails when one moves:
  `layout-grid` skill, "Line up across areas".

## No top bar

For a window that is all content (a reader, a chat), keep the `TitleBar` for
the traffic lights and dragging, and make it read as part of the content:

1. Give it the content's background and no bottom border.
2. Move the commands: New and search go to the sidebar, the rest to the
   menus. Each one keeps its key binding.
3. Keep the window title set, for the Window menu.
4. Give the content a top margin so short pages start below the traffic
   lights.

## Sidebar rows

- Search: an `Input` at the top of the sidebar, outside the scrolling list.
- New: a row or a small button under the search field, also outside the list.
- Status: at the bottom of the sidebar, outside the list.
- A row's own actions (Delete): show them on hover and on the selected row,
  with the same actions in the context menu.
- Section titles (`SidebarGroup`) in small muted text; the rows carry a
  16 px icon each.

## Motion

Panels that fold do it without animation, or with one short width
animation (150 to 250 ms, ease out) for both sides alike. Skip it with
Reduce Motion. Content inside a folding panel never fades separately.

## Traps

| You see | Cause | Fix |
|---|---|---|
| A column fills nothing, or pushes the next one off screen | A child misses `.flex_1()`, `.min_w_0()`, or `.min_h_0()` | Add them on the flex child, not the parent |
| Title bar buttons sit over the wrong column after a drag | Fixed widths in the title bar, resizable columns below | Read the panel sizes from `ResizableState`, or anchor buttons to the edges |
| The window cannot be dragged | The title bar is full of controls | Leave empty space in it |
| Clicks on title bar buttons drag the window | A custom title bar without GPUI Kit's `TitleBar` | Use `TitleBar`, or `.window_control_area(WindowControlArea::Drag)` only on empty space |
| Traffic lights overlap the sidebar's first row | The sidebar starts at the window's top | Start it below the title bar, or pad its top by the title bar's height |
| The content slides past the window's edge | Column minimums add up to more than the window | Raise `window_min_size` |
| Two scroll bars in one column | Nested `overflow_y_scroll` | Scroll only the innermost list |

## Review

Snapshot each state, in light and dark:

- Sidebar open and folded; inspector open and closed. Each toggle appears
  once and stays over its own panel.
- The window at its minimum width, with every panel open.
- A long list, scrolled: the title bar and status bar stay put.
- The longest title and the longest row text: they truncate with an
  ellipsis, never wrap into the next row.
