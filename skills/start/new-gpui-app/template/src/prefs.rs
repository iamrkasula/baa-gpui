//! Small settings, saved as JSON next to the database:
//! <app data folder>/prefs.json (see store::support_dir)
//! Test and snapshot runs (APP_STORE set) read the defaults and never write.
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Prefs {
    /// An id from ui::theme::ACCENTS.
    pub accent: String,
    pub confirm_delete: bool,
    /// Settings reopens on the last tab.
    pub settings_tab: usize,
}

impl Default for Prefs {
    fn default() -> Self {
        Self { accent: crate::ui::theme::DEFAULT_ACCENT.into(), confirm_delete: true, settings_tab: 0 }
    }
}

impl Prefs {
    pub fn load() -> Self {
        if crate::store::is_overridden() {
            return Self::default();
        }
        std::fs::read(path())
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if crate::store::is_overridden() {
            return;
        }
        if let Ok(json) = serde_json::to_vec_pretty(self) {
            let _ = std::fs::write(path(), json);
        }
    }
}

fn path() -> std::path::PathBuf {
    crate::store::support_dir().join("prefs.json")
}
