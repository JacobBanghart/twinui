# Spike: UniFFI 0.33 and its JNI Kotlin bindings (lane uniffi-jni, 2026-11-25)

UniFFI 0.33.0 shipped on 2026-11-20 with `uniffi-bindgen-kotlin-jni`, an experimental generator of
Kotlin bindings over JNI instead of JNA, and with the two bugs that blocked twinui fixed (#3073,
callback interfaces; #3074, methods on records). This lane moved twinui to 0.33, added the JNI
bindings as an opt-in backend (`[android] bindings = "jni"`, docs/reference/android-bindings.md),
and measured three apps: nijii's hand-written Kotlin Multiplatform app (KMP), and nijii's twinui
app on 0.33 with JNA and with JNI.

## TL;DR

<!-- STARTUP-TLDR -->

- **Per call (FfiBench, devbox emulator):** JNI makes a call carrying a String or a record 30–100×
  cheaper than 0.33's JNA (a 32-char String in: 17.5 µs → 0.17 µs), callbacks ~100× (13.9 µs →
  0.13 µs from a JVM thread, 42 µs → 0.28 µs from a Rust thread), and a capability's round trip
  from a Rust thread 147× (49.8 µs → 0.34 µs). Scalar calls were already cheap on 0.33's JNA
  (0.16 µs) and are at the hand-written floor with JNI (34–56 ns). One regression: a list of ≥100
  records lifts ~25–30% slower with JNI (1,000 rows: 1.66 → 2.19 ms).
- **0.33 alone, still on JNA,** already takes the empty call from 13.8 µs (0.32.2) to 0.16 µs; the
  String, record and callback costs stay where they were. That's the separate 0.33 commit.
- **Size:** the arm64 APK is 346 KB bigger with JNI (6.00 → 6.34 MB): JNA's 177 KB native library
  and 72 KB of dex go, but the app's library grows 625 KB, because UniFFI's C-ABI scaffolding (the
  `macro-scaffolding` feature every crate turns on by default, which iOS and JNA need) stays in
  beside the JNI scaffolding.
- **What JNI needed from twinui** (all in twinui, nothing patched upstream): the CLI expands
  `screen!` for the generator, which parses sources and expands no macros; the scaffolding is
  compiled in the app crate (through its root screen), because the generator wants a public path
  to everything and nijii's screens live in private modules; and twinui replaces the runtime's
  method cache, which panics when Rust first calls Kotlin from a thread it started (upstream bug,
  draft below).
- **What JNI needed from nijii:** its core's `AnalyticsEvent` was `include!`d from a build
  script's OUT_DIR, which the generator can't see; it's written into `src/` now (a 10-line change
  in core/build.rs and analytics.rs).

## Setup

- **twinui:** branch `uniffi-jni` (this lane), the measured builds from 0a40ba1.
- **nijii twinui app:** BackToSafety-twinui `twinui-app` ea35f0e with its twinui pin moved to this
  branch, its UniFFI (and nijii-core's) moved to 0.33.0, and nijii-core's generated
  `AnalyticsEvent` moved into `src/` (above). Release, arm64, built twice from the same source:
  `com.backtosafety.twinuijna` (JNA) and `com.backtosafety.twinuijni` (JNI). nijii's twinui app
  has no Baseline Profile of its own.
- **KMP:** BackToSafety `main` cc9a747 (with its Baseline Profile, PR #4), release, plus one
  measurement-only line, not committed: `ReportDrawnWhen { profileRead && contacts != null &&
  placeCount != null }` in HomeScreen, so it reports Home with its data as `Fully drawn` (TTFD), as
  twinui does when its first screen composes with its data. Without it KMP has no TTFD.
- **Per call:** devbox, emulator twinui-pixel7 (pixel_7, API 36 x86_64, KVM, `-gpu guest`), biglist's
  `FfiBench` (from spike-ffi-cost, plus a capability round trip), release, R8. Each probe is the
  median of 15 ~20 ms batches; the figure is the median of 3 fresh processes per binding, JNA and
  JNI interleaved. Raw runs: [uniffi-jni-runs/ffi/](uniffi-jni-runs/ffi/).
- **Startup, journeys, memory:** <!-- MAC-SETUP -->

## Per call (devbox emulator, ns per call)

| What | 0.32.2 JNA (ffi-cost.md) | 0.33 JNA | 0.33 JNI | JNI vs 0.33 JNA | hand-written JNI |
|---|---:|---:|---:|---:|---:|
| Kotlin call (floor) | 34 | 35 | 33 | | |
| empty call | 13,806 | 158 | 34 | 4.6× | 44–48 |
| two u32 in, u32 out | 11,287 | 240 | 46 | 5.2× | 44–48 |
| method on an object | 22,044 | 481 | 56 | 8.6× | |
| 32-char String out | 31,857 | 10,887 | 372 | 29× | 127–130 |
| 32-char String in | 39,613 | 17,478 | 173 | 101× | 131–135 |
| one Row (5 Strings + bool) | 33,438 | 11,667 | 2,051 | 5.7× | 1,863–2,014 |
| callback, JVM thread | 17,543 | 13,944 | 130 | 107× | 91–113 |
| callback with a String, JVM thread | 39,321 | 24,212 | 466 | 52× | |
| callback, Rust thread | 44,941 | 42,466 | 281 | 151× | 55–113 |
| **capability round trip, Rust thread** (Rust asks through a foreign trait, Kotlin answers by calling back into Rust) | | 49,835 | 339 | 147× | |
| a new Rust thread's first callback | 105,580 | 114,940 | 70,020 | 1.6× | |

JVM garbage per call: a String out 960 → 66 B, a String in 1,392 → 17 B, a Row 1,472 → 328 B.

| One call returning n rows | 0.33 JNA | 0.33 JNI |
|---:|---:|---:|
| 1 | 9.9 µs | 2.6 µs |
| 10 | 27.5 µs | 23.0 µs |
| 100 | 179 µs | 220 µs |
| 1,000 | 1.66 ms | 2.19 ms |
| 10,000 | 23.0 ms | 25.0 ms |

Past ~10 rows JNI's lift is no cheaper, and past 100 it's 20–30% dearer (it allocates less: 316 KB
against 528 KB for 1,000 rows). twinui's lists send splices, not whole lists (lists.md), so this
is a rare path; worth an upstream look all the same.

What it means for twinui: a tap that changes one String crosses three times (the action, the
`changed` callback, the re-read): ~26 µs on 0.33's JNA, under 1 µs with JNI. A capability's answer
from a Rust thread (an HTTP response, a picked contact) was 50 µs and is now a third of a
microsecond; the very first callback on a new Rust thread still costs ~70 µs (the JVM attaching it).

<!-- MAC-RESULTS -->

## APK size (arm64, release)

| | KMP | twinui JNA | twinui JNI |
|---|---:|---:|---:|
| APK (KMP: its universal APK less the other ABIs' libraries) | 5.21 MB | 6.00 MB | 6.34 MB |
| dex (compressed) | 1.81 MB | 1.81 MB | 1.74 MB |
| app's native library | — (libsqliteJni 1.28 MB) | libnijii 3.34 MB | libnijii 3.97 MB |
| JNA (`libjnidispatch.so`) | — | 177 KB | — |

The JNI library carries both scaffoldings: the JNI one twinui compiles in, and UniFFI's C-ABI
one from `uniffi::setup_scaffolding!()` and every `#[uniffi::export]`, which the `macro-scaffolding`
feature (on by default) keeps. Turning it off for the Android build would need every crate's
`uniffi` without default features, and iOS and JNA builds with them; not tried.

## What twinui does for JNI

docs/reference/android-bindings.md has the shape. The parts that weren't obvious:

- **The generator parses sources and expands no macros.** Everything `screen!` makes (models,
  records, observers, canvases) is invisible to it. The CLI writes an expanded copy of each crate
  with a `screen!` (twinui-dsl's own expansion) and hands the generator cargo's metadata with that
  crate's `src_path` pointed at the copy (`CrateConfigSupplier::from_cargo_metadata`). A custom
  `BindgenPathsLayer` would be the obvious way, but `get_source_crates` returns `SourceCrate`,
  which uniffi_bindgen doesn't export (draft 3).
- **The generator wants a public path to every exported item**, and nijii's screens are in
  private modules (`mod contacts;`): "Can't find public path to item: ContactItem". A separate
  crate holding the scaffolding (the upstream README's layout) can't reach them, so the app crate
  compiles it: the CLI makes the copy's modules public for the generator only, writes the
  scaffolding, and builds with `TWINUI_JNI_SCAFFOLDING` naming it; the root screen's expansion
  includes it (and always names the variable with `option_env!`, so cargo rebuilds when it changes).
  The scaffolding's runtime comes through `twinui::__private::jni_runtime`, so apps don't add a
  dependency; the app crate does depend on each UniFFI crate directly (it names them).
- **Rust calling Kotlin first from a thread it started panics** ("Class not found:
  uniffi/biglist/uniffi/UniffiKt", draft 1). twinui rewrites the scaffolding to use its own
  `CachedStaticMethod` (twinui/src/jni.rs), which falls back to the app's class loader, kept by the
  scaffolding's `JNI_OnLoad`. FfiBench's capability round trip found it; nijii's flows and the
  callback rows above pass with it.
- **R8:** the natives keep their names (`keepclasseswithmembernames`), each package's
  `uniffi.UniffiKt` (what Rust finds by name) and the names of the bindings' types (in those
  methods' signatures) are kept; the rest shrinks. No JNA rules.
- The runtime and capability Kotlin compiled unchanged against the JNI bindings: same packages,
  names and types.

## Verification

<!-- VERIFY -->

## Upstream issue drafts (not filed)

**1. kotlin-jni runtime: `FindClass` on a thread Rust started fails on Android.**
`CachedStaticMethod::get` (and `CachedClass`, `CachedMethod`) call `FindClass` lazily, on whichever
thread first uses the cache. On Android, `FindClass` from a thread attached with
`AttachCurrentThread` searches the system class loader, which doesn't have the app's classes, so
the first callback a Rust thread makes into a callback interface panics. Minimal repro:

```rust
#[uniffi::export(with_foreign)]
pub trait Sink: Send + Sync { fn ping(&self); }
#[uniffi::export]
pub fn ping_from_thread(sink: Arc<dyn Sink>) { std::thread::spawn(move || sink.ping()).join().unwrap(); }
```
```kotlin
pingFromThread(object : Sink { override fun ping() {} })  // Android: panic, Class not found: uniffi/<crate>/uniffi/UniffiKt
```

It passes if the same callback was first made from a JVM thread (the cache is filled). Desktop
JVMs search the application class path from attached threads, so JVM tests don't see it. A fix:
keep the class loader in the generated `JNI_OnLoad` (it runs on `System.loadLibrary`'s thread)
and fall back to `ClassLoader.loadClass` when `FindClass` fails, or resolve every cached class in
`JNI_OnLoad`. (twinui does the first, by rewriting the scaffolding.)

**2. kotlin-jni: a list of records lifts 20–30% slower than the JNA bindings past ~100 records**
(table above; API 36 x86_64 emulator, 5 Strings + a bool per record). JNI allocates less per
call, so it's time, not garbage.

**3. uniffi_bindgen: `SourceCrate` isn't exported**, but `BindgenPathsLayer::get_source_crates`
returns `Vec<SourceCrate>`, so a layer outside the crate can't implement it (to point the parser
at generated sources, say). `pub use bindgen_paths::SourceCrate` would do.

Not filed as issues (documented upstream as unsupported): items a macro or a build script makes
aren't parsed (`include!(concat!(env!("OUT_DIR"), …))` in nijii-core, every `screen!`).

## Owed

<!-- OWED -->
