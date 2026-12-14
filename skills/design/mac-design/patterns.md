# GPUI patterns for Mac apps

Shapes that compile against `gpui-kit = "=1.0.0"`. The template's
`src/ui/main_window.rs` and `src/ui/settings_window.rs` are the full,
working versions; these are the parts to copy into a new window.

## Contents

- Window shell
- Quick-capture panel
- Restore the window and selection on relaunch
- List keyboard navigation
- Undo
- Menu bar item

## Window shell

Title bar with buttons per column, a sidebar that folds, resizable list and
detail, an optional inspector, an empty state, row context menus, files
dropped from Finder, and a status bar.

```rust
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::component::{
    ActiveTheme as _, Disableable as _, IconName, Sizable as _, TitleBar, h_flex, v_flex,
    button::{Button, ButtonVariants as _},
    empty::{Empty, EmptyDescription, EmptyHeader, EmptyTitle},
    menu::ContextMenuExt as _,
    resizable::{h_resizable, resizable_panel},
    sidebar::{Sidebar, SidebarGroup, SidebarMenu, SidebarMenuItem},
    status_bar::StatusBar,
};

actions!(shell, [NewNote, ToggleSidebar, ToggleInspector, DeleteNote]);

pub struct Shell {
    sidebar_open: bool,
    inspector_open: bool,
    notes: Vec<(u64, SharedString)>,
    selected: Option<u64>,
    dropped: Vec<std::path::PathBuf>,
}

impl Shell {
    fn toggle_sidebar(&mut self, _: &ToggleSidebar, _: &mut Window, cx: &mut Context<Self>) {
        self.sidebar_open = !self.sidebar_open;
        cx.notify();
    }

    fn title_bar(&self, _cx: &mut Context<Self>) -> impl IntoElement {
        let has_selection = self.selected.is_some();
        TitleBar::new().child(
            h_flex()
                .flex_1()
                .pr_2()
                .gap_1()
                .child(
                    Button::new("toggle-sidebar")
                        .ghost()
                        .small()
                        .icon(IconName::PanelLeft)
                        .tooltip("Hide Sidebar (⌃⌘S)")
                        .on_click(|_, window, cx| window.dispatch_action(Box::new(ToggleSidebar), cx)),
                )
                .child(div().flex_1().font_weight(FontWeight::SEMIBOLD).child("Notes"))
                .child(
                    Button::new("new-note")
                        .ghost()
                        .small()
                        .icon(IconName::Plus)
                        .tooltip("New Note (⌘N)")
                        .on_click(|_, window, cx| window.dispatch_action(Box::new(NewNote), cx)),
                )
                .child(
                    Button::new("delete-note")
                        .ghost()
                        .small()
                        .icon(IconName::Delete)
                        .disabled(!has_selection)
                        .tooltip("Delete (⌘⌫)")
                        .on_click(|_, window, cx| window.dispatch_action(Box::new(DeleteNote), cx)),
                )
                .child(
                    Button::new("toggle-inspector")
                        .ghost()
                        .small()
                        .icon(IconName::PanelRight)
                        .tooltip("Show Inspector (⌥⌘I)")
                        .on_click(|_, window, cx| window.dispatch_action(Box::new(ToggleInspector), cx)),
                ),
        )
    }

    fn empty(&self) -> impl IntoElement {
        Empty::new().border_0().header(
            EmptyHeader::new()
                .title(EmptyTitle::new().child("No Notes"))
                .description(EmptyDescription::new().child("Press Command-N to write one.")),
        )
    }
}

impl Render for Shell {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rows = self.notes.iter().map(|(id, title)| {
            let id = *id;
            let selected = self.selected == Some(id);
            let row = h_flex()
                .id(("note", id))
                .h_8()
                .px_2()
                .rounded(cx.theme().radius)
                .when(selected, |row| row.bg(cx.theme().list_active))
                .when(!selected, |row| row.hover(|row| row.bg(cx.theme().list_hover)))
                .child(div().flex_1().truncate().child(title.clone()))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.selected = Some(id);
                    cx.notify();
                }));
            div().id(("note-menu", id)).child(row).context_menu(|menu, _, _| {
                menu.menu("Delete", Box::new(DeleteNote))
            })
        })
        .collect::<Vec<_>>(); // collect: a lazy iterator would keep `cx` borrowed
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .on_action(cx.listener(Self::toggle_sidebar))
            .child(self.title_bar(cx))
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .when(self.sidebar_open, |this| {
                        this.child(
                            Sidebar::new("sidebar").w(px(212.)).child(
                                SidebarGroup::new("Library").child(
                                    SidebarMenu::new().child(SidebarMenuItem::new("All Notes").icon(IconName::Inbox).active(true)),
                                ),
                            ),
                        )
                    })
                    .child(
                        h_resizable("columns")
                            .child(
                                resizable_panel().size(px(320.)).size_range(px(240.)..px(480.)).child(
                                    v_flex()
                                        .id("list")
                                        .size_full()
                                        .p_2()
                                        .overflow_y_scroll()
                                        .when(self.notes.is_empty(), |this| this.child(self.empty()))
                                        .children(rows),
                                ),
                            )
                            .child(resizable_panel().child(div().size_full().p_5().child("Detail")))
                            .when(self.inspector_open, |this| {
                                this.child(resizable_panel().size(px(260.)).child(div().size_full().p_4().child("Inspector")))
                            }),
                    ),
            )
            .child(StatusBar::new().left(format!("{} notes", self.notes.len())))
            .on_drop(cx.listener(|this, paths: &ExternalPaths, _, cx| {
                this.dropped.extend(paths.paths().iter().cloned());
                cx.notify();
            }))
    }
}
```

Bind the toggles in `bind_keys`: `ctrl-cmd-s` for `ToggleSidebar`,
`ctrl-cmd-i` for `ToggleInspector`, and add both to the View menu.

## Quick-capture panel

One input, floating over every app, opened by a global shortcut
(`os-integrations` skill), closed by Escape or Return.

```rust
actions!(capture, [Dismiss]);

pub struct Capture { input: Entity<InputState>, _subscriptions: Vec<Subscription> }

pub fn open_capture(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(560.), px(64.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        titlebar: None,
        kind: WindowKind::PopUp,
        is_movable: false,
        is_resizable: false,
        window_background: WindowBackgroundAppearance::Blurred,
        ..Default::default()
    };
    gpui_kit::open_window(options, cx, |window, cx| {
        cx.new(|cx| {
            let input = cx.new(|cx| InputState::new(window, cx).placeholder("New task"));
            input.update(cx, |input, cx| input.focus(window, cx));      // a typing window focuses its field
            let subscription = cx.subscribe_in(&input, window, |_this: &mut Capture, input, event: &InputEvent, window, cx| {
                if let InputEvent::PressEnter { .. } = event {
                    let title = input.read(cx).value().to_string();
                    crate::app::model(cx).update(cx, |model, cx| model.add_item(&title, cx));   // optimistic: close now
                    window.remove_window();
                }
            });
            Capture { input, _subscriptions: vec![subscription] }
        })
    })
    .detach_and_log_err(cx);
}

impl Render for Capture {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .key_context("Capture")
            .on_action(|_: &Dismiss, window, _| window.remove_window())   // bind "escape" in "Capture"
            .size_full()
            .p_3()
            .bg(cx.theme().popover.opacity(0.85))
            .rounded(cx.theme().radius_lg)
            .child(Input::new(&self.input).appearance(false).large())
    }
}
```

Close it when it loses focus too: `cx.observe_window_activation(window, |_, window, _| if !window.is_window_active() { window.remove_window() })`.

## Restore the window and selection on relaunch

Save UI state, never data, in prefs whenever it changes; restore it in
`run`. The window frame:

```rust
// When opening: the saved bounds, if they still fit a display.
let bounds = prefs.window.and_then(|saved| {
    let saved = Bounds::new(point(px(saved.x), px(saved.y)), size(px(saved.w), px(saved.h)));
    cx.displays().iter().any(|display| display.bounds().intersects(&saved)).then_some(saved)
}).unwrap_or_else(|| Bounds::centered(None, size(px(1100.), px(720.)), cx));

// In the view: save after moves and resizes, at most once a second.
cx.observe_window_bounds(window, |this, window, cx| this.remember_bounds(window.bounds(), cx)).detach();
```

The page and selection go through the same prefs: set them in `AppModel`'s
`show` and `select`, read them back in `AppModel::new`. Skip all of it when
`APP_STORE` is set, so snapshots always start the same.

## List keyboard navigation

```rust
actions!(list, [SelectNext, SelectPrevious, OpenSelected]);

// bind_keys: KeyBinding::new("down", SelectNext, Some("ItemList")), "up", "enter", ...
v_flex()
    .key_context("ItemList")
    .track_focus(&self.focus)
    .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.model.update(cx, |model, cx| model.select_offset(1, cx))))
    .on_action(cx.listener(|this, _: &SelectPrevious, _, cx| this.model.update(cx, |model, cx| model.select_offset(-1, cx))))
```

Scroll the selected row into view: keep a `ScrollHandle` on the list
(`.track_scroll(&self.scroll)`) and call `self.scroll.scroll_to_item(index)`.
With `uniform_list`, use `UniformListScrollHandle::scroll_to_item`.

## Undo

GPUI has no undo manager. Keep one on the app model: a stack of
`(name, inverse operation)`. Every change method pushes its inverse
(`improve-architecture` skill, "Edits as pure operations"). Edit > Undo
calls `model.undo(cx)`, and the menu label names the last action
("Undo Delete Task"). Text inputs keep their own undo while focused.

## Menu bar item

`tray-icon` with a template image, built inside `run` and kept in a global:
`os-integrations` skill, recipes.md, "Menu bar item".
