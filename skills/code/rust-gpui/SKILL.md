---
name: rust-gpui
description: Rules for writing Rust and GPUI code in a macOS app built on GPUI Kit, covering entities and contexts, render, actions and key bindings, async work, lists, focus, and the borrow errors GPUI code runs into. Use when writing or fixing GPUI views, models, actions, or async code, or when a GPUI build error is unclear.
---

# Rust and GPUI

GPUI is the UI framework of the Zed editor: GPU-rendered, immediate mode
views over retained state. GPUI Kit pins one GPUI release and adds the
controls (`gpui-component`), themes, Lucide icons, test helpers, and the
agent driver. Code shapes for every rule are in [patterns.md](patterns.md).

## The model

- **State lives in entities.** `cx.new(|cx| AppModel::new(..))` returns an
  `Entity<AppModel>`: a handle, cheap to clone. Read with
  `entity.read(cx)`, change with `entity.update(cx, |model, cx| ...)`.
- **One app model, many views.** `AppModel` holds the data and every
  change (`add_item`, `select`, `delete`). Views hold only view state:
  input states, scroll handles, focus handles. A view never writes to the
  store itself.
- **Every change ends with `cx.notify()`.** Without it, views that render
  the model keep showing the old state.
- **Views observe what they render.** `cx.observe(&model, |_, _, cx| cx.notify())`
  in the view's `new`. Use `cx.subscribe` and an event type (`EventEmitter`)
  when the view needs to know *what* changed, not only *that* it did.
- **Store the `Subscription`.** Dropping it ends the subscription:
  `_subscriptions: Vec<Subscription>` on the view.
- **Global handles** reach the model from actions and menus:
  `struct Model(Entity<AppModel>); impl Global for Model {}`.

## Contexts

| Context | Where | Has |
| --- | --- | --- |
| `&mut App` | Startup, global actions, menus | Globals, windows, `spawn`, `open_window` |
| `&mut Context<T>` | Inside `update` and `new` of entity `T` | All of `App`, plus `notify`, `emit`, `listener`, `cx.entity()` |
| `&mut Window` | Render and event handlers | Focus, bounds, appearance, `dispatch_action` |
| `AsyncApp`, `AsyncWindowContext` | Inside `cx.spawn` | `cx.update(|cx| ...)`; a `WeakEntity`'s `update` returns `Result` (the entity may be gone) |

`Context<T>` derefs to `App`, so a function that takes `&mut App` accepts
`cx` from inside an update.

## Render

- `impl Render for MainWindow { fn render(&mut self, window, cx) -> impl IntoElement }`.
  Render runs on every frame that needs it. Keep it free of I/O, queries,
  sorting, and allocation of large lists. Do that work in the model when
  data changes, and cache the result.
- Layout is flexbox: `v_flex()`, `h_flex()`, `.gap_2()`, `.p_4()`,
  `.flex_1()`, `.size_full()`, `.overflow_hidden()`. A child that should fill
  the rest of a column needs `.flex_1()` and often `.min_h_0()`, or it
  takes its content's height and pushes siblings off screen.
- Colors come from the theme: `cx.theme().muted_foreground`,
  `cx.theme().border`, `cx.theme().accent`. Never `rgb(0xffffff)` in a view.
- Spacing comes from the 4 px scale (`layout-grid` skill).
- Conditional parts: `.when(cond, |this| ...)`, `.when_some(opt, |this, v| ...)`,
  `.children(iter)`. These need `use gpui_kit::prelude::FluentBuilder as _`.
- Stateful elements (click, hover, scroll, focus) need `.id(...)`.
  Ids must be unique among siblings: use the row's database id, not its index.

## Actions and keys

- Every command is an action: `actions!(app, [NewItem, DeleteItem, Find])`.
  The menu item, the key binding, the toolbar button, and the test all
  dispatch the same action.
- Bind keys once at startup: `cx.bind_keys([KeyBinding::new("cmd-n", NewItem, None)])`.
  Key names are `cmd`, `ctrl`, `alt`, `shift`, joined by `-`: `cmd-shift-z`,
  `cmd-enter`, `cmd-backspace`, `cmd-,`. `secondary-` panics in
  `KeyBinding::new`.
- App-wide actions: `cx.on_action(|_: &Quit, cx| cx.quit())`.
  View actions: `.on_action(cx.listener(Self::delete))` on the view's root,
  plus `.key_context("MainWindow")` and `.track_focus(&self.focus)` so keys
  reach it.
- Keep `bind_keys` a `pub fn`, so tests register the same bindings and
  handlers.
- Menus: `cx.set_menus([Menu::new("File").items([MenuItem::action("New Item", NewItem)])])`.
  The shortcut in the menu comes from the key binding.

## Async

- Work that takes more than about 16 ms leaves the main thread:
  `cx.background_spawn(async move { heavy(input) })`, then
  `.await` it inside `cx.spawn(async move |this, cx| ...)` and write the
  result back with `this.update(cx, |this, cx| { ...; cx.notify() })`.
- `cx.spawn` returns a `Task`. Dropping a `Task` cancels it. Store it
  (`self.load: Option<Task<()>>`) or call `.detach()`. A new search
  replaces the old task, which cancels the stale one for free.
- `this` in `cx.spawn` is a `WeakEntity`. `update` fails after the view
  closes. Use `.ok()` or `?` and stop.
- A generation counter on the model drops results that arrive after a
  newer request: compare before applying.
- File dialogs return a receiver: `let paths = cx.prompt_for_paths(options);`
  then `paths.await` inside `cx.spawn`.

## Lists and tables

- Up to a few hundred rows: build them in `render` with `.children`.
- More: `uniform_list` (same height rows), GPUI Kit `List` (with search and
  sections), or `DataTable` (columns, sort, paging through `load_more`).
  These render only the visible rows.
- `DataTable` and `List` take a delegate: a struct that answers row count,
  columns, and cell rendering from data you already loaded. Never query
  the database inside `render_td`.

## Focus

- A view that takes keys owns a `FocusHandle` (`cx.focus_handle()`) and
  implements `Focusable`.
- Inputs: `InputState` is an entity. Focus it with
  `state.update(cx, |s, cx| s.focus(window, cx))`. Read with `.value()`.
  Listen with `cx.subscribe_in(&state, window, |this, _, event: &InputEvent, window, cx| ...)`.
- After an action removes the focused row, move focus and selection to
  the next row, not to nothing.

## Errors you will meet

| Error | Fix |
| --- | --- |
| `cannot borrow cx as mutable more than once` | Read what you need into a local first, then update: `let id = self.model.read(cx).selected; self.model.update(cx, ...)` |
| `cannot borrow *cx as mutable` on a `rows` iterator that uses `cx.theme()` | The iterator is lazy and still holds `cx`. `.collect::<Vec<_>>()` it before building the parent. |
| `no method named disabled / small / ghost` | Import the trait: `Disableable as _`, `Sizable as _`, `ButtonVariants as _` from `gpui_kit::component`. |
| `already borrowed: BorrowMutError` panic | Updating an entity from inside its own `update`. Use the `cx` you were given (`cx.notify()`), or `cx.defer`. |
| `no method named when / map / when_some` | `use gpui_kit::prelude::FluentBuilder as _;` |
| `no method named font_semibold / h_flex` | `use gpui_kit::component::{h_flex, v_flex, StyledExt as _};` |
| `the trait bound ... Styled is not satisfied` after `.test_support()` | Call `.test_support()` last, or wrap the element in a `div()`. |
| `closure may outlive the current function` in `cx.spawn` | `async move |this, cx|` and move clones in, not references. |
| Element fills nothing, list shows no rows | A parent misses `.size_full()`, `.flex_1()`, or `.min_h_0()`. Check the snapshot, not the code. |
| Nothing happens on a key press | The binding's context does not match, or the view is not focused. Check `key_context` and `track_focus`. |
| A view never updates | The model changed without `cx.notify()`, or the view does not observe the model. |

## Code layout

- `core.rs` and `db.rs` (or `store.rs`) hold no GPUI types, so their unit
  tests need no app.
- `app.rs` holds `AppModel`, actions, keys, menus, and `run()`.
- `ui/` holds one file per window or large panel, each under about 400 lines.
  Split a long render into `fn render_sidebar(&self, cx) -> impl IntoElement`.
- `cargo clippy -- -D warnings` passes before a commit.

Done when the code builds with no warnings, every new command is an action
with a key binding and a menu item, no I/O runs in `render`, and `cargo test`
passes.
