# Spike: big lists

What a `Vec` the view lists (`List(rows) |row| { … }`, `for row in rows`) costs when it has
1,000 or 10,000 rows and changes often, where the time goes, and what to do about it. The
benchmark is `examples/biglist`; the mitigation is prototyped on the `spike-lists` branch.

## TL;DR

- **Today, on a screen showing a 10,000-row list, every change costs ~15–30 ms of Rust on the UI
  thread** (the whole list cloned twice and compared), even a change that doesn't touch the list
  (a keystroke in a TextField, a label a timer updates). A change *to* the list costs another
  ~27 ms in the native store, which re-reads all of it over UniFFI. On the emulator that's 2–5
  dropped frames per tap and per second of a ticking row. At 1,000 rows it's ~1.5 + 5 ms; at 100
  it doesn't matter.
- Compose isn't the problem: `LazyColumn` composes only what's on screen. The time is the
  snapshot (Rust) and the full re-read (1.55 MB serialized in Rust, 10,000 objects and 50,000
  strings made on the JVM).
- **Recommendation, prototyped: lists cross as splices.** The model keeps a shadow of each list
  as the stores last saw it, compares rows with `==` (no clone) after a change, and the stores
  ask for the splices since their version and apply them. At 10,000 rows a toggle, an append or
  a ticking row now costs ~2 ms (Rust, cold-cache compare pass) + ~0.7 ms (store) on the UI
  thread instead of ~15–30 + ~27 ms, and no frames over 34 ms. 184 bytes cross FFI instead of
  1.55 MB. **App code doesn't change**; `List(rows, key: id)` is a new, optional argument.
- Not solved: replacing the whole list (a fresh API response) still copies it all once (~23 ms
  in the store at 10,000 rows, ~27 ms with the prototype). Paging (lazy rows pulled by index)
  would fix that; it's a much bigger change and only worth it for lists an app can't hold.

## How a list change travels today

```
tap ── model.toggle(i) ─┬─ lock; before = Snapshot::take(state)   clone every shown field and getter
                        ├─ the action
                        ├─ after = Snapshot::take(state); after != before, field by field
                        └─ unlock; observer.changed(["rows", …])
                               └─ Kotlin store: this.rows = model.rows()     the whole Vec again:
                                  Rust clone + UniFFI serialize, JNA, Kotlin parse into new objects
                                  └─ next frame: LazyColumn recomposes the visible rows
```

- The snapshot clones **every** field the view shows, lists included, **twice per change** —
  also for changes that don't touch the list (typing in a TextField on the same screen, a timer
  updating a label). Comparison is `PartialEq` of the whole `Vec`.
- Getters (`fn summary(&self)`) are evaluated twice per change too; a getter that walks the list
  is O(N) per change. (Not addressed here; see open questions.)
- The store re-reads the whole list: Rust clones it again and lowers it into a RustBuffer
  (1.55 MB for 10,000 rows of five ~30-character strings), Kotlin lifts it into 10,000 new
  `Row` data classes with 50,000 new Strings. Swift does the same, then compares old and new
  arrays (`if rows != self.rows`) before assigning.
- Compose: `LazyColumn` + `itemsIndexed(store.rows)` with **no keys**. Lazy, so only on-screen
  rows compose. UniFFI's records have `var` fields, so Compose sees them as unstable; with strong
  skipping (Kotlin 2.4) unstable parameters compare by identity, and every row is a new object
  after a re-read, so every visible row recomposes on any list change.
- SwiftUI: `List { ForEach(Array(store.rows.enumerated()), id: \.offset) }`. `List` is lazy
  (UICollectionView), but `ForEach` identifies every element on each body evaluation: an array
  of N tuples and N ids per evaluation, and ids by position, so an insert at the top looks like
  every row changed.

## Measuring

`examples/biglist`: a `List` of `Row { id, title, subtitle, author, stamp: String, done: bool }`
(rows like an API feed's), buttons to load 100 / 1,000 / 10,000 rows (replace all), toggle row 2,
append a row, change a field that isn't the list ("other"), and a Toggle that updates row 0's
stamp every second (`every_second: tick`).

- **Rust alone** (`bench::suite`, a model nobody observes): each change's full `update()` (both
  snapshots, the action, the diff), and the pieces: cloning, comparing and UniFFI-lowering the
  whole list. On the host (`cargo run --release -p biglist --example host`) and on the device
  (the Bench button runs it on a background thread).
- **On the device, on the UI thread, per tap**: two observers around the native store. Probe A
  is registered at launch (`start = "start"`), before the store; probe B at the first change,
  after it; observers run in order, synchronously. `diff_us` = action end → probe A (the after
  snapshot and the comparison: about half the Rust cost, the before snapshot isn't in it);
  `native_us` = probe A → probe B (the Kotlin store's `changed()`: every FFI re-read and the
  snapshot-state writes).
- **Frames**: `dumpsys gfxinfo framestats` per phase (3 replaces, 10 taps a second apart, 10 s of
  ticking): median, p90 and max frame time, and frames over 34 ms (two vsyncs missed).
- `examples/biglist/bench-android` does the taps and prints it all.

Setup: Android 16 (API 36) x86_64 emulator, **software-rendered** (lavapipe), 60 Hz, on a
128-core host shared with other agents; the **release** build (R8, Rust `--release`). Treat the
emulator's frame times as relative: most frames take a vsync or two whatever the app does. The
probes (CPU time on the UI thread) are more trustworthy; a mid-range phone is likely 1.5–3×
slower than this host for the Rust and JVM work. iOS: generated and read, not run (no Mac).

## The current costs

Medians. "Before" is commit `ee8fe1d`, "after" is `8913ee0`; both release builds, same
emulator, same script. The raw output is in `docs/spikes/lists-runs/` (before.txt, after.txt:
the final run; after-snapshotstatelist.txt: the first prototype, below); rerun with
`SERIAL=… examples/biglist/bench-android`.

### Rust alone, per change (µs): the whole `update()` on a model nobody observes

| N | action | host before | host after | device before | device after |
|---:|---|---:|---:|---:|---:|
| 100 | replace | 243 | 162 | 370 | 230 |
| 100 | toggle / append / tick | 69–85 | 5–7 | 199–222 | 6–9 |
| 100 | other (not the list) | 89 | 6 | 162 | 7 |
| 1,000 | replace | 1,627 | 1,613 | 2,086 | 2,284 |
| 1,000 | toggle / append / tick | 412–448 | 49–52 | 586–594 | 51–54 |
| 1,000 | other | 449 | 51 | 618 | 52 |
| 10,000 | replace | 10,958 | 7,857 | 21,428 | 13,136 |
| 10,000 | toggle / append / tick | 4,786–5,279 | 222–227 | 7,153–7,655 | 244–279 |
| 10,000 | other | 5,023 | 227 | 7,629 | 252 |

The pieces at 10,000 rows (device): cloning the list 2.9 ms, comparing two equal copies 0.22 ms,
SipHash of every row 0.96–1.1 ms, clone + UniFFI-lower (what `model.rows()` does in Rust)
4.7–5.7 ms for a 1.55 MB buffer. A toggle's patch: 184 bytes, ~1 µs to lower.

### On the device, on the UI thread, per tap (µs)

`diff`: action end → the store told (before: the after-snapshot and the compare; the
before-snapshot, about as much again, isn't in it. After: the list compare). `store`: the
Kotlin store's `changed()` (every re-read over FFI). 10 taps each (3 replaces, 11–12 ticks).

| N | action | diff before | diff after | store before | store after |
|---:|---|---:|---:|---:|---:|
| 100 | replace | 96 | 84 | 1,413 | 2,002 |
| 100 | toggle | 141 | 42 | 1,333 | 932 |
| 100 | append | 134 | 34 | 1,578 | 1,094 |
| 100 | tick | 136 | 43 | 1,151 | 764 |
| 100 | other | 144 | 59 | 708 | 726 |
| 1,000 | replace | 1,014 | 931 | 5,038 | 5,530 |
| 1,000 | toggle | 1,363 | 290 | 4,833 | 707 |
| 1,000 | append | 1,280 | 349 | 4,916 | 963 |
| 1,000 | tick | 1,363 | 225 | 4,593 | 615 |
| 1,000 | other | 1,079 | 260 | 607 | 577 |
| 10,000 | replace | 11,764 | 10,930 | 22,339 | 29,865 |
| 10,000 | toggle | 15,409 | 2,039 | 26,939 | 718 |
| 10,000 | append | 14,563 | 2,049 | 26,906 | 917 |
| 10,000 | tick | 15,900 | 1,949 | 29,370 | 644 |
| 10,000 | other | 14,621 | 1,947 | 764 | 512 |

~0.5–0.7 ms of every "store" figure is fixed: the JNA callback into Kotlin and reading the
changed scalar (`other` changes one String). The 10,000-row replace, rerun with 12 taps each:
store median 23.0 ms before, 27.0 ms after (+17%, see open questions).

On the UI thread the list compare costs ~2 ms at 10,000 rows where the background-thread suite
measures 0.25 ms: the UI thread comes to it with cold caches (3 MB of strings to walk) on a busy
emulator. A phone will differ; it's the cost the dirty-flag option below would remove.

### Frames (ms, software-rendered emulator, 60 Hz)

Frames drawn during each phase: p90 / max / frames over 34 ms (two vsyncs). Idle frames are
~17 ms here whatever the app does.

| N | action | before | after |
|---:|---|---|---|
| 1,000 | toggle / append / other / tick | ≤ 33.6 / ≤ 33.7 / 0 | ≤ 33.5 / ≤ 33.5 / 0 |
| 1,000 | replace (3) | 33.6 / 33.6 / 0 | 50.2 / 50.2 / 6 |
| 10,000 | toggle (10) | 61.4 / 95.9 / 10 | 17.2 / 33.5 / 0 |
| 10,000 | append (10) | 64.8 / 79.6 / 10 | 18.5 / 33.6 / 0 |
| 10,000 | other (10) | 41.8 / 50.2 / 5 | 16.9 / 17.0 / 0 |
| 10,000 | tick (10 s) | 67.0 / 83.6 / 11 of 13 | 17.1 / 17.2 / 0 |
| 10,000 | replace (3) | 83.6 / 83.6 / 3 | 83.6 / 93.2 / 5 |

A replace draws worse with keys: every row's key is new, so `LazyColumn` builds new item
compositions instead of recomposing the old ones in place (before: no keys, positions as keys).

### Memory (10,010 rows shown, `dumpsys meminfo`, one sample)

| | before | after |
|---|---:|---:|
| Native heap (Rust) | 21.9 MB | 23.8 MB |
| Java heap | 9.3 MB | 17.0 MB |
| Total PSS | 42.5 MB | 52.4 MB |

The +1.9 MB native is the shadow (the rows' strings again). The Java heap difference is one
sample after different allocation histories (the prototype makes a reference copy per patch);
it needs a forced GC and several samples before it means anything.

## Where the time goes

At 10,000 rows, before: a toggle is ~15 ms for the after-snapshot and compare, plus the
before-snapshot (not timed on the UI thread; the same clone again), all of it mostly allocating
and freeing 60,000 strings, then ~27 ms in the store, of which
~5 ms is the Rust clone + lower and the rest is JNA and the Kotlin side building 10,000 `Row`s
and 50,000 Strings from UTF-8. Recomposition is only the dozen visible rows. The same holds at
1,000 rows, ten times smaller (~1.5 ms + ~5 ms): under a frame, but a frame budget's worth on a
120 Hz phone.

"Other" shows the worst property of the current design: a change that doesn't touch the list
still pays the double clone (15–30 ms at 10,000 rows), so typing on a screen with a big list
lags.

## Options

**1. A cheaper Rust diff, alone.** Stop cloning lists into the snapshot:
- *Keep the last copy* (a shadow) and compare the list with it, `==` row by row; clone only the
  rows that differ. Exact. One extra copy of each list in Rust (the snapshot already made two
  transient ones). `==` of equal strings is a memcmp: 0.18 ms for 10,000 rows on the host.
- *Hash each row* and keep the hashes (80 KB for 10,000 rows): no copy, but hashing is slower
  than comparing (SipHash 0.85 ms vs `==` 0.18 ms at 10,000 rows on the host) and a collision
  would drop an update.
- *A dirty flag*: a `Rows<T>` wrapper whose `DerefMut` bumps a version; untouched lists cost
  nothing at all. Changes the field's type (`*self.rows = new`, `.into()`), so every app's code,
  and it says *that* the list changed, not *which rows*.

  Alone, any of these fixes "changing something else costs a list copy", but a toggle still
  re-reads the whole list over FFI (the bigger half on the device).

**2. Splices: send only the rows that changed** (prototyped). The shadow from 1 also says which
rows changed: the same length gives runs of changed rows (a toggle, a tick: one row); a different
length gives one splice between the common start and end (an append, an insert, a removal).
The model exports `rows_patch(have: u64)`, the splices that take a store from its version to the
current one with the rows they insert; the store keeps the list and applies them in place.
- Exact, no app changes, and every action that changes few rows costs O(changed rows) over FFI.
- Still O(N) `==` per change in Rust (the compare pass; ~0.2 ms host at 10,000), O(N) when the
  whole list is replaced, and memory for the shadow.
- Versioned: a store that missed a change (another thread changed the list twice before it read)
  gets the whole list (`reset`); it can never apply a splice to the wrong list.
- Compose: unchanged rows keep their objects, so strong skipping skips them; only the changed
  row recomposes. With `key:`, rows keep their identity (and scroll position and item state)
  across inserts above them.

**3. Lazy rows / paging.** The store holds only a count and a version; `LazyColumn(count)` and
SwiftUI pull `model.row(i)` for the rows on screen, cached by index and version. Nothing is
O(N), even a full replace. But: one FFI call per row as it scrolls in (JNA calls are tens of µs
on a device), the store no longer mirrors the state (every row read races later writes, so rows
need versions too), `for` loops and `TwinReorderable` want the whole list, SwiftUI's `ForEach`
still wants every id up front (a `0..<count` range keeps that cheap, at the cost of identity
by position), and searching/filtering moves into Rust. It's the right tool for a list too big to
hold (an endless feed, a database table), which is a data-source feature (`List(source:)` with
pages from Rust), not a fix for the mirror.

**4. Keys.** `items(key =)` and `ForEach(id:)` from a field of the row. Cheap, worth having on
its own: positions as ids recompose or animate the wrong rows on inserts, and Compose keeps
scroll position by key. Doesn't change the data-path costs. Compose crashes on duplicate keys, so
it's opt-in: the app vouches the field is unique.

**5. Move the work off the UI thread.** Diff and re-read on a background thread, apply on the
main one. Hides a full replace's 25 ms, but adds a frame of latency to every input (and a
TextField must stay synchronous for IME), and it's async plumbing the async spike owns. Better
to make the common case cheap (2) and keep only replace-all heavy.

## Recommendation

Adopt **2 + 4**: splices for every listed `Vec` field (generated, no app changes) and an optional
`List(rows, key: id)`. It removes the two O(N) costs that hit every change (the double clone
and the full re-read), keeps the native store a full mirror (so `for`, reorder, filters and the
Swift/Kotlin code around it work as today), and is small. Leave 3 (paging) until an app has a
list it can't hold; leave the dirty-flag wrapper as a later opt-in if the O(N) compare ever
shows up (it's ~0.2–0.5 ms at 10,000 rows).

## What's prototyped

Commits on `spike-lists`:

- `ee8fe1d` **examples/biglist**: the benchmark (screen, `bench::suite`, the probes,
  `bench-android`, `examples/host.rs`).
- `edb04ac` **`twinui::list`**: `Shadow<T>` (the copy, `sync` after a change, `patch(have)`),
  `Splice`, `Patch`; unit tests.
- `1725111` **codegen**: a listed `Vec` field leaves the snapshot for a shadow in a
  `<Screen>Lists` struct the model locks after the state; the model exports
  `<field>_patch(have: u64) -> <Screen><Field>Patch { version, reset, splices, items }` and a
  `<Screen>Splice` record; the Kotlin and Swift stores apply patches (`apply<Field>()`), Swift
  in place with `replaceSubrange`. `List(rows, key: id)`: Compose `itemsIndexed(…, key =)`,
  SwiftUI `ForEach(…, id: \.element.id)`, checked (a String or i32 field of the record).
  `<field>_patch` joins the exported-name collision check. Goldens reblessed; biglist model
  tests.
- `8913ee0` **fixes from the device run**: the first Kotlin store used a `SnapshotStateList`
  and set changed rows one by one, which made a 10,000-row replace take **1 s** (one snapshot
  write per row, ~100 µs each); now it copies the list's references, splices the copy and
  assigns it once (still one state write, unchanged rows keep their objects). A change that
  replaced every row is sent as a reset.

Verified: `cargo test --workspace`; `twinui build android --abis x86_64` for biglist (debug and
release), notes and a production app port (6 of its screens now patch their lists); biglist measured on the
emulator. **Swift was generated and read, not compiled** (no Mac): the store's
`private(set) var rows: [Row] = []` and `rowsVersion`, `applyRows()` called in `init` once every
stored property is set, `self.rows.replaceSubrange(at..<at + remove, with: patch.items[…])`
(an in-place `_modify` through `@Observable`), `\.element.id` on the enumerated tuple. The app's
Maestro flows weren't rerun.

### What app authors see

Nothing, unless they want keys:

```rust
List(rows, key: id) |row, index| { … }      // new, optional: a String or i32 field of the record
```

- The model gains `rows_patch(have)` beside `rows()` (tests can keep using `rows()`), and two
  records per screen with lists (`<Screen>Splice`, `<Screen><Field>Patch`): names that could
  collide with an app's own types (the collision check covers methods, not records).
- In Kotlin, `store.rows` is still a `List<Row>` snapshot state; in Swift still `[Row]`.

### Migration

- **A production app port**: none. Its lists (contacts, places, categories, steps, info rows) are a handful of
  rows, so it gains nothing measurable, and nothing it does depends on the list being re-read
  whole. Its reorderable lists still get a new `List` per change (TwinReorderable resets its
  order on a new list). Flows should be rerun before merging.
- **notes**: none (`List(notes)`); it could take `key:` if notes had ids.

## Cost to productionize

About 2–3 days:

- Getters that return a `Vec` (computed lists, a filter) still go through the snapshot (two
  evaluations and a compare per change). Give them a shadow too (evaluate once per change,
  `sync`), or tell authors to keep filtered lists as fields. ½ day.
- Swift: compile and run on iOS; consider keeping the store's array in a separate `@Observable`
  (or the `ForEach` in its own view) so a change to another field doesn't rebuild the
  N-element `Array(enumerated())` and N ids in the List's body. ½–1 day with a Mac.
- Kotlin: `LazyColumn` `contentType`, and `key:` for `for` loops (`key(id) { … }`). ½ day.
- Patch history deeper than one change (compose index-only splices) so a background writer
  doesn't force full reloads; only if background updates (the async spike) make it common.
- Record-name collisions in the checker; docs (README's List row and the model description).
- Rerun the app's flows and the visual diff.

## Open questions

- **Full replace is +17% in the Kotlin store** (23 → 27 ms at 10,000 rows, 12 samples each)
  though both builds do the same FFI work (Rust clone + lower, lift). Suspects: GC pressure
  (the patch path allocates a reference copy per change; the Java heap read higher), heap
  layout of the shadow's strings. Needs a profiler (Perfetto) on a real phone.
- **Keys make a replace's frames worse** (new compositions for every visible row): should
  `key:` stay opt-in (as prototyped), and should a replace that keeps ids (a refresh of the same
  feed) be the common case to optimize? With matching ids, a refresh is runs of changed rows,
  which the splices already handle.
- **The compare pass on the UI thread** (~2 ms cold at 10,000 rows on the emulator): is it worth
  a dirty flag? A `twinui::Rows<T>` wrapper (`DerefMut` marks it changed) would make untouched
  lists free, at the cost of a different field type in app code. Measure on a phone first.
- **Real-device numbers.** Everything here is an x86_64 emulator with software rendering on a
  fast shared host; the Rust and JVM work will be slower on a mid-range phone, and the frame
  times don't transfer at all.
- **Paging** for lists an app can't hold (endless feeds, database tables): a separate
  `List(source:)` feature, with its own design (who fetches, caching, ids up front for SwiftUI).
- Do two observers of one model (two stores, a test) need anything? Each tracks its own version;
  a store more than one change behind gets everything, which is correct but O(N).
