//! The Settings window (Command-Comma). One tab per topic, at most about
//! six. Add a case to SettingsTab for a new tab.
use crate::app::{AppModel, model};
use crate::ui::grid::{self, GridExt as _, Space};
use crate::ui::theme::{ACCENTS, Accent, Palette};
use gpui_kit::component::{
    ActiveTheme as _, TitleBar, h_flex,
    switch::Switch,
    tab::{Tab, TabBar},
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::component::StyledExt as _;
use gpui_kit::*;

/// The Settings tabs. cargo xtask snap walks through every case.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsTab {
    General,
    Appearance,
}

impl SettingsTab {
    pub const ALL: [SettingsTab; 2] = [SettingsTab::General, SettingsTab::Appearance];

    pub fn id(self) -> &'static str {
        match self {
            SettingsTab::General => "general",
            SettingsTab::Appearance => "appearance",
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            SettingsTab::General => "General",
            SettingsTab::Appearance => "Appearance",
        }
    }
}

/// Opens Settings, or brings the open one to the front.
pub fn open(cx: &mut App) {
    for handle in cx.windows() {
        if let Some(settings) = handle.downcast::<gpui_kit::component::Root>()
            && settings
                .update(cx, |root, window, cx| {
                    let is_settings = root.view().clone().downcast::<SettingsWindow>().is_ok();
                    if is_settings {
                        window.activate_window();
                    }
                    let _ = cx;
                    is_settings
                })
                .unwrap_or(false)
        {
            return;
        }
    }
    let bounds = Bounds::centered(None, size(px(560.), px(420.)), cx);
    let options = WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        is_resizable: false,
        is_minimizable: false,
        titlebar: Some(TitlebarOptions { title: Some("Settings".into()), ..TitleBar::title_bar_options() }),
        ..TitleBar::window_options()
    };
    gpui_kit::open_window(options, cx, |_, cx| cx.new(|cx| SettingsWindow::new(cx))).detach_and_log_err(cx);
}

pub struct SettingsWindow {
    model: Entity<AppModel>,
    _subscription: Subscription,
}

impl SettingsWindow {
    fn new(cx: &mut Context<Self>) -> Self {
        let model = model(cx);
        let subscription = cx.observe(&model, |_, _, cx| cx.notify());
        Self { model, _subscription: subscription }
    }

    fn tab(&self, cx: &App) -> SettingsTab {
        SettingsTab::ALL.get(self.model.read(cx).prefs.settings_tab).copied().unwrap_or(SettingsTab::General)
    }

    fn general(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let confirm = self.model.read(cx).prefs.confirm_delete;
        let model = self.model.clone();
        section("Items", cx).child(
            div().grid_probe("confirm-delete", "settings", Some("lead")).child(
                Switch::new("confirm-delete")
                    .label("Ask before deleting items")
                    .checked(confirm)
                    .on_change(move |checked, _, cx| {
                        let checked = *checked;
                        model.update(cx, |model, cx| model.update_prefs(|prefs| prefs.confirm_delete = checked, cx));
                    }),
            ),
        )
    }

    fn appearance(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let chosen = Accent::find(&self.model.read(cx).prefs.accent);
        let swatches = ACCENTS.map(|accent| {
            let model = self.model.clone();
            let selected = accent.id == chosen.id;
            let (shades, _) = accent.resolved();
            div()
                .id(SharedString::from(format!("accent-{}", accent.id)))
                .size(px(20.))
                .rounded_full()
                .bg(rgb(shades.base))
                .border_1()
                .border_color(cx.theme().foreground.opacity(0.15))
                .when(selected, |swatch| swatch.border_2().border_color(cx.theme().foreground))
                .cursor_pointer()
                .tooltip(move |window, cx| gpui_kit::component::tooltip::Tooltip::new(accent.name).build(window, cx))
                .role(Role::RadioButton)
                .aria_label(accent.name)
                .on_click(move |_, _, cx| {
                    model.update(cx, |model, cx| model.update_prefs(|prefs| prefs.accent = accent.id.into(), cx))
                })
                .test_support()
        });
        section("Accent color", cx)
            .child(h_flex().gap(Space::SM).grid_probe("swatches", "settings", Some("lead")).children(swatches))
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .grid_probe("accent-name", "settings", Some("lead"))
                    .child(chosen.name),
            )
            .child(div().w_full().grid_probe("preview", "settings", Some("lead")).child(preview(cx)))
    }
}

fn section(title: &str, cx: &App) -> Div {
    v_flex()
        .gap(Space::MD)
        .child(div().text_sm().font_semibold().text_color(cx.theme().muted_foreground).child(title.to_string()))
}

/// A small picture of the app in the chosen accent: a selected row, a tag,
/// and a button. It redraws as people pick a color. Swap the sample words
/// for ones from this app.
fn preview(cx: &App) -> Div {
    let accent = Palette::accent(cx);
    v_flex()
        .w_full()
        .p(Space::MD)
        .gap(Space::SM)
        .rounded(cx.theme().radius_lg)
        .border_1()
        .border_color(cx.theme().border)
        .child(
            h_flex()
                .h(px(28.))
                .px(Space::SM)
                .rounded(cx.theme().radius)
                .bg(accent)
                .text_color(Palette::on_accent(cx))
                .child("Inbox"),
        )
        .child(
            h_flex()
                .gap(Space::SM)
                .child("Ship the first build")
                .child(
                    div()
                        .px(Space::SM)
                        .rounded_full()
                        .text_xs()
                        .bg(accent.opacity(0.15))
                        .text_color(Palette::accent_text(cx))
                        .child("Today"),
                ),
        )
}

impl Render for SettingsWindow {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tab = self.tab(cx);
        let model = self.model.clone();
        v_flex()
            .size_full()
            .bg(cx.theme().background)
            .text_color(cx.theme().foreground)
            .child(TitleBar::new().child(div().font_semibold().child("Settings")))
            .child(
                h_flex().px(Space::MARGIN).pt(Space::LG).child(
                    TabBar::new("settings-tabs")
                        .segmented()
                        .selected_index(SettingsTab::ALL.iter().position(|t| *t == tab).unwrap_or(0))
                        .children(SettingsTab::ALL.map(|tab| Tab::new().label(tab.title())))
                        .on_click(move |index, _, cx| {
                            let index = *index;
                            model.update(cx, |model, cx| model.update_prefs(|prefs| prefs.settings_tab = index, cx));
                        }),
                ),
            )
            .child(
                v_flex()
                    .flex_1()
                    .p(Space::MARGIN)
                    .gap(Space::XXL)
                    .grid_area("settings", Space::MARGIN)
                    .map(|page| match tab {
                        SettingsTab::General => page.child(self.general(cx)),
                        SettingsTab::Appearance => page.child(self.appearance(cx)),
                    }),
            )
            .child(grid::overlay("settings"))
    }
}
