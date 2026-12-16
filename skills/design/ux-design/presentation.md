# Where a feature opens

Code for each row of the surface table in [SKILL.md](SKILL.md). It compiles
against `gpui-kit = "=1.0.0"` and the `new-gpui-app` template's
`AppModel`. Dialogs, alerts, popovers, and notifications need the window's
root to be GPUI Kit's `Root`, which `gpui_kit::open_window` adds.

```rust
use gpui_kit::*;
use gpui_kit::component::{
    ActiveTheme as _, Sizable as _, WindowExt as _, v_flex,
    button::{Button, ButtonVariant, ButtonVariants as _},
    dialog::{DialogAction, DialogClose, DialogFooter},
    input::{Input, InputState},
    notification::Notification,
    popover::Popover,
};
```

## Contents

- Inline
- Inspector
- Popover
- Panel
- Dialog (the Mac sheet)
- New window
- Sidebar page or detail
- Confirmation dialog
- Alert
- Status instead of an alert
- Unsaved changes

## Inline

Use for one value on something already on screen. No surface opens, so
nothing needs closing. Save on Return (`InputEvent::PressEnter`) or when
focus leaves the field (`InputEvent::Blur`). The template's detail pane
does this for the title.

## Inspector

Use for details of the selection while people keep working in the list.
It stays open across selections. It is a `resizable_panel()` at the
trailing edge with a toggle button and View > Show Inspector,
Control-Command-I (`mac-design` app-shell.md).

## Popover

Use for a few related choices tied to one control. It closes when people
click outside or pick an item, and it keeps their changes. Only an explicit
Cancel throws them away. It never warns, never holds a warning, and opens
one at a time.

```rust
fn sort_button() -> impl IntoElement {
    Popover::new("sort")
        .trigger(Button::new("sort-trigger").ghost().small().label("Sort"))
        .content(|_, _, cx| {
            v_flex()
                .gap_1()
                .text_color(cx.theme().foreground)
                .child("Newest First")
                .child("Oldest First")
                .child("Title")
        })
}
```

## Panel

Use when people give input again and again and watch the result (find and
replace, a color picker), or keep a tool open beside their work. A panel is
a second GPUI window with `kind: WindowKind::Floating`: it floats over the
app's windows, has no minimize button, and stays out of the Window menu's
list. Its title is a noun ("Inspector"), and its menu item says "Show
Inspector", never "panel". Opening it again brings the open one forward.

Prefer sliders, steppers, and selects over typed values in a panel.

A Spotlight-style panel, a corner card, a countdown, or a HUD is a
different kind: `WindowKind::PopUp`, no title bar, closes when it loses
focus. Recipe: mac-design patterns.md, "Quick-capture panel".

## Dialog (the Mac sheet)

Use for one short task that must finish or cancel before going on: a few
fields, one screen, no navigation inside. GPUI Kit's `Dialog` sits over the
window, dims it, binds Return to the confirm action and Escape to Cancel.

```rust
fn rename(item_id: i64, title: String, window: &mut Window, cx: &mut App) {
    let input = cx.new(|cx| InputState::new(window, cx).default_value(title));   // entities before opening
    input.update(cx, |input, cx| input.focus(window, cx));
    window.open_dialog(cx, move |dialog, _, _| {
        let input = input.clone();
        dialog
            .title("Rename Item")
            .w(px(360.))
            .child(Input::new(&input))
            .footer(
                DialogFooter::new()
                    .child(DialogClose::new().trigger(|button| button.label("Cancel")))
                    .child(DialogAction::new().child(Button::new("rename").primary().label("Rename"))),
            )
            .on_ok(move |_, _, cx| {                                         // Return and the Rename button
                let title = input.read(cx).value().to_string();
                let model = crate::app::model(cx);
                model.update(cx, |model, cx| model.rename(item_id, &title, cx));
                true                                                        // close
            })
    });
}
```

- Create entities (inputs) before `open_dialog`: the builder runs again
  whenever the dialog layer rebuilds.
- A Done button always comes with Cancel, or with Back in a multi-step
  dialog. Never show Cancel, Done, and Back together. The confirm button
  sits trailing and names the action ("Rename", not "OK").
- Width 360, 480, or 640. Its height fits the content.
- People repeat the input and watch results? Use a panel instead.

A dialog that grows a second screen, a sidebar, or a scroll of settings
wants to be a window.

## New window

Use for a long or self-contained task, or something people keep open next
to the main window: an editor, a large preview. Open it with
`gpui_kit::open_window` and a view for one item; keep a map of open
windows by item id, so "Open in New Window" twice brings the first one
forward (`window_handle.update(cx, |_, window, _| window.activate_window())`).
Each window remembers its frame.

## Sidebar page or detail

A place people come back to (Inbox, Today, a project) is a sidebar page.
One item of that list opens in the detail column or the inspector, not in
a dialog. Add the page to the `Page` enum so `--pages` and
`cargo xtask snap` visit it.

## Confirmation dialog

Use only for a rare action that destroys data and cannot be undone. For
undoable actions, act at once and offer Undo. The title asks the question,
the button repeats the verb, and Cancel sits beside it.

```rust
fn confirm_delete(item_id: i64, name: SharedString, window: &mut Window, cx: &mut App) {
    window.open_alert_dialog(cx, move |alert, _, _| {
        alert
            .title(format!("Delete “{name}”?"))
            .description("You can undo this with Edit > Undo.")
            .ok_text("Delete")
            .ok_variant(ButtonVariant::Danger)
            .cancel_text("Cancel")
            .show_cancel(true)
            .on_ok(move |_, _, cx| {
                let model = crate::app::model(cx);
                model.update(cx, |model, cx| model.delete(item_id, cx));
                true
            })
    });
}
```

When people chose the action on purpose (Empty Trash from a menu), the
confirm button is the normal primary, so Return confirms what they asked
for. Use `ButtonVariant::Danger` only for a destructive button people did
not ask for, such as "Don't Save" when closing an edited document. [HIG Buttons]

## Alert

Use for a problem people must act on now. The title says what happened.
The description, if any, says what to do. `window.open_alert_dialog`, as
above, with `show_cancel(false)` when there is only one way forward.

- Never at launch, never only to inform, and never for a common delete
  that Undo covers.
- The default button sits on the trailing side. Escape cancels. Avoid "OK"
  except for a purely informational alert.
- An alert that repeats for a task people do often gets a "Do not show
  again" checkbox in its content, saved in prefs.
- The warning icon (`.warning()`) only for a real risk of losing data,
  never for a routine overwrite.

## Status instead of an alert

Information that needs no action goes where it applies. Offline, show the
cached content and a quiet label, the way Mail does. A finished background
task gets a notification that hides itself, never the only place the
result shows:

```rust
fn saved(window: &mut Window, cx: &mut App) {
    window.push_notification(Notification::info("Exported 12 items to Downloads"), cx);
}
```

## Unsaved changes

Ask before closing only when people would lose what they typed. Offer to
keep it.

```rust
fn guard_close(window: &mut Window, cx: &mut App) {
    window.on_window_should_close(cx, |window, cx| {
        let dirty = crate::app::model(cx).read(cx).items().is_empty();   // stand-in for "has unsaved changes"
        if !dirty {
            return true;
        }
        window.open_alert_dialog(cx, |alert, _, _| {
            alert
                .title("Save changes before closing?")
                .description("Your changes will be lost if you don’t save them.")
                .ok_text("Save")
                .cancel_text("Don’t Save")
                .show_cancel(true)
        });
        false
    });
}
```

In a real app, the Save button's `on_ok` saves and then closes the window
(`window.remove_window()`), and "Don't Save" closes without saving.
