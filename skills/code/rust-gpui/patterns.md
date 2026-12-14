# GPUI patterns

Each shape compiles against `gpui-kit = "=1.0.0"` (GPUI 0.3). Imports for
all of them:

```rust
use gpui_kit::*;                                   // GPUI: div, px, Entity, Context, Render, ...
use gpui_kit::prelude::FluentBuilder as _;        // when, when_some, map
use gpui_kit::component::{h_flex, v_flex, ActiveTheme as _, StyledExt as _};
```

`extern crate gpui_kit as gpui;` at the top of `lib.rs`, `main.rs`, and each
test file lets GPUI's macros (`actions!`, `#[gpui_kit::test]`) find their crate.

## Contents

- A model with async work and events
- A view that observes, subscribes, and takes input
- Opening a window
- File dialogs
- A table delegate
- An element tests and the driver can find
- Menus and the Dock

## A model with async work and events

The slow part runs on the background executor. The result comes back on
the main thread, and a generation counter drops stale results. Storing the
task cancels the previous one.

```rust
pub struct Search {
    pub query: String,
    pub results: Vec<String>,
    generation: u64,
    task: Option<Task<()>>,
}

pub enum SearchEvent { Finished(usize) }
impl EventEmitter<SearchEvent> for Search {}

impl Search {
    pub fn search(&mut self, query: String, cx: &mut Context<Self>) {
        self.query = query.clone();
        self.generation += 1;
        let generation = self.generation;
        let work = cx.background_spawn(async move { run_query(&query) });   // off the main thread
        self.task = Some(cx.spawn(async move |this, cx| {
            let results = work.await;
            this.update(cx, |this, cx| {
                if this.generation != generation { return; }               // a newer search won
                cx.emit(SearchEvent::Finished(results.len()));
                this.results = results;
                cx.notify();
            })
            .ok();                                                         // the model is gone: stop
        }));
    }
}
```

## A view that observes, subscribes, and takes input

```rust
pub struct SearchView {
    search: Entity<Search>,
    input: Entity<InputState>,
    focus: FocusHandle,
    status: String,
    _subscriptions: Vec<Subscription>,      // dropped subscriptions stop
}

impl SearchView {
    pub fn new(search: Entity<Search>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| InputState::new(window, cx).placeholder("Search"));
        let _subscriptions = vec![
            cx.observe(&search, |_, _, cx| cx.notify()),                 // redraw on any change
            cx.subscribe(&search, |this, _, event: &SearchEvent, cx| {    // react to one event
                let SearchEvent::Finished(count) = event;
                this.status = format!("{count} results");
                cx.notify();
            }),
            cx.subscribe_in(&input, window, |this, input, event: &InputEvent, _, cx| {
                if let InputEvent::Change = event {
                    let query = input.read(cx).value().to_string();
                    this.search.update(cx, |search, cx| search.search(query, cx));
                }
            }),
        ];
        Self { search, input, focus: cx.focus_handle(), status: String::new(), _subscriptions }
    }
}

impl Focusable for SearchView {
    fn focus_handle(&self, _: &App) -> FocusHandle { self.focus.clone() }
}

impl Render for SearchView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let search = self.search.read(cx);
        v_flex()
            .key_context("SearchView")           // key bindings with this context reach it
            .track_focus(&self.focus)
            .size_full()
            .gap_2()
            .p_4()
            .child(Input::new(&self.input))
            .when(!self.status.is_empty(), |this| {
                this.child(div().text_sm().text_color(cx.theme().muted_foreground).child(self.status.clone()))
            })
            .child(
                v_flex().flex_1().min_h_0().overflow_hidden().children(   // fills the rest, can shrink
                    search.results.iter().enumerate().map(|(index, result)| {
                        h_flex().id(("result", index)).px_2().h_8().child(result.clone())
                    }),
                ),
            )
    }
}
```

`InputState`, `InputEvent`, and `Input` come from
`gpui_kit::component::input`.

## Opening a window

`gpui_kit::open_window` wraps the view in GPUI Kit's `Root` (needed for
dialogs, popovers, and notifications) and registers the window with the
driver. Give every window a title: the driver targets windows by title.

```rust
pub fn open(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(760.), px(480.))),
        titlebar: Some(TitlebarOptions { title: Some("Tasks".into()), ..TitleBar::title_bar_options() }),
        ..TitleBar::window_options()
    };
    gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| MainWindow::new(window, cx)))
        .detach_and_log_err(cx);
}
```

The window opens on the next tick. Code that needs it right away (tests)
uses `cx.add_window_view` instead.

`WindowKind::Floating` keeps a window above its parent. `WindowKind::PopUp`
floats above every app (a launcher panel). `focus: false` opens it without
taking focus.

## File dialogs

```rust
fn open_file(cx: &mut App) {
    let paths = cx.prompt_for_paths(PathPromptOptions {
        files: true,
        directories: false,
        multiple: false,
        prompt: Some("Open".into()),
    });
    cx.spawn(async move |cx| {
        if let Ok(Ok(Some(paths))) = paths.await
            && let Some(path) = paths.into_iter().next()
        {
            cx.update(|cx| model(cx).update(cx, |model, cx| model.open(&path, cx)));
        }
    })
    .detach();
}
```

Save: `cx.prompt_for_new_path(&directory, Some("Untitled.sqlite"))`, same shape.

## A table delegate

`DataTable` renders only visible rows and asks for more near the end. The
delegate reads from data the model already loaded. It never queries.

```rust
use gpui_kit::component::table::{Column, ColumnSort, TableDelegate, TableState};

struct Grid { model: Entity<AppModel> }

impl TableDelegate for Grid {
    fn columns_count(&self, cx: &App) -> usize { self.model.read(cx).columns.len() }
    fn rows_count(&self, cx: &App) -> usize { self.model.read(cx).rows.len() }

    fn column(&self, index: usize, cx: &App) -> Column {
        let name = self.model.read(cx).columns[index].clone();
        Column::new(format!("c{index}"), name).width(px(160.)).sortable()
    }

    fn render_td(&mut self, row: usize, column: usize, _: &mut Window, cx: &mut Context<TableState<Self>>) -> impl IntoElement {
        div().truncate().child(self.model.read(cx).rows[row][column].clone())
    }

    fn perform_sort(&mut self, index: usize, sort: ColumnSort, _: &mut Window, cx: &mut Context<TableState<Self>>) {
        self.model.update(cx, |model, cx| model.sort_by(index, sort, cx));
    }

    fn has_more(&self, cx: &App) -> bool { let m = self.model.read(cx); m.rows.len() < m.total }
    fn load_more(&mut self, _: &mut Window, cx: &mut Context<TableState<Self>>) {
        self.model.update(cx, |model, cx| model.load_more(cx));
    }
}

// In the view: one TableState for the life of the view.
let table = cx.new(|cx| TableState::new(Grid { model: model.clone() }, window, cx));
// After the model reloads rows: table.update(cx, |table, cx| table.refresh(cx));
// In render: DataTable::new(&self.table)
```

## An element tests and the driver can find

GPUI Kit controls with an id are found already. A plain `div` row needs an
id, a role, a label, and `.test_support()` last:

```rust
`Role` comes with `use gpui_kit::*`.

h_flex()
    .id(("item", item.id))
    .role(Role::ListItem)
    .aria_label(item.title.clone())
    .on_click(cx.listener(move |this, _, _, cx| this.select(id, cx)))
    .child(item.title.clone())
    .test_support()
```

## Menus and the Dock

```rust
cx.set_menus([
    Menu::new("Tasks").items([
        MenuItem::action("Settings…", OpenSettings),
        MenuItem::separator(),
        MenuItem::os_submenu("Services", SystemMenuType::Services),
        MenuItem::separator(),
        MenuItem::action("Quit Tasks", Quit),
    ]),
    Menu::new("File").items([MenuItem::action("New Task", NewTask)]),
]);
cx.set_dock_menu(vec![MenuItem::action("New Task", NewTask)]);
```

Dock clicks and URL opens are set on the application before `run`:

```rust
let app = gpui_kit::application().with_assets(Assets);
app.on_reopen(|cx| if cx.windows().is_empty() { main_window::open(cx) });   // Dock click, no window
app.on_open_urls(|urls| { /* tasks://new?title=... ; forward to the main thread with a channel */ });
app.run(|cx| { /* ... */ });
```
