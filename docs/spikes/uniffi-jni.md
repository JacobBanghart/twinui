# Spike: UniFFI 0.33 and its JNI Kotlin bindings (2026-11-25)

UniFFI 0.33.0 shipped on 2026-11-20. It includes `uniffi-bindgen-kotlin-jni`, an experimental
generator that writes Kotlin bindings over JNI instead of JNA, and fixes the two bugs that blocked
twinui (#3073, callback interfaces; #3074, methods on records). twinui moved to 0.33 and added the
JNI bindings as an opt-in backend: `[android] bindings = "jni"`
(docs/reference/android-bindings.md).

## TL;DR

- **Per call:** with JNI, a call that carries a String or a record is 30–100× cheaper than with
  0.33's JNA. A 32-char String passed in drops from 17.5 µs to 0.17 µs. Callbacks are about 100×
  cheaper (13.9 µs → 0.13 µs from a JVM thread, 42 µs → 0.28 µs from a Rust thread). A
  capability's round trip from a Rust thread is 147× cheaper (49.8 µs → 0.34 µs). Scalar calls
  were already cheap on 0.33's JNA (0.16 µs); with JNI they are at the hand-written floor
  (34–56 ns). **One regression:** a list of 100 or more records lifts about 25–30% slower with
  JNI (1,000 rows: 1.66 → 2.19 ms).
- **0.33 alone, still on JNA,** takes the empty call from 13.8 µs (0.32.2) to 0.16 µs. The String,
  record and callback costs stay where they were. That change is its own commit.
- **A whole app** was ported to twinui and built twice from one source, with JNA and with JNI. It
  was measured against the same app hand-written in Kotlin Multiplatform and Compose, on an arm64
  emulator, with 60 interleaved cold launches per app per run. The detailed report stays with that
  app; the numbers that matter for twinui:
  - **Startup:** JNI reaches the first screen with its data **16–17 ms sooner than JNA** in every
    run, and spends 8–10 ms less main-thread CPU before it.
  - **Against the hand-written app:** with no compiled code, JNI is 32 ms sooner. With each app's
    Baseline Profile compiled, the hand-written app is 7.5 ms sooner. The gap comes from twinui's
    first frame, which is the screen with its data (startup.md), not from the bindings.
  - **Memory:** PSS 5 s after launch is 25.0 MB with JNI, 29.0 MB with JNA, and 27.1 MB for the
    hand-written app.
  - **Journeys:** frames are level across all three apps. In the journey that fills a form and
    saves it, JNI spends 127 ms less main-thread CPU than JNA.
- **Size:** the app's arm64 APK is 346 KB bigger with JNI (6.00 → 6.34 MB). JNA's 177 KB native
  library and 72 KB of dex go away, but the app's library grows by 625 KB, because UniFFI's C-ABI
  scaffolding stays in beside the JNI scaffolding (below).

## Setup (per call)

- **Device:** emulator twinui-pixel7 (pixel_7, API 36 x86_64, KVM, `-gpu guest`).
- **Benchmark:** biglist's `FfiBench` (examples/biglist/src/ffi.rs, android/kotlin/FfiBench.kt), in
  a release build with R8.
- **Method:** each probe is the median of 15 batches of about 20 ms. Each figure is the median of
  3 fresh processes per binding, with JNA and JNI interleaved. Raw runs:
  [uniffi-jni-runs/ffi/](uniffi-jni-runs/ffi/).

## Per call (ns per call)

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
| **capability round trip, Rust thread** (Rust asks through a foreign trait; Kotlin answers by calling back into Rust) | | 49,835 | 339 | 147× | |
| a new Rust thread's first callback | 105,580 | 114,940 | 70,020 | 1.6× | |

JVM garbage per call: a String out 960 → 66 B, a String in 1,392 → 17 B, a Row 1,472 → 328 B.

| One call returning n rows | 0.33 JNA | 0.33 JNI |
|---:|---:|---:|
| 1 | 9.9 µs | 2.6 µs |
| 10 | 27.5 µs | 23.0 µs |
| 100 | 179 µs | 220 µs |
| 1,000 | 1.66 ms | 2.19 ms |
| 10,000 | 23.0 ms | 25.0 ms |

Past about 10 rows, JNI's lift is no cheaper; past 100 it is 20–30% slower. It allocates less
(316 KB against 528 KB for 1,000 rows), so the cost is time, not garbage. twinui's lists send
splices rather than whole lists (lists.md), so this is a rare path, but it's worth raising
upstream.

What this means for twinui:
- **A tap that changes one String** crosses the boundary three times: the action, the `changed`
  callback and the re-read. That costs about 26 µs on 0.33's JNA and under 1 µs with JNI.
- **A capability's answer from a Rust thread** (an HTTP response, a picked contact) drops from
  50 µs to a third of a microsecond.
- **The first callback on a new Rust thread** still costs about 70 µs, because the JVM attaches
  the thread.

## Size

The JNI library carries both scaffoldings:
- the JNI one, which twinui compiles in;
- UniFFI's C-ABI one, from `uniffi::setup_scaffolding!()` and every `#[uniffi::export]`, which
  the `macro-scaffolding` feature (on by default) keeps.

Dropping the C-ABI one from the Android build would need every crate's `uniffi` without default
features, while iOS and JNA builds keep them. Not tried yet.

## What twinui does for JNI

docs/reference/android-bindings.md describes the overall design. These parts weren't obvious:

- **The generator parses sources and expands no macros,** so nothing `screen!` makes (models,
  records, observers, canvases) is visible to it. The CLI writes an expanded copy of each crate
  that has a `screen!`, using twinui-dsl's own expansion. It then hands the generator cargo's
  metadata with that crate's `src_path` pointed at the copy
  (`CrateConfigSupplier::from_cargo_metadata`). A custom `BindgenPathsLayer` would be the obvious
  way, but `get_source_crates` returns `SourceCrate`, which uniffi_bindgen doesn't export
  (draft 3).
- **The generator wants a public path to every exported item,** but an app's screens usually live
  in private modules (`mod contacts;`). The generator then fails with "Can't find public path to
  item". A separate crate holding the scaffolding (the layout in the upstream README) can't reach
  those items, so the app crate compiles the scaffolding itself:
  - The CLI makes the copy's modules public, for the generator only.
  - It writes the scaffolding and builds with `TWINUI_JNI_SCAFFOLDING` naming it.
  - The root screen's expansion includes the file. It always names the variable with
    `option_env!`, so cargo rebuilds when it changes.
  - The scaffolding's runtime comes through `twinui::__private::jni_runtime`, so apps don't add a
    dependency. The app crate does depend on each UniFFI crate directly, because the scaffolding
    names them.
- **The first call from Rust into Kotlin on a thread Rust started panics** ("Class not found:
  uniffi/biglist/uniffi/UniffiKt", draft 1). twinui rewrites the scaffolding to use its own
  `CachedStaticMethod` (twinui/src/jni.rs), which falls back to the app's class loader; the
  scaffolding's `JNI_OnLoad` keeps that loader. FfiBench's capability round trip found the bug.
- **R8:**
  - The natives keep their names (`keepclasseswithmembernames`).
  - Each package's `uniffi.UniffiKt`, which Rust finds by name, is kept.
  - The binding types named in those methods' signatures are kept.
  - Everything else shrinks, and no JNA rules are needed.
- **The runtime and capability Kotlin compiled unchanged** against the JNI bindings: same packages,
  names and types.

## Verification

| What | JNA (default) | JNI |
|---|---|---|
| `CARGO_INCREMENTAL=0 scripts/verify rust editor swift android` | pass | pass (`TWINUI_ANDROID_BINDINGS=jni` for the whole run: every example and `twinui new`'s app built with JNI) |
| `scripts/verify ios` (Mac, Xcode 27.2) | pass (iOS doesn't depend on the Android bindings) | — |
| The ported app's Maestro flows, checks and goldens | pass | pass, goldens byte for byte |
| gallery `scripts/ui-diff base 3365425` (0.32.2/JNA → 0.33/JNI) | | 0 pixels differ in light, dark and large text |

- **Two bugs found along the way, both fixed:**
  - the runtime's class cache on Rust threads (above);
  - FfiBench.swift, which the ffi-cost spike wrote but never built (Swift 6's main actor).
- **One bug found but not fixed:** generating an app under a new id leaves the old id's package
  directory in target/twinui/<app>/android/app/src/main/kotlin, and its stale screens break the
  Kotlin build.

## Upstream issue drafts (not filed)

**1. kotlin-jni runtime: `FindClass` on a thread Rust started fails on Android.**

`CachedStaticMethod::get` (and `CachedClass`, `CachedMethod`) call `FindClass` lazily, on whichever
thread first uses the cache. On Android, `FindClass` from a thread attached with
`AttachCurrentThread` searches the system class loader, which doesn't have the app's classes. So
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

It passes if the same callback was first made from a JVM thread, because the cache is already
filled. Desktop JVMs search the application class path from attached threads, so JVM tests don't
see it. Two possible fixes:
- keep the class loader in the generated `JNI_OnLoad` (it runs on `System.loadLibrary`'s thread)
  and fall back to `ClassLoader.loadClass` when `FindClass` fails (twinui does this, by rewriting
  the scaffolding);
- resolve every cached class in `JNI_OnLoad`.

**2. kotlin-jni: past about 100 records, a list of records lifts 20–30% slower than with the JNA
bindings.** See the table above (API 36 x86_64 emulator, 5 Strings and a bool per record). JNI
allocates less per call, so the cost is time, not garbage.

**3. uniffi_bindgen: `SourceCrate` isn't exported,** but `BindgenPathsLayer::get_source_crates`
returns `Vec<SourceCrate>`. A layer outside the crate therefore can't implement it, for example to
point the parser at generated sources. `pub use bindgen_paths::SourceCrate` would fix it.

Not filed, because upstream documents it as unsupported: items a macro or a build script makes
(`include!(concat!(env!("OUT_DIR"), …))`, every `screen!`) aren't parsed.

## Owed

- **A real phone.** Every number here comes from an emulator. JNI's per-call ratios should hold
  on a phone; the absolute times won't.
- **JNI's APK size:** dropping UniFFI's C-ABI scaffolding from the JNI build (see Size).
- **The default:** JNI passes everything JNA does and wins every comparison against it except
  large list lifts. Upstream still calls it experimental.
