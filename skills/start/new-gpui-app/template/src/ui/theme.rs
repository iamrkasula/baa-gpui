//! One accent color in three shades. Everything else is gpui-component's
//! light and dark theme. People pick the accent in Settings > Appearance.
//! Light and dark mode follow the system: there is no app-specific mode setting.
//!   APP_ACCENT=mint __APP_NAME__     run with another accent, to compare
use crate::app::{AppModel, model};
use gpui_kit::component::{ActiveTheme as _, Theme};
use gpui_kit::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shades {
    pub light: u32,
    pub base: u32,
    pub deep: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Accent {
    pub id: &'static str,
    pub name: &'static str,
    /// None follows the accent color in System Settings.
    pub shades: Option<Shades>,
    /// Text on the accent: white, or dark ink for bright accents like yellow.
    pub dark_text: bool,
}

const fn accent(id: &'static str, name: &'static str, light: u32, base: u32, deep: u32, dark_text: bool) -> Accent {
    Accent { id, name, shades: Some(Shades { light, base, deep }), dark_text }
}

/// The accent the app ships with. Keep "system", so the app follows the
/// accent people chose for their Mac.
pub const DEFAULT_ACCENT: &str = "system";

pub const ACCENTS: [Accent; 11] = [
    Accent { id: "system", name: "System", shades: None, dark_text: false },
    accent("blue", "Blue", 0x7CC0FF, 0x0A84FF, 0x0064D2, false),
    accent("indigo", "Indigo", 0xA5ADFF, 0x5E6AD2, 0x4650B8, false),
    accent("violet", "Violet", 0xB9A6FF, 0x7B5CFF, 0x6342E6, false),
    accent("pink", "Pink", 0xFF9CCB, 0xE84A93, 0xC0306F, false),
    accent("red", "Red", 0xFF8A9A, 0xE11D48, 0xBE123C, false),
    accent("orange", "Orange", 0xFFB87A, 0xF97316, 0xC2410C, false),
    accent("yellow", "Yellow", 0xFFE17A, 0xF5B800, 0x946800, true),
    accent("mint", "Mint", 0x8EEBC4, 0x2BC48A, 0x0F7A55, true),
    accent("teal", "Teal", 0x8BE9F5, 0x06B6D4, 0x0E7490, true),
    accent("graphite", "Graphite", 0xC7C7CC, 0x7C7C84, 0x55555C, false),
];

/// The app's brand color, or None. Like Apple's own apps, the brand shows
/// only while the Mac's accent is Multicolor. Any other Mac accent wins.
/// Example: Some(accent("brand", "Brand", 0x8EEBC4, 0x2BC48A, 0x0F7A55, true))
pub const BRAND: Option<Accent> = None;

impl Accent {
    pub fn find(id: &str) -> Accent {
        ACCENTS.iter().copied().find(|accent| accent.id == id).unwrap_or(ACCENTS[0])
    }

    /// The shades to draw with: "system" reads the Mac's accent.
    pub fn resolved(self) -> (Shades, bool) {
        if let Some(shades) = self.shades {
            return (shades, self.dark_text);
        }
        let mac = mac_accent();
        if mac.is_none()
            && let Some(brand) = BRAND.and_then(|brand| brand.shades.map(|shades| (shades, brand.dark_text)))
        {
            return brand;
        }
        let id = match mac {
            Some(-1) => "graphite",
            Some(0) => "red",
            Some(1) => "orange",
            Some(2) => "yellow",
            Some(3) => "mint",
            Some(5) => "violet",
            Some(6) => "pink",
            _ => "blue",
        };
        let accent = Accent::find(id);
        (accent.shades.expect("named accents have shades"), accent.dark_text)
    }
}

/// The Mac's accent number from System Settings, or None for Multicolor.
/// Windows and Linux: None, so "system" shows the brand color or blue.
#[cfg(not(target_os = "macos"))]
fn mac_accent() -> Option<i64> {
    None
}

/// The Mac's accent number from System Settings, or None for Multicolor.
#[cfg(target_os = "macos")]
fn mac_accent() -> Option<i64> {
    let output = std::process::Command::new("/usr/bin/defaults")
        .args(["read", "-g", "AppleAccentColor"])
        .output()
        .ok()?;
    String::from_utf8_lossy(&output.stdout).trim().parse().ok()
}

/// Accent tokens for views. Never hard-code an accent hex in a view.
pub struct Palette;

impl Palette {
    /// The flat accent color: fills, selection, focus rings.
    pub fn accent(cx: &App) -> Hsla {
        cx.theme().primary
    }

    /// Accent-colored text and symbols on a plain or tinted background: the
    /// deep shade in light mode, the light shade in dark mode, so both read.
    pub fn accent_text(cx: &App) -> Hsla {
        let (shades, _) = chosen(cx).resolved();
        rgb(if cx.theme().is_dark() { shades.light } else { shades.deep }).into()
    }

    /// Text and symbols on an accent fill.
    pub fn on_accent(cx: &App) -> Hsla {
        cx.theme().primary_foreground
    }
}

fn chosen(cx: &App) -> Accent {
    if let Ok(id) = std::env::var("APP_ACCENT") {
        return Accent::find(&id);
    }
    cx.try_global::<crate::app::Model>()
        .map(|model| Accent::find(&model.0.read(cx).prefs.accent))
        .unwrap_or(ACCENTS[0])
}

/// Follows the Mac's light or dark mode and keeps the accent on top of
/// whichever theme is loaded. Call once at startup.
pub fn init(cx: &mut App) {
    Theme::sync_system_appearance(None, cx);
    apply_accent(cx);
    // A mode change (the Mac, or the driver's `appearance`) reloads the
    // theme's colors. Put the accent back on top.
    cx.observe_global::<Theme>(apply_accent).detach();
    let model: Entity<AppModel> = model(cx);
    cx.observe(&model, |_, cx| apply_accent(cx)).detach();
}

/// Writes the accent into the theme tokens the components read.
pub fn apply_accent(cx: &mut App) {
    let (shades, dark_text) = chosen(cx).resolved();
    let base: Hsla = rgb(shades.base).into();
    let on: Hsla = if dark_text { rgb(0x16161C).into() } else { gpui_kit::white() };
    let theme = cx.theme();
    if theme.primary == base && theme.primary_foreground == on {
        return;
    }
    Theme::update(cx, |theme| {
        theme.primary = base;
        theme.primary_hover = base.opacity(0.9);
        theme.primary_active = base.opacity(0.8);
        theme.primary_foreground = on;
        theme.ring = base;
        theme.sidebar_primary = base;
        theme.sidebar_primary_foreground = on;
        theme.button_primary = base;
        theme.button_primary_hover = base.opacity(0.9);
        theme.button_primary_active = base.opacity(0.8);
        theme.button_primary_foreground = on;
        theme.link = base;
        theme.caret = base;
        theme.list_active = base.opacity(0.16);
        theme.list_active_border = base;
        theme.selection = base.opacity(0.3);
    });
}
