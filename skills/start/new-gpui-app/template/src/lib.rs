//! __APP_NAME__: the app as a library, so `main.rs`, the tests in `tests/`, and
//! the self-test share one copy of every view and rule.
//!
//! __APP_NAME__                        the app
//! APP_STORE=<file> __APP_NAME__       use another database (tests, snapshots, experiments)
//! APP_SEED=1 __APP_NAME__             fill an empty test store with sample items (cargo xtask snap)
//! __APP_NAME__ --selftest             run the self-test on a test store and quit with 0 or 1 (cargo xtask selftest)
//! APP_ACCENT=<id> __APP_NAME__        run with another accent from ACCENTS (ui/theme.rs)
//! APP_GRID=1 __APP_NAME__             draw the 8 px grid and the layout probes over the window
//! APP_LAYOUT=<dir> __APP_NAME__       write <dir>/<window>.json with the layout probes after every frame (cargo xtask snap)
extern crate gpui_kit as gpui;

pub mod app;
pub mod core;
pub mod prefs;
pub mod seed;
pub mod selftest;
pub mod store;
pub mod ui;

pub use app::{AppModel, run};
