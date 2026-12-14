# Menus

The menu bar, context menus, and the Dock menu, from the HIG (The menu bar,
Menus, Context menus, Dock menus, June 2026). Every command in the app
lives in the menu bar, even rare ones: Full Keyboard Access and Help >
Search reach it there.

A menu bar app (LSUIElement) has a main menu only while one of its windows
is open. Its status item menu plays the menu bar's role and may show the
person's global shortcuts. Its main menu needs App (with Settings...),
Edit, Window, and Help.

## Contents

- Menu bar order
- Labels
- Icons
- Context menus
- Dock menu
- GPUI

## Menu bar order

App, File, Edit, Format, View, your own menus, Window, Help. Your own menus
follow the app's structure, most general first (Mail: Mailbox, Message).

| Menu | What goes there |
|---|---|
| App | About <App> (name of 16 characters or fewer, no version), Settings... (Command-comma), app items, Services, Hide, Hide Others, Show All, Quit |
| File | New <Noun> ("New Event", never just "New"), Open..., Open Recent (names, not paths, plus Clear Menu), Close, Duplicate rather than Save As, Rename..., Move To..., Export As... only for other formats. An app without files renames or drops File |
| Edit | Undo and Redo that name the action ("Undo Typing", "Redo Paste"), Cut, Copy, Paste, Delete (never Erase or Clear), Select All, Find. The system adds Dictation and Emoji |
| View | Show/Hide Sidebar, Show/Hide Toolbar, Show/Hide Inspector, Enter Full Screen. Keep View even when it only holds Enter Full Screen |
| Window | Minimize, Zoom, Bring All to Front, then open windows in alphabetical order. Keep it with one window. No panels in the list. Zoom never enters full screen |
| Help | <App> Help, then a few items after a separator |

## Labels

- A verb or verb phrase in title case, no articles: "Add Bookmark".
- An ellipsis when the command asks for more input before it acts
  ("Rename...", "Export As...").
- A toggled item changes its label with the state ("Show Map", "Hide Map").
  Add a verb when the noun alone is unclear ("Turn Grid On").
- A checkmark marks an attribute that is on (Bold). Offer one item that
  clears several (Plain).
- A submenu when one word repeats in more than two items ("Sort By"). One
  level deep, about five items. A submenu stays enabled even when all its
  items are not.
- Items that do not apply stay visible and get disabled in the menu bar.
- Option-key (dynamic) items: one modifier, menu bar only, never the only
  way to do something.

## Icons

- Few and on purpose: key actions, key features, places, devices, and
  visual ideas (rotate, flip).
- All items in a group get an icon, or none do. In a group of related items
  (Copy, Copy Link, Copy as Markdown) only the first gets the symbol.
- No icon when no symbol clearly fits. Use the standard symbols from
  design-rules.md rule 65.
- GPUI's menu bar items carry no icons. Context menus from GPUI Kit can
  (`menu.menu_with_icon`); follow the same rules there.

## Context menus

- Hide items that do not apply. Cut, Copy, and Paste may stay dimmed.
- No keyboard shortcuts shown. They belong in the menu bar.
- About three groups, the most frequent first, at most one submenu level.
- A title only when it adds something, such as "3 Items Selected".
- Every command here also lives in the menu bar.
- Offer context menus the same way everywhere an item can be acted on.

## Dock menu

A few high-value items for when the app is not in front (Mail: Get New
Mail, New Message), plus the open windows the system adds. Each item also
exists elsewhere in the app.

```rust
cx.set_dock_menu(vec![MenuItem::action("New Task", NewTask)]);   // the same action as File > New Task
```

## GPUI

```rust
cx.set_menus([
    Menu::new("Tasks").items([
        MenuItem::action("About Tasks", About),
        MenuItem::separator(),
        MenuItem::action("Settings…", OpenSettings),
        MenuItem::separator(),
        MenuItem::os_submenu("Services", SystemMenuType::Services),
        MenuItem::separator(),
        MenuItem::action("Hide Tasks", Hide),
        MenuItem::action("Hide Others", HideOthers),
        MenuItem::action("Show All", ShowAll),
        MenuItem::separator(),
        MenuItem::action("Quit Tasks", Quit),
    ]),
    Menu::new("File").items([
        MenuItem::action("New Task", NewTask),
        MenuItem::separator(),
        MenuItem::action("Close Window", CloseWindow),
    ]),
    Menu::new("Edit").items([
        MenuItem::os_action("Undo", Undo, OsAction::Undo),
        MenuItem::os_action("Redo", Redo, OsAction::Redo),
        MenuItem::separator(),
        MenuItem::os_action("Cut", Cut, OsAction::Cut),
        MenuItem::os_action("Copy", Copy, OsAction::Copy),
        MenuItem::os_action("Paste", Paste, OsAction::Paste),
        MenuItem::os_action("Select All", SelectAll, OsAction::SelectAll),
    ]),
    Menu::new("View").items([MenuItem::action("Hide Sidebar", ToggleSidebar)]),
    Menu::new("Window").items([MenuItem::action("Minimize", Minimize), MenuItem::action("Zoom", Zoom)]),
]);
```

- The shortcut shown in a menu comes from the action's key binding. An
  action with no binding shows none.
- `os_action` ties Edit items to the system, so text fields get Cut, Copy,
  and Paste from the menu. GPUI Kit's `Input` handles its own copy and
  paste actions; bind them with the `Input` key context.
- Hide, Hide Others, Show All: `cx.hide()`, `cx.hide_other_apps()`,
  `cx.unhide_other_apps()`. Minimize and Zoom: `window.minimize_window()`,
  `window.zoom_window()`.
- A label that changes with state ("Show Sidebar" or "Hide Sidebar"):
  call `set_menus` again when the state changes.
- Undo names the action ("Undo Delete Task"): keep the name on the undo
  stack and rebuild the Edit menu when it changes.
