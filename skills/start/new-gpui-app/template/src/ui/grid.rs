//! The spacing scale. Every padding, gap, and size sits on a 4 px grid.
//!   APP_GRID=1 __APP_NAME__          draw the 8 px grid, area insets, and probes over the window
//!   APP_LAYOUT=<dir> __APP_NAME__    write <dir>/<window>.json with every probe after each frame
//! cargo xtask snap copies those files next to each PNG; `cargo xtask
//! check-layout` checks them.
//!
//! GPUI's own spacing helpers already sit on this grid: `p_1` is 4 px, `gap_2`
//! is 8 px, `p_4` is 16 px. The half steps (`p_0p5`, `gap_1p5`) are 2 and 6 px:
//! cargo xtask grid-lint flags them. Use these names in views, so a change to the
//! scale is one edit.
use gpui_kit::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Space;

impl Space {
    pub const XS: Pixels = px(4.);
    pub const SM: Pixels = px(8.);
    pub const MD: Pixels = px(12.);
    pub const LG: Pixels = px(16.);
    pub const XL: Pixels = px(20.);
    pub const XXL: Pixels = px(24.);
    pub const SECTION: Pixels = px(32.);
    /// Window and page margins.
    pub const MARGIN: Pixels = px(20.);
}

#[derive(Clone, Debug, serde::Serialize)]
struct Probe {
    kind: &'static str,
    name: String,
    area: String,
    edge: Option<String>,
    inset: f32,
    x: f32,
    y: f32,
    width: f32,
    height: f32,
}

thread_local! {
    /// The probes seen this frame, per window. The overlay takes them.
    static PROBES: RefCell<HashMap<WindowId, Vec<Probe>>> = RefCell::default();
    /// What each layout file holds, so a frame with no change writes nothing.
    static WRITTEN: RefCell<HashMap<String, String>> = RefCell::default();
}

fn grid_on() -> bool {
    static ON: OnceLock<bool> = OnceLock::new();
    *ON.get_or_init(|| std::env::var("APP_GRID").as_deref() == Ok("1"))
}

fn layout_dir() -> Option<&'static str> {
    static DIR: OnceLock<Option<String>> = OnceLock::new();
    DIR.get_or_init(|| std::env::var("APP_LAYOUT").ok().filter(|dir| !dir.is_empty())).as_deref()
}

/// True when probes measure: APP_GRID=1 or APP_LAYOUT set. Otherwise they cost nothing.
pub fn probes_on() -> bool {
    grid_on() || layout_dir().is_some()
}

/// A zero-size element that records the bounds of its parent.
fn measure(probe: Probe) -> impl IntoElement {
    canvas(
        move |bounds, window, _| {
            let mut probe = probe.clone();
            probe.x = f32::from(bounds.origin.x);
            probe.y = f32::from(bounds.origin.y);
            probe.width = f32::from(bounds.size.width);
            probe.height = f32::from(bounds.size.height);
            let id = window.window_handle().window_id();
            PROBES.with(|probes| probes.borrow_mut().entry(id).or_default().push(probe));
        },
        |_, _, _, _| {},
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

pub trait GridExt: ParentElement + Styled + Sized {
    /// Marks an area (a page, a card, a sheet). Probes inside it must sit on
    /// the 4 px grid and at least `inset` from its edges.
    fn grid_area(self, name: &str, inset: Pixels) -> Self {
        if !probes_on() {
            return self;
        }
        self.relative().child(measure(Probe {
            kind: "area",
            name: name.into(),
            area: name.into(),
            edge: None,
            inset: f32::from(inset),
            x: 0.,
            y: 0.,
            width: 0.,
            height: 0.,
        }))
    }

    /// Marks an element inside `area`. The probe measures the inside of a
    /// border, so put it on a wrapper `div()` around a bordered element. Elements with the same `edge` must
    /// share one leading edge. Pass `None` for elements that sit side by side.
    fn grid_probe(self, name: &str, area: &str, edge: Option<&str>) -> Self {
        if !probes_on() {
            return self;
        }
        self.relative().child(measure(Probe {
            kind: "probe",
            name: name.into(),
            area: area.into(),
            edge: edge.map(Into::into),
            inset: 0.,
            x: 0.,
            y: 0.,
            width: 0.,
            height: 0.,
        }))
    }
}

impl<E: ParentElement + Styled> GridExt for E {}

/// Put this last in each window's root element. It draws the grid when
/// APP_GRID=1 and writes `<APP_LAYOUT>/<file>.json` when APP_LAYOUT is set.
pub fn overlay(file: &'static str) -> impl IntoElement {
    canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let id = window.window_handle().window_id();
            let probes = PROBES.with(|probes| probes.borrow_mut().remove(&id)).unwrap_or_default();
            if let Some(dir) = layout_dir() {
                write_layout(dir, file, bounds.size, &probes);
            }
            if grid_on() {
                paint_grid(bounds, &probes, window);
            }
        },
    )
    .absolute()
    .top_0()
    .left_0()
    .size_full()
}

fn write_layout(dir: &str, file: &str, size: Size<Pixels>, probes: &[Probe]) {
    let mut probes = probes.to_vec();
    probes.sort_by(|a, b| (&a.area, a.y, a.x).partial_cmp(&(&b.area, b.y, b.x)).unwrap_or(std::cmp::Ordering::Equal));
    let json = serde_json::json!({
        "window": { "width": f32::from(size.width), "height": f32::from(size.height) },
        "probes": probes,
    });
    let text = serde_json::to_string_pretty(&json).unwrap_or_default();
    let path = format!("{dir}/{file}.json");
    let changed = WRITTEN.with(|written| written.borrow_mut().insert(path.clone(), text.clone()).as_ref() != Some(&text));
    if changed {
        let _ = std::fs::create_dir_all(dir);
        let _ = std::fs::write(&path, text);
    }
}

fn paint_grid(bounds: Bounds<Pixels>, probes: &[Probe], window: &mut Window) {
    let line = hsla(0.52, 0.9, 0.5, 0.12);
    let mut x = bounds.origin.x;
    while x <= bounds.right() {
        window.paint_quad(fill(Bounds::new(point(x, bounds.origin.y), size(px(0.5), bounds.size.height)), line));
        x += px(8.);
    }
    let mut y = bounds.origin.y;
    while y <= bounds.bottom() {
        window.paint_quad(fill(Bounds::new(point(bounds.origin.x, y), size(bounds.size.width, px(0.5))), line));
        y += px(8.);
    }
    for probe in probes {
        let rect = Bounds::new(point(px(probe.x), px(probe.y)), size(px(probe.width), px(probe.height)));
        if probe.kind == "area" {
            window.paint_quad(outline(rect, hsla(0.6, 0.9, 0.5, 0.6), BorderStyle::Solid));
            let inner = rect.dilate(-px(probe.inset));
            window.paint_quad(outline(inner, hsla(0.6, 0.9, 0.5, 0.35), BorderStyle::Dashed));
        } else {
            window.paint_quad(outline(rect, hsla(0.92, 0.9, 0.6, 0.8), BorderStyle::Solid));
        }
    }
}
