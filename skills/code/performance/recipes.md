# Performance recipes

Each recipe names the symptom, the cause, and the fix.

## Contents

- Main thread
- Show first, work after
- Render
- Long lists and tables
- SQLite
- Images
- Background work
- Timers, polling, and energy
- Memory
- Measuring

## Main thread

**Symptom:** the whole app freezes, the pointer spins.
**Cause:** a call on the main thread that waits on something slow.

- A query, file read, or network call inside an action handler or
  `update`. Fix: `cx.background_spawn` the work, `await` it in `cx.spawn`,
  and apply the result with `this.update` (`rust-gpui` patterns).
- Accessibility calls (`AXUIElementCopyAttributeValue`) wait for the other
  app to answer. Fix: `AXUIElementSetMessagingTimeout(system_wide, 1.0)` once,
  and call AX in the background.
- `std::thread::sleep` or a blocking channel `recv()` on the main thread.
  Fix: `cx.background_executor().timer(duration).await`.

Find the frozen call:

```bash
sample <AppName> 5 -file /tmp/<AppName>-sample.txt
grep -A30 "Thread_.*main" /tmp/<AppName>-sample.txt | head -60
```

## Show first, work after

**Symptom:** a shortcut feels slow even when the work is fast.
**Cause:** the UI waits for the work before it appears.

Open the window or panel in the same action as the key press, with a
loading state. Start the work after, and fill it in when it lands.

```rust
fn show_picker(&mut self, cx: &mut Context<Self>) {
    self.picker = Some(Picker::loading());
    cx.notify();                                         // shows this frame
    let work = cx.background_spawn(load_choices());
    self.load = Some(cx.spawn(async move |this, cx| {
        let choices = work.await;
        this.update(cx, |this, cx| { this.picker = Some(Picker::ready(choices)); cx.notify(); }).ok();
    }));
}
```

Optimistic UI is the same rule for data: show the new row, save in the
background, roll back with a message if the save fails.

## Render

**Symptom:** typing or scrolling stutters; CPU is high while nothing moves.
**Cause:** render does work, or something calls `cx.notify()` every frame.

- Move sorting, filtering, formatting, and `format!` of many values out of
  render into the model's change methods. Render reads cached strings
  (`SharedString`, cheap to clone).
- `cx.notify()` inside render, or an observer that notifies the entity it
  observes, redraws forever. Search for `notify` in `render` and in
  observers.
- One model change notifies every view that observes the model. A view
  that shows one part (a status line) can subscribe to an event instead.
- A giant `div` tree with thousands of children costs layout every frame,
  visible or not. See "Long lists".

## Long lists and tables

**Symptom:** a page with many rows opens slowly and scrolls badly.
**Cause:** every row is built every frame.

- `uniform_list(id, count, cx.processor(|this, range, _, cx| rows_for(range)))`:
  builds only the rows in view. All rows must have the same height.
- `list(ListState)`: rows of different heights, measured lazily.
- GPUI Kit `DataTable`: columns, sorting, and `has_more` / `load_more`
  paging. Load 200 rows at a time from SQLite with `LIMIT ? OFFSET ?`.
- Show the count from `SELECT count(*)`, not from loaded rows.

## SQLite

**Symptom:** filtering or opening a table takes seconds.

- `EXPLAIN QUERY PLAN` the query. `SCAN` on a large table means a missing
  index for the `WHERE` or `ORDER BY`.
- Open with `PRAGMA journal_mode = WAL` and `PRAGMA synchronous = NORMAL`
  for an app's own store. Do not change pragmas on a file the user opened.
- Batch writes in one transaction. 1,000 inserts without one take seconds.
- `rusqlite` `prepare_cached` for statements run many times.
- Long queries run on a second connection in the background, with
  `conn.get_interrupt_handle()` so a new query cancels the old one.

## Images

**Symptom:** a grid of images stutters while scrolling; memory grows.

- Decode in the background at display size (twice the point size for
  Retina) with the `image` crate's `thumbnail`, or ImageIO
  (`CGImageSourceCreateThumbnailAtIndex`) through `objc2`.
- Cache the result as `Arc<RenderImage>` in an LRU map keyed by path and
  size, with a byte limit.
- `img(path)` decodes the full file. Fine for icons, slow for photos.

## Background work

- `cx.background_spawn` runs on GPUI's thread pool. CPU-heavy loops over
  many items can use `rayon` inside one background task.
- Never hold a `std::sync::Mutex` across an `.await`. Copy what you need,
  drop the lock, then await.
- Cancel stale work: store the `Task` and replace it; dropping it cancels.
  For blocking work that cannot be cancelled (a SQLite query), use an
  interrupt handle or a generation check.

## Timers, polling, and energy

**Symptom:** the fan spins or Energy Impact is high while the app idles.

- A `loop { timer(16ms).await; ... }` that runs forever. Stop it when its
  window closes or nothing needs it; poll at the slowest rate that works
  (0.5 s for the clipboard, 1 s for permissions).
- An animation that never ends (`with_animation` repeating) keeps frames
  coming at 120 Hz. Stop it when the state is done.
- `cx.thermal_state()` reports `Serious` or `Critical`: drop optional work.

## Memory

**Symptom:** memory grows with use.

- `footprint <App>` for the total; `leaks <App>` for leaked AppKit objects.
- An `Entity` kept in a closure that the entity itself stores forms a
  cycle. Capture a `WeakEntity` (`cx.weak_entity()`) instead.
- Subscriptions and tasks stored on a view end when the view drops. A
  `detach()`ed task that loops forever never ends: give it an exit.
- Caches have a size limit.

## Measuring

Read profiles as text, not only in a GUI:

```bash
# Time Profiler, then a text summary of the heaviest stacks
xcrun xctrace record --template 'Time Profiler' --attach <App> --time-limit 10s --output /tmp/<App>.trace
xcrun xctrace export --input /tmp/<App>.trace --xpath '/trace-toc/run/data/table[@schema="time-profile"]' > /tmp/<App>-profile.xml
rm -rf /tmp/<App>.trace
```

`samply record` opens the Firefox Profiler in a browser and also saves a
JSON profile you can read.

A trace stores the app's environment, and an app opened from an agent's
shell inherits that shell's tokens. Delete every trace after reading. Never
commit or share one.

Put the numbers in the commit message: "Table opens in 40 ms, was 900 ms".
