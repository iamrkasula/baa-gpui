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

/// Set by tests: preferences then start from the defaults and are never
/// written, so a test cannot change the user's real settings.
static DETACHED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn detach_for_tests() {
    DETACHED.store(true, std::sync::atomic::Ordering::Relaxed);
}

fn detached() -> bool {
    crate::store::is_overridden() || DETACHED.load(std::sync::atomic::Ordering::Relaxed)
}

impl Prefs {
    pub fn load() -> Self {
        if detached() {
            return Self::default();
        }
        std::fs::read(path())
            .ok()
            .and_then(|bytes| serde_json::from_slice(&bytes).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        if detached() {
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
