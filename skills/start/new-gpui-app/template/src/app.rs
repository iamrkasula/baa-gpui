//! App-wide state that menus, key bindings, and views share, plus startup:
//! windows, menus, and key bindings.
use crate::core::{Item, Page, clean_title};
use crate::prefs::Prefs;
use crate::store::{self, Store};
use crate::ui;
use gpui_kit::*;

actions!(
    __CRATE_NAME__,
    [Quit, NewItem, DeleteItem, ToggleStar, OpenSettings, ShowAll, ShowStarred]
);

/// The one place app state changes. Views read it and call its methods;
/// they never write to the store themselves.
pub struct AppModel {
    store: Store,
    items: Vec<Item>,
    pub page: Page,
    pub selection: Option<i64>,
    pub prefs: Prefs,
}

impl AppModel {
    pub fn new(store: Store) -> Self {
        let items = store.items().unwrap_or_default();
        Self { store, items, page: Page::All, selection: None, prefs: Prefs::load() }
    }

    /// Every item, newest first.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The items on the current page.
    pub fn visible(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|item| self.page.shows(item))
    }

    pub fn selected(&self) -> Option<&Item> {
        let id = self.selection?;
        self.items.iter().find(|item| item.id == id)
    }

    pub fn show(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        if self.selected().is_some_and(|item| !page.shows(item)) {
            self.selection = None;
        }
        cx.notify();
    }

    pub fn select(&mut self, id: Option<i64>, cx: &mut Context<Self>) {
        self.selection = id;
        cx.notify();
    }

    pub fn add_item(&mut self, title: &str, cx: &mut Context<Self>) {
        let starred = self.page == Page::Starred;
        match self.store.insert(title, starred, store::now()) {
            Ok(item) => {
                self.selection = Some(item.id);
                self.items.insert(0, item);
            }
            Err(error) => eprintln!("could not add the item: {error:#}"),
        }
        cx.notify();
    }

    /// Applies `change` to one item, saves it, and redraws.
    pub fn edit(&mut self, id: i64, change: impl FnOnce(&mut Item), cx: &mut Context<Self>) {
        let Some(item) = self.items.iter_mut().find(|item| item.id == id) else { return };
        let before = item.clone();
        change(item);
        if *item == before {
            return;
        }
        if let Err(error) = self.store.update(item) {
            eprintln!("could not save the item: {error:#}");
            *item = before;
        }
        cx.notify();
    }

    pub fn rename(&mut self, id: i64, title: &str, cx: &mut Context<Self>) {
        let title = clean_title(title);
        self.edit(id, |item| item.title = title, cx);
    }

    pub fn toggle_star(&mut self, id: i64, cx: &mut Context<Self>) {
        self.edit(id, |item| item.starred = !item.starred, cx);
    }

    pub fn delete(&mut self, id: i64, cx: &mut Context<Self>) {
        if let Err(error) = self.store.delete(id) {
            eprintln!("could not delete the item: {error:#}");
            return;
        }
        self.items.retain(|item| item.id != id);
        if self.selection == Some(id) {
            self.selection = None;
        }
        cx.notify();
    }

    pub fn update_prefs(&mut self, change: impl FnOnce(&mut Prefs), cx: &mut Context<Self>) {
        change(&mut self.prefs);
        self.prefs.save();
        cx.notify();
    }
}

/// The model, reachable from actions and every window.
pub struct Model(pub Entity<AppModel>);
impl Global for Model {}

pub fn model(cx: &App) -> Entity<AppModel> {
    cx.global::<Model>().0.clone()
}

/// Opens the database and the main window. `main.rs` calls this.
pub fn run() {
    // tools/snap.sh asks which pages and Settings tabs to capture.
    if std::env::args().any(|arg| arg == "--pages") {
        for page in Page::ALL {
            println!("page\t{}\t{}\tsidebar", page.id(), page.title());
        }
        for tab in ui::settings_window::SettingsTab::ALL {
            println!("settings\t{}\t{}\tsettings-tabs", tab.id(), tab.title());
        }
        return;
    }
    let selftest = std::env::args().any(|arg| arg == "--selftest");
    gpui_kit::application().with_assets(gpui_kit::assets::Assets).run(move |cx| {
        gpui_kit::init(cx);
        let store = match Store::open(&store::path()) {
            Ok(store) => store,
            Err(error) => {
                eprintln!("{error:#}");
                cx.quit();
                return;
            }
        };
        crate::seed::insert_if_requested(&store);
        let model = cx.new(|_| AppModel::new(store));
        cx.set_global(Model(model.clone()));
        ui::theme::init(cx);
        bind_keys(cx);
        set_menus(cx);
        ui::main_window::open(cx);
        // Quit when the last window closes, like a single-window Mac app.
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        cx.activate(true);
        if selftest {
            crate::selftest::run(model, cx);
        }
    });
}

/// Every action has a key binding and a menu item.
/// `cmd` is Command. For Windows and Linux builds, bind `ctrl` too.
pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("cmd-q", Quit, None),
        KeyBinding::new("cmd-n", NewItem, None),
        KeyBinding::new("cmd-backspace", DeleteItem, None),
        KeyBinding::new("cmd-d", ToggleStar, None),
        KeyBinding::new("cmd-,", OpenSettings, None),
        KeyBinding::new("cmd-1", ShowAll, None),
        KeyBinding::new("cmd-2", ShowStarred, None),
    ]);
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.on_action(|_: &NewItem, cx| model(cx).update(cx, |model, cx| model.add_item("", cx)));
    cx.on_action(|_: &DeleteItem, cx| {
        model(cx).update(cx, |model, cx| {
            if let Some(id) = model.selection {
                model.delete(id, cx);
            }
        })
    });
    cx.on_action(|_: &ToggleStar, cx| {
        model(cx).update(cx, |model, cx| {
            if let Some(id) = model.selection {
                model.toggle_star(id, cx);
            }
        })
    });
    cx.on_action(|_: &ShowAll, cx| model(cx).update(cx, |model, cx| model.show(Page::All, cx)));
    cx.on_action(|_: &ShowStarred, cx| model(cx).update(cx, |model, cx| model.show(Page::Starred, cx)));
    cx.on_action(|_: &OpenSettings, cx| ui::settings_window::open(cx));
}

fn set_menus(cx: &mut App) {
    cx.set_menus([
        Menu::new(store::APP_NAME).items([
            MenuItem::action("Settings…", OpenSettings),
            MenuItem::separator(),
            MenuItem::os_submenu("Services", SystemMenuType::Services),
            MenuItem::separator(),
            MenuItem::action(format!("Quit {}", store::APP_NAME), Quit),
        ]),
        Menu::new("File").items([MenuItem::action("New Item", NewItem)]),
        Menu::new("Item").items([
            MenuItem::action("Star", ToggleStar),
            MenuItem::separator(),
            MenuItem::action("Delete", DeleteItem),
        ]),
        Menu::new("View").items([
            MenuItem::action("All Items", ShowAll),
            MenuItem::action("Starred", ShowStarred),
        ]),
    ]);
}
