# Kit parts in GPUI

Every shape here compiles against `gpui-kit = "=1.0.0"`. The kit lives in
`src/kit/`: `tokens.rs`, `typography.rs`, `icons.rs`, one file per part
family, and `gallery.rs`. Imports for all of them:

```rust
use gpui_kit::*;
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::component::{ActiveTheme as _, Icon, IconName, h_flex, v_flex};
```

## Contents

- Tokens
- Type
- Part states
- Buttons
- Sidebar rows with keyboard navigation
- Icons
- Theme first
- Window chrome
- Gallery

## Tokens

Three layers in `src/kit/tokens.rs`. `palette` is raw colors, read only
here. `Ink` gives each color a job and a light and dark value. `Metric`
holds sizes.

```rust
pub mod palette {
    pub const GRAY_50: u32 = 0xF7F7F8;
    pub const GRAY_100: u32 = 0xEEEEF0;
    pub const GRAY_800: u32 = 0x26262B;
    pub const GRAY_900: u32 = 0x1A1A1E;
    pub const GRAY_500: u32 = 0x8A8A93;
    pub const INK_950: u32 = 0x111114;
    pub const BLUE_500: u32 = 0x3D7BFD;
    pub const BLUE_300: u32 = 0x8FB3FF;
    pub const BLUE_700: u32 = 0x1F57D6;
}

/// Meaning: what a color is for, with a light and a dark value. Parts read only this.
pub struct Ink;
impl Ink {
    fn pick(cx: &App, light: u32, dark: u32) -> Hsla {
        rgb(if cx.theme().mode.is_dark() { dark } else { light }).into()
    }
    pub fn text(cx: &App) -> Hsla { Self::pick(cx, palette::INK_950, palette::GRAY_50) }
    pub fn muted(cx: &App) -> Hsla { Self::pick(cx, palette::GRAY_500, palette::GRAY_500) }
    pub fn surface(cx: &App) -> Hsla { Self::pick(cx, palette::GRAY_50, palette::GRAY_900) }
    pub fn hover(cx: &App) -> Hsla { Self::pick(cx, palette::GRAY_100, palette::GRAY_800) }
    pub fn accent(cx: &App) -> Hsla { Self::pick(cx, palette::BLUE_500, palette::BLUE_500) }
    pub fn accent_text(cx: &App) -> Hsla { Self::pick(cx, palette::BLUE_700, palette::BLUE_300) }
    pub fn selection(cx: &App) -> Hsla { Self::accent(cx).opacity(0.14) }
}

pub struct Metric;
impl Metric {
    pub const ROW: Pixels = px(28.);
    pub const BUTTON: Pixels = px(28.);
    pub const ICON: Pixels = px(16.);
    pub const RADIUS: Pixels = px(8.);
}
```

## Type

Roles, never sizes, in views: `.kit_type(KitType::Body)`.

```rust
#[derive(Clone, Copy)]
pub enum KitType { Title, Body, Label, Section, Meta }

pub trait KitTypeExt: Styled + Sized {
    fn kit_type(self, role: KitType) -> Self {
        let (size, weight, height) = match role {
            KitType::Title => (px(20.), FontWeight::SEMIBOLD, px(24.)),
            KitType::Body => (px(13.), FontWeight::NORMAL, px(18.)),
            KitType::Label => (px(13.), FontWeight::MEDIUM, px(16.)),
            KitType::Section => (px(11.), FontWeight::SEMIBOLD, px(16.)),
            KitType::Meta => (px(11.), FontWeight::NORMAL, px(14.)),
        };
        self.text_size(size).font_weight(weight).line_height(height)
    }
}
impl<E: Styled> KitTypeExt for E {}
```

A bundled font: put the `.ttf` files in `assets/fonts/`, load them once in
`run` with `cx.text_system().add_fonts(vec![include_bytes!("../assets/fonts/Brand-Regular.ttf").as_slice().into()])`,
then `.font_family("Brand")` in the heading roles only. Body and labels
stay in the system font.

## Part states

Every part has rest, hover, pressed, selected, focused, and disabled, in
light and dark. GPUI gives hover (`.hover`) and pressed (`.active`) as style
refinements; selected and disabled come from the part's own fields; focus
from a `FocusHandle` (`track_focus` and `.focus(|style| ...)`). The gallery
cannot hover, so each part takes a forced state:

```rust
#[derive(Clone, Copy, Default, PartialEq)]
pub enum Forced { #[default] None, Hover, Pressed }
```

## Buttons

A part is a `RenderOnce` struct with builder methods, like GPUI Kit's own.
It keeps an id, a role, and a label, so the keyboard, tests, the driver,
and VoiceOver reach it.

```rust
#[derive(IntoElement)]
pub struct KitButton {
    id: ElementId,
    label: SharedString,
    icon: Option<KitIcon>,
    primary: bool,
    disabled: bool,
    forced: Forced,
    on_click: Option<Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
}

impl KitButton {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self { id: id.into(), label: label.into(), icon: None, primary: false, disabled: false, forced: Forced::None, on_click: None }
    }
    pub fn icon(mut self, icon: KitIcon) -> Self { self.icon = Some(icon); self }
    pub fn primary(mut self) -> Self { self.primary = true; self }
    pub fn disabled(mut self, disabled: bool) -> Self { self.disabled = disabled; self }
    pub fn forced(mut self, forced: Forced) -> Self { self.forced = forced; self }
    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for KitButton {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (bg, fg) = if self.primary { (Ink::accent(cx), gpui_kit::white()) } else { (Ink::surface(cx), Ink::text(cx)) };
        let hover_bg = if self.primary { bg.opacity(0.9) } else { Ink::hover(cx) };
        let pressed_bg = if self.primary { bg.opacity(0.8) } else { Ink::hover(cx).opacity(0.7) };
        let rest_bg = match self.forced { Forced::Hover => hover_bg, Forced::Pressed => pressed_bg, Forced::None => bg };
        h_flex()
            .id(self.id)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .h(Metric::BUTTON)
            .px_3()
            .gap_2()
            .rounded(Metric::RADIUS)
            .bg(rest_bg)
            .text_color(fg)
            .kit_type(KitType::Label)
            .when(self.disabled, |this| this.opacity(0.45))
            .when(!self.disabled, |this| {
                this.cursor_pointer()
                    .hover(move |style| style.bg(hover_bg))
                    .active(move |style| style.bg(pressed_bg))
                    .when_some(self.on_click, |this, handler| this.on_click(handler))
            })
            .when_some(self.icon, |this, icon| this.child(icon.icon()))
            .child(self.label)
    }
}
```

## Sidebar rows with keyboard navigation

The row's text turns medium when selected, and the selection fill dims when
the window is inactive, like the system sidebar.

```rust
#[derive(IntoElement)]
pub struct KitRow { id: ElementId, label: SharedString, icon: KitIcon, selected: bool, active_window: bool }

impl KitRow {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, icon: KitIcon) -> Self {
        Self { id: id.into(), label: label.into(), icon, selected: false, active_window: true }
    }
    pub fn selected(mut self, selected: bool) -> Self { self.selected = selected; self }
}

impl RenderOnce for KitRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let active = self.active_window && window.is_window_active();
        let fill = if active { Ink::selection(cx) } else { Ink::hover(cx) };
        let hover = Ink::hover(cx);
        h_flex()
            .id(self.id)
            .role(Role::TreeItem)
            .aria_label(self.label.clone())
            .h(Metric::ROW)
            .px_2()
            .gap_2()
            .rounded(Metric::RADIUS)
            .text_color(Ink::text(cx))
            .kit_type(if self.selected { KitType::Label } else { KitType::Body })
            .when(self.selected, |this| this.bg(fill))
            .when(!self.selected, |this| this.hover(move |style| style.bg(hover)))
            .child(div().text_color(if self.selected && active { Ink::accent_text(cx) } else { Ink::muted(cx) }).child(self.icon.icon()))
            .child(div().flex_1().truncate().child(self.label))
    }
}
```

The list that holds the rows owns the keyboard: a `FocusHandle`, a key
context ("KitSidebar"), and `up` and `down` actions that move the model's
selection (`mac-design` patterns.md, "List keyboard navigation").

## Icons

Views name a `KitIcon`, never an `IconName` or a file, so the whole set can
change in one place.

```rust
#[derive(Clone, Copy)]
pub enum KitIcon { Inbox, Star, Plus, Trash, Search }
impl KitIcon {
    pub fn icon(self) -> Icon {
        let name = match self {
            KitIcon::Inbox => IconName::Inbox,
            KitIcon::Star => IconName::Star,
            KitIcon::Plus => IconName::Plus,
            KitIcon::Trash => IconName::Delete,
            KitIcon::Search => IconName::Search,
        };
        Icon::new(name).size(Metric::ICON)
    }
}
```

- GPUI Kit ships 101 Lucide icons by default. More Lucide icons:
  `icon_assets!(ExtraIcons, [Table, Database])` composed with `Assets` in
  your `AssetSource` (the Sift app does this).
- A set of your own: SVG files in `assets/icons/`, served by your
  `AssetSource`, shown with `svg().path("icons/inbox.svg").size(Metric::ICON).text_color(...)`.
  Draw them as single-color outlines; GPUI tints the whole SVG with the
  text color.
- One size, one stroke weight, one corner style for the whole set.

## Theme first

Before writing parts, change what GPUI Kit's own controls read. Most of a
new feel is the theme:

```rust
Theme::update(cx, |theme| {   // gpui_kit::component::Theme; runs again on light/dark change
    theme.radius = px(6.);
    theme.radius_lg = px(10.);
    theme.font_size = px(13.);
    theme.font_family = "Inter".into();
    theme.sidebar = if theme.mode.is_dark() { rgb(palette::GRAY_900).into() } else { rgb(palette::GRAY_50).into() };
});
```

Re-apply it in `cx.observe_global::<Theme>` like the template's
`apply_accent`, because switching light and dark reloads the theme. Write
parts only where the theme cannot reach: a row shape, a button with a
different structure, an icon set.

## Window chrome

For a fully custom top bar, keep GPUI Kit's `TitleBar` as the frame (it
places the traffic lights and handles dragging and double-click to zoom)
and fill it with kit parts. To move the traffic lights:

```rust
titlebar: Some(TitlebarOptions {
    title: Some("Tasks".into()),
    appears_transparent: true,
    traffic_light_position: Some(point(px(16.), px(16.))),
    ..Default::default()
}),
```

A bar of your own without `TitleBar`: give its empty space
`.window_control_area(WindowControlArea::Drag)`, and never put that on a
button. Menus, context menus, dialogs, and file pickers stay GPUI Kit's
and the system's.

## Gallery

`src/kit/gallery.rs` shows every part in every state. `run` opens it
instead of the main window when `APP_KIT_GALLERY=1` is set, and `--pages`
prints a `gallery` page, so `cargo xtask snap` captures it in light and dark.

```rust
pub struct KitGallery;
impl Render for KitGallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let states = [("rest", Forced::None), ("hover", Forced::Hover), ("pressed", Forced::Pressed)];
        v_flex()
            .size_full()
            .p_5()
            .gap_6()
            .bg(Ink::surface(cx))
            .child(div().kit_type(KitType::Title).child("Kit"))
            .child(div().kit_type(KitType::Section).text_color(Ink::muted(cx)).child("BUTTONS"))
            .child(h_flex().gap_3().children(states.iter().map(|(name, forced)| {
                KitButton::new(SharedString::from(format!("b-{name}")), *name).forced(*forced)
            })).child(KitButton::new("b-primary", "Primary").primary()).child(KitButton::new("b-off", "Disabled").disabled(true)))
            .child(div().kit_type(KitType::Section).text_color(Ink::muted(cx)).child("SIDEBAR ROWS"))
            .child(v_flex().w(px(220.)).gap_1()
                .child(KitRow::new("r1", "Inbox", KitIcon::Inbox).selected(true))
                .child(KitRow::new("r2", "Starred", KitIcon::Star)))
    }
}
```
