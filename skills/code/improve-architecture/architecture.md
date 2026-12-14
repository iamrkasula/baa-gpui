# Architecture for apps that grow

The template starts with one crate. Move to this shape when the app gets a
CLI, an engine (media, sync, parsing), or a second contributor.

## Contents

- Crates and dependency direction
- Edits as pure operations
- Split state by update rate
- Seams with two adapters
- Engines report counters, not errors
- Safe saves
- Errors
- File size norms
- Gotchas

## Crates and dependency direction

```text
app (GPUI, menus, windows) -> feature and engine crates -> core
```

Never the reverse. `core` knows nothing about GPUI, AppKit, or Metal.

```toml
# Cargo.toml at the root
[workspace]
members = ["crates/core", "crates/store", "crates/engine", "crates/app", "crates/cli"]
resolver = "3"

[workspace.dependencies]
core = { path = "crates/core" }
gpui-kit = "=1.0.0"
```

```text
crates/core     values, documents, rules, math       no GPUI
crates/store    persistence, sync                    core, rusqlite
crates/engine   media, rendering, heavy work         core
crates/app      views, AppModel, menus, run()        core, store, engine, gpui-kit
crates/cli      the agent CLI                        core, store
```

A CLI on the same core keeps the core free of UI by force. `cargo test -p
core` runs in a second, with no GPUI to compile. The app crate stays thin:
views and the entities they observe.

## Edits as pure operations

Every change to the user's document is an operation applied to a value.
One entry point serves the UI, Undo, the CLI, and tests.

```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum EditOp { Rename { id: Id, to: String }, Move { id: Id, to: usize } }

impl Document {
    /// All or nothing: returns a new document or an error, never half an edit.
    pub fn apply(&self, ops: &[EditOp]) -> Result<Document, EditError> { ... }
}

impl AppModel {
    pub fn perform(&mut self, ops: &[EditOp], name: &str, cx: &mut Context<Self>) -> bool {
        match self.doc.apply(ops) {
            Ok(next) if next != self.doc => {
                self.undo.push(name, std::mem::replace(&mut self.doc, next));
                self.schedule_save(cx);
                cx.notify();
                true
            }
            Ok(_) => false,
            Err(error) => { self.error = Some(error.to_string()); cx.notify(); false }
        }
    }
}
```

## Split state by update rate

A value that changes many times a second (a playhead, a meter, a timer)
lives in its own small entity. Only the views that show it observe it.
Putting it on the app model redraws every view that observes the model.

```rust
pub struct Playhead { pub frame: u64 }

// The ruler observes the playhead; the rest of the window observes AppModel.
let playhead = cx.new(|_| Playhead { frame: 0 });
cx.observe(&playhead, |_, _, cx| cx.notify()).detach();
```

Engines own their real-time state on their own threads. The UI reads
snapshots at the rate a person can see: 15 Hz for meters, 1 Hz for device
lists.

## Seams with two adapters

Add a trait only where you swap behavior: network, clock, file system, an
external service. Give it a production adapter and a test adapter on day one.

```rust
pub trait Clock: Send + Sync { fn now(&self) -> OffsetDateTime; }
pub struct SystemClock;
pub struct FixedClock(pub OffsetDateTime);   // tests
```

## Engines report counters, not errors

Real-time paths never return errors to the UI per frame. They count what
went wrong and expose a snapshot.

```rust
#[derive(Clone, Copy, Default, Debug)]
pub struct WriterStats { pub appended: u64, pub stalls: u64, pub dropped: u64, pub fallbacks: u64 }
pub fn snapshot(&self) -> WriterStats { *self.stats.lock() }
```

The self-test prints the counters. A non-zero `dropped` fails it.

## Safe saves

Write to a temp file in the same folder, then rename (atomic). SQLite does
this for you inside a transaction. Keep a revision number; when the file
changed under you, reload and replay unsaved operations.

## Errors

`thiserror` enums per library crate, `anyhow` at the app edge. The UI
shows one sentence from the error: what failed and what to do. Media and
real-time paths degrade (drop a preview frame, fall back to the CPU) and
count it. `unwrap()` only where a failure is a bug, with `expect("why")`.

## File size norms

Library files mostly 100 to 450 lines. A file over 600 lines is a check-in
signal. A `render` over 150 lines splits into `render_*` helpers or child
views. Test hooks live in `tests/`, `#[cfg(test)]`, or behind a launch flag.

## Gotchas

- `serde` with a new field breaks old files unless the field has
  `#[serde(default)]`. Keep a test that loads a file from the last release.
- `entity.update` inside another `update` of the same entity panics
  (`already borrowed`). Pass the `cx` you have, or `cx.defer`.
- A `detach()`ed task holding a strong `Entity` keeps it alive forever. Hold
  a `WeakEntity`.
- Two agents building one workspace at once fight over `target/`. Give each
  worktree its own `CARGO_TARGET_DIR`.
- Async job queues: give each job a generation number and claim it before
  starting, so a retry never runs a paid job twice.
