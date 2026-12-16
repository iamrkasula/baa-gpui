// Windows: a release build is a GUI app, so no console window opens with it.
// Debug builds keep the console for logs, tests, and the driver.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
extern crate gpui_kit as gpui;

fn main() {
    __CRATE_NAME__::run();
}
