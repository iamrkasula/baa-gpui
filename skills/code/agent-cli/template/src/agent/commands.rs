//! The command table. Every command calls the same model code as the window's
//! buttons, so checks, saving, and redrawing happen once, in one place.
//! Replace the examples with the app's own (agent-cli skill, step 3).
use super::{AgentError, Args, Kind, Outcome, Param, Spec, flag, integer, text};
use crate::app::model;
use crate::core::{Item, Page};
use gpui_kit::*;
use serde_json::{Value, json};

pub const SPECS: &[Spec] = &[
    Spec {
        name: "status",
        summary: "Show whether the app is running, the open page, the selected item, and counts.",
        example: "__CLI_NAME__ status --json",
        params: &[],
        read_only: true,
        destructive: false,
    },
    Spec {
        name: "items list",
        summary: "List items, newest first, 50 at a time.",
        example: "__CLI_NAME__ items list --starred --limit 20 --json",
        params: &[
            Param { name: "starred", kind: Kind::Flag, required: false, help: "Only starred items." },
            Param { name: "search", kind: Kind::Text, required: false, help: "Only items whose title or notes contain this text." },
            Param { name: "limit", kind: Kind::Integer, required: false, help: "At most this many items. Default 50." },
            Param { name: "offset", kind: Kind::Integer, required: false, help: "Skip this many items: pass nextOffset from the last page." },
        ],
        read_only: true,
        destructive: false,
    },
    Spec {
        name: "items show",
        summary: "Show one item with its notes.",
        example: "__CLI_NAME__ items show --id 12",
        params: &[Param { name: "id", kind: Kind::Integer, required: true, help: "The item's id from items list." }],
        read_only: true,
        destructive: false,
    },
    Spec {
        name: "items add",
        summary: "Add an item and select it in the window.",
        example: "__CLI_NAME__ items add --title \"Call the dentist\" --starred",
        params: &[
            Param { name: "title", kind: Kind::Text, required: true, help: "The title." },
            Param { name: "notes", kind: Kind::Text, required: false, help: "Notes." },
            Param { name: "starred", kind: Kind::Flag, required: false, help: "Star it." },
        ],
        read_only: false,
        destructive: false,
    },
    Spec {
        name: "items update",
        summary: "Change an item's title, notes, or star. Options left out stay the same.",
        example: "__CLI_NAME__ items update --id 12 --title \"Call the dentist at 9\"",
        params: &[
            Param { name: "id", kind: Kind::Integer, required: true, help: "The item's id from items list." },
            Param { name: "title", kind: Kind::Text, required: false, help: "New title." },
            Param { name: "notes", kind: Kind::Text, required: false, help: "New notes." },
            Param { name: "starred", kind: Kind::Text, required: false, help: "yes or no." },
        ],
        read_only: false,
        destructive: false,
    },
    Spec {
        name: "items delete",
        summary: "Delete an item. Without --yes, only shows what would be deleted.",
        example: "__CLI_NAME__ items delete --id 12 --yes",
        params: &[Param { name: "id", kind: Kind::Integer, required: true, help: "The item's id from items list." }],
        read_only: false,
        destructive: true,
    },
    Spec {
        name: "open",
        summary: "Show a page in the window and bring it forward.",
        example: "__CLI_NAME__ open --page starred",
        params: &[Param { name: "page", kind: Kind::Text, required: true, help: "all or starred." }],
        read_only: false,
        destructive: false,
    },
];

/// Runs one command on the main thread.
pub fn run(command: &str, args: &Args, cx: &mut App) -> Outcome {
    let model = model(cx);
    match command {
        "status" => {
            let model = model.read(cx);
            Ok(json!({
                "running": true,
                "page": model.page.id(),
                "selected": model.selected().map(summary),
                "items": model.items().len(),
                "starred": model.items().iter().filter(|item| item.starred).count(),
            }))
        }
        "items list" => {
            let limit = integer(args, "limit").unwrap_or(50).clamp(1, 500) as usize;
            let offset = integer(args, "offset").unwrap_or(0).max(0) as usize;
            let search = text(args, "search").map(str::to_lowercase);
            let model = model.read(cx);
            let matches: Vec<&Item> = model
                .items()
                .iter()
                .filter(|item| !flag(args, "starred") || item.starred)
                .filter(|item| {
                    search.as_ref().is_none_or(|search| {
                        item.title.to_lowercase().contains(search) || item.notes.to_lowercase().contains(search)
                    })
                })
                .collect();
            let page: Vec<Value> = matches.iter().skip(offset).take(limit).map(|item| summary(item)).collect();
            let next = offset + page.len();
            Ok(json!({
                "items": page,
                "total": matches.len(),
                "nextOffset": if next < matches.len() { Some(next) } else { None },
            }))
        }
        "items show" => {
            let item = find(model.read(cx).items(), args)?;
            Ok(json!({ "item": detail(item) }))
        }
        "items add" => {
            let title = text(args, "title").unwrap_or_default().to_string();
            let notes = text(args, "notes").map(str::to_string);
            let starred = flag(args, "starred");
            model.update(cx, |model, cx| {
                model.add_item(&title, cx);
                if let Some(id) = model.selection {
                    model.edit(id, |item| {
                        item.starred = starred;
                        if let Some(notes) = notes {
                            item.notes = notes;
                        }
                    }, cx);
                }
            });
            let model = model.read(cx);
            let item = model.selected().ok_or_else(|| AgentError::invalid("the item could not be saved"))?;
            Ok(json!({ "item": detail(item), "changed": true }))
        }
        "items update" => {
            let id = find(model.read(cx).items(), args)?.id;
            let starred = match text(args, "starred") {
                None => None,
                Some("yes" | "true") => Some(true),
                Some("no" | "false") => Some(false),
                Some(other) => return Err(AgentError::usage(format!("--starred takes yes or no, not {other}"))),
            };
            let before = model.read(cx).items().iter().find(|item| item.id == id).cloned();
            model.update(cx, |model, cx| {
                if let Some(title) = text(args, "title") {
                    model.rename(id, title, cx);
                }
                if let Some(notes) = text(args, "notes") {
                    let notes = notes.to_string();
                    model.edit(id, |item| item.notes = notes, cx);
                }
                if let Some(starred) = starred {
                    model.edit(id, |item| item.starred = starred, cx);
                }
            });
            let model = model.read(cx);
            let item = model.items().iter().find(|item| item.id == id).ok_or_else(|| missing(id))?;
            Ok(json!({ "item": detail(item), "changed": before.as_ref() != Some(item) }))
        }
        "items delete" => {
            let item = find(model.read(cx).items(), args)?.clone();
            if !flag(args, "yes") {
                return Ok(json!({ "wouldDelete": summary(&item), "changed": false, "hint": "add --yes to delete it" }));
            }
            model.update(cx, |model, cx| model.delete(item.id, cx));
            Ok(json!({ "deleted": summary(&item), "changed": true }))
        }
        "open" => {
            let wanted = text(args, "page").unwrap_or_default();
            let page = Page::ALL
                .into_iter()
                .find(|page| page.id() == wanted)
                .ok_or_else(|| AgentError::not_found(format!("no page {wanted}. Pages: all, starred")))?;
            model.update(cx, |model, cx| model.show(page, cx));
            cx.activate(true);
            Ok(json!({ "page": page.id(), "changed": true }))
        }
        _ => Err(AgentError::usage(format!("unknown command {command}. Run `__CLI_NAME__ help`"))),
    }
}

fn find<'a>(items: &'a [Item], args: &Args) -> Result<&'a Item, AgentError> {
    let id = integer(args, "id").ok_or_else(|| AgentError::usage("missing --id. Run `__CLI_NAME__ items list` for ids"))?;
    items.iter().find(|item| item.id == id).ok_or_else(|| missing(id))
}

fn missing(id: i64) -> AgentError {
    AgentError::not_found(format!("no item with id {id}. Run `__CLI_NAME__ items list`"))
}

/// What a list shows: what an agent needs to pick an item, nothing more.
fn summary(item: &Item) -> Value {
    json!({ "id": item.id, "title": item.title, "starred": item.starred })
}

fn detail(item: &Item) -> Value {
    json!({
        "id": item.id,
        "title": item.title,
        "notes": item.notes,
        "starred": item.starred,
        "created": iso8601(item.created_at),
    })
}

/// Seconds since 1970 as UTC ISO 8601, without a date crate.
fn iso8601(seconds: i64) -> String {
    let days = seconds.div_euclid(86_400);
    let rest = seconds.rem_euclid(86_400);
    // Civil date from days since 1970 (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z", rest / 3600, rest % 3600 / 60, rest % 60)
}

#[cfg(test)]
mod tests {
    #[test]
    fn iso8601_dates() {
        assert_eq!(super::iso8601(0), "1970-01-01T00:00:00Z");
        assert_eq!(super::iso8601(1_765_000_000), "2025-12-06T05:46:40Z");
    }
}
