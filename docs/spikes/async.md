# Spike: async (work off the UI thread, results back on it)

Branch `spike-async`, 2026-11-03. The example is `examples/feed`; the runtime is
`crates/twinui/src/task.rs`.

## The problem, as verified

twinui had no async story. No example used an async runtime, an `async fn` or HTTP (the
production app port is local SQLite only), so none of this had been tried. An action runs on the UI thread, inside
`write()`, holding the screen's state mutex.

`examples/feed` loads a page that takes 6 s, in three ways: in the action (`Block`), on a
thread that calls `FeedModel::shared().update(…)` (`Thread`), and with `twinui::task`
(`Task`, `Twice`, `Stop`). `Race` has two threads each make 2,000 updates, so the screen
should end at 4,000. A clock ticks every second and a TextField takes typing, so a frozen UI
is easy to see. The host tests are in `examples/feed/tests/threads.rs` and `tests/task.rs`.
The Maestro flows used on the emulator are in `examples/feed/flows/`.

| # | Claim | Verdict | Evidence |
|---|---|---|---|
| 1 | A slow action freezes the UI | **True, and worse** | Emulator: `Block` gives `ANR in dev.twinui.feed … Input dispatching timed out … Waited 5000ms for MotionEvent` (logcat, API 36). Host: while an action runs, even a *read* of the screen waits for it (`a_slow_action_blocks_every_read_of_the_screen`). So running actions off the UI thread wouldn't help: a store that reads back would block on the lock instead. |
| 2 | update() from another thread is thread-safe | **False** | Its re-entry guard was `try_lock()`, and that can't tell "my own action holds the lock" from "another thread holds it". A thread's update() **panicked** whenever the UI thread was in any of the screen's actions, and two threads updating at once panicked too. Host: commit 1f3f498, tests `update_from_a_thread_panics_if_an_action_is_running` and `two_threads_updating_at_once_panic`. Emulator: `Race` ended at **2588**, not 4000: one updater thread panicked partway through (`before-race.png`). |
| 3 | iOS's store hops to the main actor | True (by reading) | `swift.rs`: `changed` runs at once on the main thread, and otherwise does `Task { @MainActor in … }`. The refresh re-reads current values on main, so the order of changes doesn't matter. Not compiled (no Mac). |
| 4 | Android's store doesn't hop | **True, and it loses updates** | `changed()` wrote `mutableStateOf` on the calling thread. Compose allows that: a write outside a snapshot goes to the global snapshot, and compose-ui's `GlobalSnapshotManager` schedules the apply on the main dispatcher. So it works, but only incidentally. The bug: the read-back (an FFI call) and the snapshot write aren't atomic, so two threads notifying at once can write in the opposite order to their reads. The screen then keeps a **stale value** until the next change. Host model of the store: stale in **8, 9 and 13 of 20** races over three runs; the same store refreshing on one thread was stale in 0 of 20 (`a_store_that_reads_back_off_main_can_keep_a_stale_value` and `…_on_main_never_does`). |
| 5 | update() inside the screen's own action panics | True (intended) | Still true, and still loud (`update_from_the_screens_own_action_panics`). |
| 6 | Capability callbacks can answer synchronously | True, in Rust | `twinui_photos::pick` with no platform installed, and `twinui_links::compose_text` with no numbers or no platform, call the closure **before returning**, which is inside the calling action. The Android adapters always `post`, so on a device the answer comes later. The `compose_text` doc comment says Android answers "before this returns"; that's out of date. No path in the production app port hits this today (its synchronous answers don't call update), but it's a trap. |

## What's prototyped

Commits on `spike-async`:

- `1f3f498`: `examples/feed`, and tests of the behaviour before any change (the evidence above).
- `4ca4e17`: the runtime and generator changes below.
- `e1801cb`: feed uses them; the thread tests now assert waiting instead of panics.
- `325f845`: panic containment, the Maestro flows, screenshots, this document.

### 1. update() waits across threads; it panics only on true re-entry

The guard is now a thread-local list of the models this thread is writing
(`twinui::__private::writing` / `is_writing`), pushed inside `write()` around the locked
section. update() panics only if *this thread* is inside the same model's write (the real
deadlock). From another thread it just takes the lock, waiting for an action that's running.
`TryLockError` is gone. This costs one thread-local push and pop per write.

### 2. Compose stores refresh on the main thread

```kotlin
override fun changed(names: List<String>) {
    if (TwinMain.isMain()) refresh(names) else TwinMain.post(pending, names, ::refresh)
}
```

On the main thread (an action, a setter from typing) the refresh still runs synchronously, so
a TextField keeps its IME composition (README, "How it works"). From any other thread the
names are added to a `pending` set, and one refresh is posted to the main Looper per burst.
`Race`'s 4,000 updates become a handful of refreshes. The refresh reads the values when it
runs, which is what fixes claim 4. On the emulator `Race` now ends at **4000**
(`after-race.png`). `pending` is declared before `model.observe(this)`, because a change can
arrive from another thread as soon as the store observes.

### 3. `twinui::task`

```rust
// In an action. Returns at once; the load runs off the UI thread.
fn load(&mut self) {
    self.page += 1;
    let page = self.page;
    self.items.load(blocking(move || fetch_page(page, slow())), |feed: &mut Feed| &mut feed.items);
}
```

- `spawn::<S, T>(future, apply: FnOnce(&mut S, T)) -> Task` runs the future on the executor.
  When it's done, `apply` runs on the **UI thread** as an update of `S`'s shared model
  (`screen!` now implements `twinui::task::Screen` for every screen). It runs through a queue
  that the runtime drains from a main-loop message: `TwinMain.wake()` posts `taskRunMain()` to
  the main Looper, and iOS's `TwinMainLoop` uses `DispatchQueue.main.async`.
- **Re-entrancy can't happen.** `apply` never runs inside an action and never before `spawn`
  returns, even for a future that's ready at once (`on_main` always queues). As a backstop,
  `task_run_main` asserts that no action is running on the thread.
- **Cancellation.** A `Task` is `#[must_use]` and cancels on drop: the future is dropped at its
  next `.await` and its result is never applied. `detach()` opts out. Cancellation is checked
  again inside the update, under the state's lock, so a cancel from an action that ran between
  the queueing and the apply still wins.
- **Stale responses** (request A, then B, and A arrives last) are fixed by keeping the Task in
  the state. Assigning a new one drops, and so cancels, the old one. Shown three ways: the
  `a_replaced_task_never_lands` unit test (detached, A's stale answer stays; replaced, B's
  does), the host test `the_newest_load_wins`, and on the emulator: `Twice` loads page 2
  (slow) then page 3 (fast, and refused). Page 2 never lands; the error shows over page 1
  (`after-task-refused.png`).
- `blocking(f)` runs blocking work (SQLite, a blocking HTTP client) on its own thread, as a
  future, so the pool's threads stay free.
- `on_main(f)` is the low-level version: run a closure on the UI thread soon, outside any
  action. Capability answers should come back this way (see the follow-ups).
- `settle()` is for tests: it waits for every task to finish and runs the UI queue on the
  calling thread.
- A panic in the work ends that task as if it were cancelled and is logged; the pool keeps
  running (`a_panic_in_the_work_ends_only_that_task`).

### 4. `Loadable<T>`: the loading/error/data convention

```rust
pub struct Loadable<T> { pub value: T, pub loading: bool, pub error: Option<String>, task: Task }
```

It's a struct, not an enum. The value stays while a reload runs and after a failure (pull to
refresh, offline), which is how phone apps behave. `load(work, field)` sets `loading`, replaces
any running load, and on completion sets the value, or sets the error and keeps the value.
`cancel()` stops the load and clears `loading`.

**The DSL change is about 30 lines in `check.rs`, with nothing in the emitters.** A field
typed `Loadable<X>` binds as its value, and its two flags read like a held record's fields:

```rust
if items.loading { Text("Loading…") }
Text(items.error)
for item in items { Text(item) }        // or List(items)
```

The checker maps `items` to the path `items.value`, `items.loading` to `items_loading`, and
`items.error` to `items_error`. Swift and Kotlin see three ordinary values. A wrong member is a
compile error ("a Loadable has `items.loading` and `items.error`; its value is `items`").
`tests/errors.rs` covers both cases.

### 5. Executor: two built-in threads by default, tokio as a feature

| Option | Size | Mobile fit | Cancellation | Verdict |
|---|---|---|---|---|
| **Built-in** (std only: 2 threads, `Wake`, `Condvar`) | **+64 KB** for the whole of feed's change (see the size table) | 2 parked threads, started on the first spawn; no reactor | drop the future (shared `Cancellable` wrapper) | **Default.** Enough for blocking I/O through `blocking()`, and for futures from callback-style platform APIs. |
| **tokio** (`rt-multi-thread`, `time`, `net`), feature `twinui/tokio` | **+203 KB** more (+85 KB gzipped) | 2 workers plus its blocking pool; good timers and I/O | same wrapper; tokio would also offer `abort` | **Opt in** when the HTTP client needs tokio's reactor (reqwest, hyper). Same API, and the same tests pass on it. |
| async-executor / smol | probably between the two (5–6 small crates) | fine | drop | Not prototyped. No reactor of its own that HTTP clients use, so it saves little over the built-in pool and still needs tokio for reqwest. |
| UniFFI async (`async fn` exported to Kotlin coroutines / Swift async) | none extra | the platform drives the future | the platform's cancellation | **Rejected for actions.** The action would hold `&mut self` across `.await`, holding the state lock or needing it split up. That moves the executor into generated Kotlin and Swift, and loses the "results land as an update on main" guarantee. Still useful later for *capabilities* (a `suspend fun` adapter). |

The HTTP client choice belongs to the networking spike, and that's what decides this. A
blocking client (ureq) inside `blocking()` needs no async runtime at all. reqwest means
turning on `twinui/tokio`.

## Numbers

Release `.so` sizes: arm64-v8a, workspace release profile (thin LTO, stripped), built with
`cargo ndk`.

| Library | Before (1f3f498) | After | Δ | Δ gzipped |
|---|---|---|---|---|
| `libfeed.so`, built-in executor | 705,864 | 769,920 | **+64,056** | +19,876 |
| `libfeed.so`, `twinui/tokio` | 705,864 | 972,856 | +266,992 | +104,813 |
| `libnotes.so` (doesn't use task) | 5,961,872 | 5,978,568 | **+16,696** | +5,514 |

The feed delta also covers the example's own new actions and `Loadable` getters. Notes shows
the fixed cost for an app that doesn't use task: the UniFFI exports and the per-screen
`Screen` impls. Against a production app's 2.79 MB library both are noise; tokio is about +7%.

Performance: one thread-local push and pop per write. A notification from off the main thread
costs one `Handler.post` per burst (coalesced). The built-in pool keeps two parked threads,
started on the first spawn.

Screenshots (emulator, API 36, x86_64, debug build): `docs/spikes/async/before-race.png`
(2588), `after-race.png` (4000), `after-task-typing.png` (the field took typing during the
load; the page landed), `after-task-refused.png` (Twice: page 2 cancelled, page 3's error
shown over page 1).

## Lifetime: what "leaving the screen" means

Screen models are process-wide singletons, so leaving a screen doesn't destroy anything. **Tasks
keep running when their screen leaves** (decision A2): in-flight work lands in the model, and
coming back shows the result, like a cache. That's the right default for loads. A screen that
wants its work stopped when it leaves cancels it in `on_exit`, which runs when the screen leaves
the top of the navigation stack (popped, or covered by another screen; C1's lifecycle hooks):

```rust
twinui::screen! {
    pub struct Search {
        query: String,
        results: Loadable<Vec<String>>,
    }

    impl Search {
        fn search(&mut self) {
            let query = self.query.clone();
            self.results.load(blocking(move || api::search(&query)), |s: &mut Search| &mut s.results);
        }

        /// Left (popped, or covered by another screen): stop what's in flight. Nothing it
        /// started lands; `results` keeps what it showed, with `loading` cleared.
        fn left(&mut self) {
            self.results.cancel();
        }
    }

    view(on_exit: left) { … }
}
```

Cancel on `on_stop` instead to also stop when the app goes to the background. Process death
loses in-flight work, which is fine for loads. Anything that must finish (uploads) is a job for a
platform background-work capability (WorkManager / BGTaskScheduler), not for `task`.

## Pushed events: a capability's callback on the UI thread

`twinui::task::on_main` is also how a capability pushes an event to the app (decision C5). The
first is `twinui_notifications::on_opened(|id| …)`, which replaces Notes polling `take_opened()`
in `on_resume`. That polling missed taps on iOS, where a banner tapped in the foreground changes
no scene phase.

- The adapter calls `notification_opened(id)` from whatever thread it's on. Android calls it
  from the activity's intent (`onCreate` for a cold start, `onNewIntent` with the app running);
  iOS from `userNotificationCenter(_:didReceive:)`. The handler runs on the UI thread through
  `on_main`, never inside an action, so it can `…Model::shared().update(…)`.
- Set it at startup, in twinui.toml's `start` function. On a cold start the tap arrives before any
  screen exists. A tap with no handler yet waits for one, under the same lock, so none is lost
  between the two.
- `take_opened()` is gone.
- On the emulator (`examples/notes/flows/reminder-foreground.yaml` and `reminder-killed.yaml`,
  Maestro, API 36):
  1. the reminder is posted;
  2. it is tapped from the shade with Notes in front, and the status line reads "Opened from the
     reminder";
  3. it is tapped after the process was killed (`killApp`: logcat shows process 7508 "kill
     background", then process 7598 started for the tap), and the new process shows the same
     line (`docs/spikes/async/notes-opened-after-kill.png`).
- Host tests: `taps_come_on_the_ui_thread_and_wait_for_a_handler` (twinui-notifications), and
  `a_tapped_reminder_is_pushed_to_the_screen` (Notes).
- The production app port never polled, so nothing changes there.

## Migration impact

- **notes, the production app port: no source changes.** Every existing `Model::shared().update(…)` call keeps
  working. The behaviour change is that a cross-thread update() now waits where it used to
  panic, which nothing relied on. The regenerated Kotlin store adds `TwinMain` and a posted
  refresh; the golden `NotesScreen.kt` was updated.
- The runtimes install the main loop at startup (`TwinRuntime.install`, `TwinPlatform.start`).
  Every app gets this automatically.
- `cargo test --workspace` passes; `twinui build android --app examples/feed --abis x86_64`
  compiles the generated Kotlin. **iOS was reviewed by reading only** (`TwinMainLoop` in
  `TwinPlatform.swift`, and the existing store relay); it hasn't been compiled.

## Cost to productionize (estimates)

| Item | Estimate |
|---|---|
| Route capability answers through `on_main` (photos, links, dialog, notifications permission) so none run inside an action; fix the `compose_text` doc | 0.5 day |
| One atomic read per refresh: a generated `snapshot(names)` that reads every changed value under one lock. Today a background update landing between two FFI reads can show a mixed state for one frame (on both platforms), fixed by the next refresh. | 1 day |
| Panics: show a panicked load as `Loadable.error` (today `loading` stays true) | 0.5 day |
| Test isolation: `settle()` drains one process-wide queue, so tests that use tasks must run one at a time (feed's do) | 0.5 day |
| Compile and run on iOS (`TwinMainLoop`, the store relay) | 0.5 day plus Mac time |
| Docs (README section, an example in notes) | 0.5 day |
| Optional: `async fn` action sugar in `screen!` (`async fn refresh(&self) -> Result<…>` into Loadable) | 1–2 days |
| **Total** | **about 4 days**, plus 1–2 for the sugar |

## Open questions for the owner

1. **Default executor:** the built-in pool (no dependencies), with tokio as an opt-in feature?
   Or tokio always, if the networking spike lands on reqwest?
2. **Should a Task be cancelled when its screen leaves?** I'd keep it running (results act as a
   cache) and let screens cancel in `on_leave`; the other choice is a `Loadable` flag.
   *Decided (A2): keep running; cancel in `on_exit` (see Lifetime above).*
3. **Loadable's error type:** a `String` today (the error's `Display`). Typed errors need the
   DSL to read them, e.g. `items.error.kind == "offline"`.
4. **Should `update()` from the screen's own action keep panicking, or queue itself through
   `on_main`?** Queueing would remove the last trap, but it hides a mistake that's usually a
   logic bug.
5. The device tooling (`device_open`) couldn't see emulator-5584, probably because 5582 and
   5584 both run the same Pixel 7 AVD, so the device runs used Maestro. Emulator 5582 shut
   down gracefully at about 02:29 during this session. Every command here was pinned to 5584
   (`-s` / `ANDROID_SERIAL` / `--device`); its owner may want to check what stopped it.
