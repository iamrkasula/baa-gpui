//! The main window: sidebar pages, the item list, and the selected item.
use crate::app::{AppModel, DeleteItem, NewItem, ToggleStar, model};
use crate::core::Page;
use crate::ui::grid::{self, GridExt as _, Space};
use crate::ui::theme::Palette;
use gpui_kit::component::{
    ActiveTheme as _, IconName, Sizable as _, TitleBar,
    button::{Button, ButtonVariants as _},
    empty::{Empty, EmptyDescription, EmptyHeader, EmptyTitle},
    h_flex,
    input::{Input, InputEvent, InputState, Textarea, TextareaState},
    menu::ContextMenuExt as _,
    sidebar::{Sidebar, SidebarGroup, SidebarMenu, SidebarMenuItem},
    switch::Switch,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::component::StyledExt as _;
use gpui_kit::*;

pub fn open(cx: &mut App) {
    let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(760.), px(480.))),
        // Linux: matches StartupWMClass in the .desktop entry (xtask/src/package.rs).
        app_id: Some("__BUNDLE_ID__".into()),
        titlebar: Some(TitlebarOptions { title: Some(crate::store::APP_NAME.into()), ..TitleBar::title_bar_options() }),
        ..TitleBar::window_options()
    };
    gpui_kit::open_window(options, cx, |window, cx| cx.new(|cx| MainWindow::new(window, cx)))
        .detach_and_log_err(cx);
}

pub struct MainWindow {
    model: Entity<AppModel>,
    /// Windows and Linux: the app's menus, drawn in the title bar.
    #[cfg(not(target_os = "macos"))]
    menu_bar: Entity<gpui_kit::component::menu::AppMenuBar>,
    /// The editors for the selected item, rebuilt when the selection changes.
    detail: Option<Detail>,
    _subscriptions: Vec<Subscription>,
}

struct Detail {
    id: i64,
    title: Entity<InputState>,
    notes: Entity<TextareaState>,
    _subscriptions: Vec<Subscription>,
}

impl MainWindow {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let model = model(cx);
        let subscriptions = vec![
            cx.observe(&model, |_, _, cx| cx.notify()),
            // Light and dark follow the system.
            cx.observe_window_appearance(window, |_, window, cx| {
                gpui_kit::component::Theme::sync_system_appearance(Some(window), cx);
            }),
        ];
        Self {
            model,
            #[cfg(not(target_os = "macos"))]
            menu_bar: gpui_kit::component::menu::AppMenuBar::new(cx),
            detail: None,
            _subscriptions: subscriptions,
        }
    }

    /// Keeps the detail editors on the selected item.
    fn sync_detail(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let selected = self.model.read(cx).selected().cloned();
        match (&self.detail, selected) {
            (Some(detail), Some(item)) if detail.id == item.id => {}
            (_, None) => self.detail = None,
            (_, Some(item)) => {
                let title = cx.new(|cx| InputState::new(window, cx).placeholder("Title").default_value(item.title.clone()));
                let notes = cx.new(|cx| TextareaState::new(window, cx).placeholder("Notes").default_value(item.notes.clone()));
                let id = item.id;
                let subscriptions = vec![
                    cx.subscribe(&title, move |this, state, event: &InputEvent, cx| {
                        if matches!(event, InputEvent::Change) {
                            let text = state.read(cx).value().to_string();
                            this.model.update(cx, |model, cx| model.rename(id, &text, cx));
                        }
                    }),
                    cx.subscribe(&notes, move |this, state, event: &InputEvent, cx| {
                        if matches!(event, InputEvent::Change) {
                            let text = state.read(cx).value().to_string();
                            this.model.update(cx, |model, cx| model.edit(id, |item| item.notes = text, cx));
                        }
                    }),
                ];
                self.detail = Some(Detail { id, title, notes, _subscriptions: subscriptions });
            }
        }
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let current = self.model.read(cx).page;
        Sidebar::new("sidebar").w(px(212.)).child(
            SidebarGroup::new("Library").child(SidebarMenu::new().children(Page::ALL.map(|page| {
                let model = self.model.clone();
                SidebarMenuItem::new(page.title())
                    .id(SharedString::from(format!("page-{}", page.id())))
                    .icon(match page {
                        Page::All => IconName::Inbox,
                        Page::Starred => IconName::Star,
                    })
                    .active(page == current)
                    .on_click(move |_, _, cx| model.update(cx, |model, cx| model.show(page, cx)))
            }))),
        )
    }

    fn list(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let model = self.model.read(cx);
        let selection = model.selection;
        let page = model.page;
        let rows: Vec<_> = model
            .visible()
            .map(|item| {
                let id = item.id;
                let selected = selection == Some(id);
                let handle = self.model.clone();
                let menu_handle = self.model.clone();
                let row = h_flex()
                    .id(SharedString::from(format!("item-{id}")))
                    .role(Role::ListItem)
                    .aria_label(item.title.clone())
                    .h(px(32.))
                    .px(Space::MD)
                    .gap(Space::SM)
                    .rounded(cx.theme().radius)
                    .when(selected, |row| row.bg(cx.theme().list_active))
                    .when(!selected, |row| row.hover(|row| row.bg(cx.theme().list_hover)))
                    .child(div().flex_1().truncate().child(item.title.clone()))
                    .when(item.starred, |row| row.child(gpui_kit::component::Icon::new(IconName::StarFill).small().text_color(Palette::accent_text(cx))))
                    .on_click(move |_, _, cx| handle.update(cx, |model, cx| model.select(Some(id), cx)))
                    // Lets tests and the driver find the row: `click id:item-3`.
                    .test_support();
                div().id(SharedString::from(format!("item-menu-{id}"))).child(row).context_menu(move |menu, _, cx| {
                    menu_handle.update(cx, |model, cx| model.select(Some(id), cx));
                    menu.menu("Star", Box::new(ToggleStar)).separator().menu("Delete", Box::new(DeleteItem))
                })
            })
            .collect();
        let empty = rows.is_empty();
        v_flex()
            .id("item-list")
            .w(px(320.))
            .h_full()
            .flex_shrink_0()
            .border_r_1()
            .border_color(cx.theme().border)
            .p(Space::SM)
            .gap(Space::XS)
            .overflow_y_scroll()
            .grid_area("list", Space::SM)
            .children(rows)
            .when(empty, |list| {
                list.child(
                    Empty::new().border_0().header(
                        EmptyHeader::new()
                            .title(EmptyTitle::new().child(if page == Page::Starred { "No Starred Items" } else { "No Items" }))
                            .description(EmptyDescription::new().child("Press Command-N to add one.")),
                    ),
                )
            })
    }

    fn detail(&self, cx: &mut Context<Self>) -> AnyElement {
        let (Some(detail), Some(item)) = (&self.detail, self.model.read(cx).selected().cloned()) else {
            return Empty::new()
                .border_0()
                .header(EmptyHeader::new().title(EmptyTitle::new().child("No Selection")))
                .into_any_element();
        };
        let model = self.model.clone();
        v_flex()
            .flex_1()
            .p(Space::MARGIN)
            .gap(Space::LG)
            .grid_area("detail", Space::MARGIN)
            .child(div().w_full().grid_probe("title", "detail", Some("lead")).child(Input::new(&detail.title)))
            .child(
                div().grid_probe("starred", "detail", Some("lead")).child(
                    Switch::new("starred")
                        .label("Starred")
                        .checked(item.starred)
                        .on_change(move |_, _, cx| model.update(cx, |model, cx| model.toggle_star(item.id, cx))),
                ),
            )
            .child(div().w_full().h(px(160.)).grid_probe("notes", "detail", Some("lead")).child(Textarea::new(&detail.notes).h_full()))
            .into_any_element()
    }
}

impl MainWindow {
    #[cfg(not(target_os = "macos"))]
    fn menu_bar_element(&self) -> AnyElement {
        self.menu_bar.clone().into_any_element()
    }
    #[cfg(target_os = "macos")]
    fn menu_bar_element(&self) -> AnyElement {
        div().into_any_element()
    }
}

impl Render for MainWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.sync_detail(window, cx);
        let page = self.model.read(cx).page;
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(
                TitleBar::new()
                    .when(cfg!(not(target_os = "macos")), |this| this.child(self.menu_bar_element()))
                    .child(
                    h_flex()
                        .flex_1()
                        .pr(Space::SM)
                        .justify_between()
                        .child(div().font_semibold().child(page.title()))
                        .child(
                            Button::new("new-item")
                                .ghost()
                                .small()
                                .icon(IconName::Plus)
                                .tooltip_with_action("New Item", &NewItem, None)
                                .on_click(|_, window, cx| window.dispatch_action(Box::new(NewItem), cx)),
                        ),
                ),
            )
            .child(
                h_flex()
                    .flex_1()
                    .min_h_0()
                    .items_start()
                    .child(self.sidebar(cx))
                    .child(self.list(cx))
                    .child(self.detail(cx)),
            )
            .child(grid::overlay("main"))
    }
}
