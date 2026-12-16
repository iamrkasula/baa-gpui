//! UI tests: the real model and views in a headless window. No display, no
//! disk. Run with `cargo test`. Add a test for every story with behavior.
extern crate gpui_kit as gpui;
use gpui_kit::test::TestWindowExt as _;
use gpui_kit::{AppContext as _, TestAppContext};
use __CRATE_NAME__::app::{AppModel, Model};
use __CRATE_NAME__::store::Store;
use __CRATE_NAME__::ui::main_window::MainWindow;
use gpui_kit::component::Root;

fn model(cx: &mut TestAppContext) -> gpui_kit::Entity<AppModel> {
    // Tests never read or write the real prefs.json.
    __CRATE_NAME__::prefs::detach_for_tests();
    cx.update(|cx| {
        gpui_kit::init(cx);
        let model = cx.new(|_| AppModel::new(Store::in_memory()));
        cx.set_global(Model(model.clone()));
        model
    })
}

#[gpui_kit::test]
fn new_item_is_added_and_selected(cx: &mut TestAppContext) {
    let model = model(cx);
    model.update(cx, |model, cx| model.add_item("  Buy   milk ", cx));
    model.read_with(cx, |model, _| {
        assert_eq!(model.items().len(), 1);
        assert_eq!(model.items()[0].title, "Buy milk");
        assert_eq!(model.selection, Some(model.items()[0].id));
    });
}

#[gpui_kit::test]
fn starred_page_shows_only_starred_items(cx: &mut TestAppContext) {
    let model = model(cx);
    model.update(cx, |model, cx| {
        model.add_item("One", cx);
        model.add_item("Two", cx);
        let id = model.items()[0].id;
        model.toggle_star(id, cx);
        model.show(__CRATE_NAME__::core::Page::Starred, cx);
    });
    model.read_with(cx, |model, _| assert_eq!(model.visible().count(), 1));
}

#[gpui_kit::test]
fn clicking_a_row_selects_it(cx: &mut TestAppContext) {
    let model = model(cx);
    model.update(cx, |model, cx| {
        model.add_item("First", cx);
        model.add_item("Second", cx);
        model.select(None, cx);
    });
    let first = model.read_with(cx, |model, _| model.items()[1].id);
    cx.update(__CRATE_NAME__::ui::theme::init);
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| MainWindow::new(window, cx));
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.click(format!("item-{first}"), cx);
    });
    model.read_with(cx, |model, _| assert_eq!(model.selection, Some(first)));
}

/// The shortcut is Command-D on macOS and Control-D on Windows and Linux:
/// CI runs this on all three.
#[gpui_kit::test]
fn the_star_shortcut_stars_the_selected_item(cx: &mut TestAppContext) {
    let model = model(cx);
    cx.update(__CRATE_NAME__::app::bind_keys);
    model.update(cx, |model, cx| model.add_item("One", cx));
    let (_root, cx) = cx.add_window_view(|window, cx| {
        let view = cx.new(|cx| MainWindow::new(window, cx));
        Root::new(view, window, cx)
    });
    cx.update(|window, cx| {
        window.render_frame(cx);
        window.press(__CRATE_NAME__::shortcut!("d"), cx);
    });
    model.read_with(cx, |model, _| assert!(model.items()[0].starred));
}
