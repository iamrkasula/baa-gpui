//! Self-test for agents: runs the app's real functions on a test store in
//! the running app, prints PASS or FAIL per check, and quits with 0 or 1.
//!   APP_STORE=<temp>/__APP_NAME__-self.sqlite __APP_NAME__ --selftest
//! (cargo xtask selftest does this.) Add a check for every story with logic
//! that needs the whole app: windows, menus, the real store on disk.
//! Logic alone goes in a #[gpui_kit::test] in tests/ instead.
use crate::app::AppModel;
use crate::core::clean_title;
use gpui_kit::*;
use std::io::Write as _;

pub fn run(model: Entity<AppModel>, cx: &mut App) {
    if !crate::store::is_overridden() {
        println!("SELFTEST refused: set APP_STORE to a test file");
        std::process::exit(1);
    }
    let mut count = 0;
    let mut failures = 0;
    let mut check = |name: &str, ok: bool| {
        count += 1;
        if !ok {
            failures += 1;
        }
        println!("{} {name}", if ok { "PASS" } else { "FAIL" });
        let _ = std::io::stdout().flush();
    };

    let before = model.read(cx).items().len();
    model.update(cx, |model, cx| model.add_item("", cx));
    check("New Item adds one item", model.read(cx).items().len() == before + 1);
    check("the new item is selected", model.read(cx).selection.is_some());

    if let Some(id) = model.read(cx).selection {
        model.update(cx, |model, cx| model.toggle_star(id, cx));
        check("starring an item marks it starred", model.read(cx).selected().is_some_and(|item| item.starred));
        model.update(cx, |model, cx| model.delete(id, cx));
        check("deleting the item removes it", model.read(cx).items().len() == before);
    }
    check("titles are cleaned", clean_title("  Buy   milk ") == "Buy milk");

    println!(
        "{}",
        if failures == 0 { format!("SELFTEST PASS {count} checks") } else { format!("SELFTEST FAIL {failures} of {count} checks") }
    );
    let code = if failures == 0 { 0 } else { 1 };
    cx.quit();
    std::process::exit(code);
}
