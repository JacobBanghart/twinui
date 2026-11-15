# Spike: what a crossing between Kotlin and Rust costs

How much of an Android call into Rust is the crossing itself (JNA, which UniFFI's Kotlin uses)
and how much is what it carries, how often twinui pays it, and what UniFFI's next release and a
JNI binding would change. The benchmark is `FfiBench` in `examples/biglist` (src/ffi.rs,
android/kotlin/FfiBench.kt, ios/FfiBench.swift); the list costs are [lists.md](lists.md).

## TL;DR

- **On UniFFI 0.32.2 every call costs ~11–14 µs and ~1.5 KB of JVM garbage before it does
  anything.** An empty call is 13.8 µs; the same work through hand-written JNI is 45 ns. A call
  carrying a String or a record is ~30–40 µs. Rust calling back into Kotlin is ~15 µs from a JVM
  thread and ~40 µs from a Rust thread (JNA attaches and detaches the thread every call).
- **UniFFI main (unreleased, #3056) removes most of the fixed cost**: scalar calls and object
  methods drop to 0.16–0.4 µs (60–90×), allocation to 17–34 B. Calls with a String or record
  still cost ~10 µs (the RustBuffer structure and its alloc/free), and **callbacks don't change**.
- **JNI floors**: a String out or in ~130 ns (~80× under main's UniFFI), a row ~1.7 µs (~6×), a
  callback 55–113 ns (~130–700×).
- **Big lists are data, not crossings**: 1,000 rows cost 1.66 ms and 10,000 rows ~20 ms on every
  binding tried; ~1.3 µs per row is the Kotlin side making five Strings and a Row, and a JNI row
  costs about the same. The splices in lists.md (send only changed rows) are what fix lists.
- **What it means for twinui**: a tap that changes one String field crosses three times (the
  action, the `changed` callback, the re-read): ~70 µs on 0.32.2, ~25 µs on main, < 1 µs with
  JNI. Under 0.5% of a 60 Hz frame either way. Where it adds up: chatty patterns (one call per
  row: 33 µs/row on 0.32.2, 10 on main, 1.7 with JNI, against 1.66 batched) and many callbacks
  from Rust threads (HTTP answers, background work).

## Setup

API 36 x86_64 emulator (twinui-pixel7) on KVM, AMD EPYC engineering-sample host shared with other
work (load ~9 of 128 cores); release builds (R8, Rust `--release`). Each probe runs on a
background JVM thread (`ffi-bench`; the main thread would ANR, and JNA's per-call path is the same
on any JVM thread), in batches grown to ~20 ms, 15 batches; the figure is the median batch's
ns per call, then the median of 3 fresh processes. JVM bytes per call come from
`art.gc.bytes-allocated` around an untimed pass with a GC on each side (the probe's lambda boxes
a Long: 32 B of every figure). Callbacks are timed in Rust. A mid-range arm64 phone will be
slower in absolute terms; the ratios are the point. iOS: the Swift harness is written, not run.

Configurations: **0.32.2** (released; what twinui uses), **main** (mozilla/uniffi-rs 482095c,
2026-11-12, with #3056 "pass RustCallStatus as a pointer into a per-thread buffer"; the CLI
needed `..Default::default()` on `GenerateOptions`), and **JNI** (hand-written `extern "system"`
functions in src/ffi.rs: the floor a JNI binding such as upstream's experimental
`uniffi-bindgen-kotlin-jni` could reach).

## Results (ns per call, median of 3 runs)

| What | 0.32.2 | main | JNI floor | B/call 0.32.2 → main |
|---|---:|---:|---:|---:|
| Kotlin call (floor) | 34 | 33 | | 32 |
| empty call | 13,806 | 161 | 44 (`add`) | 1,648 → 17 |
| two u32 in, u32 out | 11,287 | 228 | 44 | 1,536 → 33 |
| method on an object | 22,044 | 410 | | 2,928 → 34 |
| 32-char String out | 31,857 | 10,982 | 128 | 4,128 → 960 |
| 32-char String in | 39,613 | 14,856 | 131 | 4,416 → 1,376 |
| one Row (5 Strings + bool) | 33,438 | 9,503 | 1,762 | 4,416 → 1,472 |
| callback, JVM thread | 17,543 | 14,751 | 113 | |
| callback with a String, JVM thread | 39,321 | 23,477 | | |
| callback, Rust thread | 44,941 | 40,269 | 55 (attached once) | |
| a new Rust thread's first callback | 105,580 | 126,370 | | |

### Lists: one call returning n rows

| n | 0.32.2 total | main total | Rust clone + lower | per row |
|---:|---:|---:|---:|---:|
| 1 | 31 µs | 10 µs | 0.6 µs | |
| 10 | 49 µs | 25 µs | 3.6 µs | 2.5–4.9 µs |
| 100 | 204 µs | 169 µs | 33 µs | 1.7–2.0 µs |
| 1,000 | 1.66 ms | 1.61 ms | 0.34 ms | 1.6 µs |
| 10,000 | 19.5 ms | 20.6 ms | 4.6–5.4 ms | 2.0 µs |

Past ~100 rows the crossing is noise: ~75% is the Kotlin side lifting (reading the buffer,
making 5 Strings and a `Row` per row), ~25% Rust cloning and serializing. A hand-written JNI row
(1.76 µs, six `NewStringUTF`s and an array) is no cheaper per row than UniFFI's batched lift, so
a JNI binding wouldn't change the big-list numbers much; sending fewer rows does.

**One call per row vs one call for all** (what paging rows by index would do), 1,000 rows:
33 ms on 0.32.2, 9.5 ms on main, ~1.8 ms with JNI, against 1.6 ms batched.

## How often twinui crosses

The generated stores keep each field in Compose state, so drawing and recomposing never cross.
Crossings happen:

- **A screen's store is made**: one read per field (Settings in a production app port: 8 reads).
- **Each change**: one `changed(names)` callback, then one read per changed field (a list
  field: one `<field>_patch` call).
- **Each action**: one call (`store.model.chooseDark()`).
- **Each capability call and answer** (answers are callbacks, often from Rust threads).
- **Launch**: registration and callback tables (startup, measured separately: ~7 ms before
  the first frame).

A tap that changes one String: action + callback + read = ~22 + 15 + 32 ≈ 70 µs on 0.32.2,
~0.4 + 15 + 11 ≈ 26 µs on main, under 1 µs with JNI. lists.md's "~0.5–0.7 ms fixed in every
store figure" is these plus Compose's snapshot writes and cold caches.

## What to do

1. **Take the next UniFFI release** when it's out (the uniffi-jni-release-watch watcher emails on
   the JNI bindgen; #3056 lands in the same release). It's the cheapest win: 60–90× on scalar
   calls and object methods, ~3× on String/record calls, ~100× less garbage per call. The only
   change twinui needed here was `..Default::default()` on `GenerateOptions` (two lines).
2. **JNI bindings** (`uniffi-bindgen-kotlin-jni`) when they're released and its callback-interface
   bugs are fixed (#3073): ~100× on callbacks and String calls. Callbacks are the per-change cost
   main doesn't touch, and they matter most for capability answers from Rust threads.
3. **Keep data batched**: never one call per row. Lists: the splices from lists.md.
4. Nothing here argues for changing twinui's architecture (injected platform traits, stores
   mirroring fields): its crossings are few and per event, not per frame.

## Reproducing

```sh
cargo run -p twinui-cli -- build android --app examples/biglist --abis x86_64 --release
adb install -r target/twinui/biglist/android/app/build/outputs/apk/release/app-release.apk
# open biglist, tap "FFI", then:
adb logcat -d -s twinui:I | grep "bench ffi"
```

The `[patch.crates-io]` block that points UniFFI at main is in the branch's last commit; revert
it for 0.32.2.
