# Spike: UniFFI 0.33 and its JNI Kotlin bindings (lane uniffi-jni, 2026-11-25)

UniFFI 0.33.0 shipped on 2026-11-20 with `uniffi-bindgen-kotlin-jni`, an experimental generator of
Kotlin bindings over JNI instead of JNA, and with the two bugs that blocked twinui fixed (#3073,
callback interfaces; #3074, methods on records). This lane moved twinui to 0.33, added the JNI
bindings as an opt-in backend (`[android] bindings = "jni"`, docs/reference/android-bindings.md),
and measured three apps: nijii's hand-written Kotlin Multiplatform app (KMP), and nijii's twinui
app on 0.33 with JNA and with JNI.

## TL;DR

- **Startup, the headline (Mac arm64 emulator, 60 interleaved cold launches per app per run):**
  twinui with JNI reaches Home with its data **16–17 ms sooner than with JNA** in every run
  (−17.0 [−19.0, −15.0] ms with no compiled code, −16.5 [−19.5, −13.0] with every app's Baseline
  Profile), and spends **8–10 ms less main-thread CPU** before it. **Against KMP:** with no
  compiled code, JNI is 32 ms sooner to Home with data (−32.0 [−36.0, −24.0]); with each app's
  Baseline Profile compiled, as a store install gives, KMP's profile pays more and **KMP is 7.5 ms
  sooner** (+7.5 [+2.0, +10.5]: 137.0 against 129.5 ms), while JNI still spends **5.9 ms less
  main-thread CPU** (−5.9 [−7.0, −5.2]). twinui-JNA was 24 ms behind KMP in that run.
- **Memory:** 5 s after a cold launch, twinui-JNI's PSS is 25.0 MB, JNA's 29.0, KMP's 27.1 (10
  launches each; JNI −4.0 MB [−4.0, −3.9] against JNA, −2.1 [−2.1, −2.0] against KMP).
- **Journeys:** frames are level between the three (Settings' fling misses one vsync now and then
  in every app, twinui-JNA's most often; JNI against JNA flips sign between runs). The main
  thread's CPU isn't: adding a contact, twinui-JNI spends **127 ms less than JNA** [−153, −91] and
  **161 ms less than KMP** [−180, −131]; scrolling Contacts, twinui (either binding) ~107 ms less
  than KMP.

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
- **Startup, journeys, memory:** the owner's Mac (M4 Pro, 48 GB), emulator nijii-pixel7 (pixel_7,
  API 36 arm64-v8a, 4 GB, `-gpu host`), the three apps installed side by side, seeded alike
  (bench/seed.yaml: onboarded, 14 contacts), measured with `twinui bench` (Perfetto; Maestro
  journeys) with all three interleaved in every round (`--compare` twice, new in this lane). Journeys:
  nijii's bench/startup.yaml, scroll-settings.yaml, scroll-contacts.yaml (twinui-app's
  docs/comparisons/nijii/bench), and [add-contact.yaml](uniffi-jni-runs/journeys/add-contact.yaml)
  (new: open the form, type a name and a phone, save). Three runs:
  1. **no compiled code** (`--compilation none`, as an adb install runs): 60 launches, 20 rounds of
     each journey, PSS;
  2. **each app's shipped profile** (`--compilation baseline`): KMP's own Baseline Profile; twinui's
     APKs carry only their libraries' (Compose, AndroidX), nijii's twinui app having none: 60
     launches, 10 rounds of the scrolls (its add-contact failed: the scroll to the Add button was
     in the measured part and outgrew Maestro's 20 s on KMP; moved out of it after);
  3. **every app with its own Baseline Profile**: twinui's generated for each binding with
     `twinui profile android` (12,688 lines JNA, 11,194 JNI; the generator's cold start of a fresh
     install, so onboarding's first screen, not Home): 60 launches, 10 rounds of each journey.
  Raw results: [uniffi-jni-runs/](uniffi-jni-runs/) (mac-none, mac-shipped-profiles,
  mac-all-profiles), with each journey's per-iteration numbers.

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

## Startup (Mac arm64 emulator; medians, ms; differences with bootstrap 95% CIs)

TTFD is `Fully drawn`: twinui reports it when its first screen composes with its data (its first
frame is Home with data, so TTID = TTFD); KMP when Home has read its profile, contacts and places
(the measurement-only line above). KMP's first frame is a blank one, a frame before Home.

**Run 1, no compiled code**

| metric | n | KMP | twinui JNA | twinui JNI | **JNI − KMP** | JNI − JNA | JNA − KMP |
|---|---:|---:|---:|---:|---|---|---|
| TTFD (Home with data), ms | 60 | 175.5 | 160.5 | 143.5 | **-32.0 [-36.0, -24.0]** | -17.0 [-19.0, -15.0] | -15.0 [-19.0, -7.0] |
| TTID, ms | 60 | 95.0 | 160.5 | 143.5 | **+48.5 [+46.5, +50.0]** | -17.0 [-19.0, -15.0] | +65.5 [+64.0, +67.0] |
| main-thread CPU, ms | 60 | 77.0 | 69.9 | 60.4 | **-16.6 [-18.3, -15.8]** | -9.5 [-10.6, -8.2] | -7.1 [-9.3, -6.1] |

**Run 2, each app's shipped profile** (KMP its own; twinui only its libraries')

| metric | n | KMP | twinui JNA | twinui JNI | **JNI − KMP** | JNI − JNA | JNA − KMP |
|---|---:|---:|---:|---:|---|---|---|
| TTFD (Home with data), ms | 60 | 131.0 | 158.0 | 142.0 | **+11.0 [+6.5, +14.5]** | -16.0 [-20.5, -13.5] | +27.0 [+24.0, +30.0] |
| TTID, ms | 60 | 99.0 | 158.0 | 142.0 | **+43.0 [+38.5, +46.0]** | -16.0 [-20.5, -13.5] | +59.0 [+57.0, +61.0] |
| main-thread CPU, ms | 60 | 54.7 | 58.8 | 49.0 | **-5.8 [-7.0, -3.2]** | -9.8 [-11.3, -8.0] | +4.1 [+2.8, +6.3] |

**Run 3, every app with its own Baseline Profile**

| metric | n | KMP | twinui JNA | twinui JNI | **JNI − KMP** | JNI − JNA | JNA − KMP |
|---|---:|---:|---:|---:|---|---|---|
| TTFD (Home with data), ms | 60 | 129.5 | 153.5 | 137.0 | **+7.5 [+2.0, +10.5]** | -16.5 [-19.5, -13.0] | +24.0 [+19.0, +26.5] |
| TTID, ms | 60 | 98.0 | 153.5 | 137.0 | **+39.0 [+35.0, +41.5]** | -16.5 [-19.5, -13.0] | +55.5 [+52.0, +57.0] |
| main-thread CPU, ms | 60 | 52.9 | 55.4 | 47.0 | **-5.9 [-7.0, -5.2]** | -8.4 [-9.5, -7.0] | +2.5 [+1.0, +3.2] |

- JNI against JNA is the same in every run: −16 to −17 ms to Home, −8 to −10 ms of main-thread
  CPU. It's what JNA did at launch: its own start and `Native.register` for every native of each
  component the launch touches (twinui-app's docs/comparisons/nijii/startup.md traced ~10 ms of
  JNA registration in `bindApplication` before lane start26's R8 cut it to 489 natives), plus its
  callback tables; JNI binds natives lazily by symbol and registers nothing.
- KMP gains 44–46 ms from its profile (175.5 → 129.5–131), twinui 5–7 ms from its generated one
  (JNI 143.5 → 137.0): twinui's launch is mostly native code and the first composition, which a
  profile doesn't speed up, and its profile covers onboarding's first screen rather than Home.
- What's left between twinui-JNI and KMP with profiles (7.5 ms to Home) is twinui drawing Home with
  its data in its first frame (TTID 137 against KMP's blank 98), whose RenderThread work
  (startup.md: Skia's shaders, ~19 ms) KMP pays a frame later.

## Journeys (Mac arm64 emulator; per-iteration medians)

The emulator's frames are a vsync apart (16.6 ms) whatever an app does, so p50 is ~16.4 for
everyone; p90/p99 and jank are where a missed frame shows.

**Run 1, no compiled code: Scroll Settings**

| metric | n | KMP | twinui JNA | twinui JNI | **JNI − KMP** | JNI − JNA | JNA − KMP |
|---|---:|---:|---:|---:|---|---|---|
| frame p50, ms | 20 | 16.4 | 16.5 | 16.5 | **+0.1 [-0.0, +0.2]** | +0.0 [-0.1, +0.2] | +0.1 [-0.0, +0.2] |
| frame p90, ms | 20 | 17.4 | 18.0 | 21.2 | **+3.9 [+0.1, +4.2]** | +3.2 [-2.9, +4.1] | +0.7 [-0.3, +4.0] |
| frame p99, ms | 20 | 19.3 | 20.1 | 29.5 | **+10.1 [+0.1, +11.5]** | +9.4 [-4.0, +10.7] | +0.7 [-1.1, +10.1] |
| jank, % | 20 | 0.0 | 0.0 | 2.7 | **+2.7 [+0.0, +2.8]** | +2.7 [-2.7, +2.8] | +0.0 [+0.0, +2.8] |

**Run 1: Scroll Contacts**

| metric | n | KMP | twinui JNA | twinui JNI | **JNI − KMP** | JNI − JNA | JNA − KMP |
|---|---:|---:|---:|---:|---|---|---|
| frame p50, ms | 20 | 16.4 | 16.5 | 16.4 | **-0.0 [-0.1, +0.1]** | -0.0 [-0.1, +0.0] | +0.0 [-0.0, +0.1] |
| frame p90, ms | 20 | 17.5 | 17.3 | 17.5 | **-0.0 [-0.5, +0.2]** | +0.2 [-0.4, +0.3] | -0.2 [-0.5, +0.4] |
| frame p99, ms | 20 | 20.1 | 19.3 | 19.0 | **-1.1 [-2.0, +0.1]** | -0.3 [-1.0, +0.5] | -0.8 [-1.6, +0.3] |
| jank, % | 20 | 0.0 | 0.0 | 0.0 | **+0.0 [+0.0, +0.0]** | +0.0 [+0.0, +0.0] | +0.0 [+0.0, +0.0] |

**Run 1: add a contact** (the first version: the scroll to the Add button measured too)

| metric | n | KMP | twinui JNA | twinui JNI | **JNI − KMP** | JNI − JNA | JNA − KMP |
|---|---:|---:|---:|---:|---|---|---|
| frame p50, ms | 20 | 16.4 | 16.4 | 16.4 | **-0.0 [-0.1, -0.0]** | -0.0 [-0.0, +0.0] | -0.0 [-0.0, +0.0] |
| frame p90, ms | 20 | 18.4 | 18.1 | 18.0 | **-0.4 [-0.7, +0.1]** | -0.1 [-0.3, +0.1] | -0.3 [-0.7, +0.1] |
| frame p99, ms | 20 | 33.0 | 32.4 | 31.9 | **-1.1 [-3.0, +0.1]** | -0.5 [-2.6, +2.1] | -0.6 [-2.8, +0.3] |
| jank, % | 20 | 2.3 | 1.8 | 1.7 | **-0.6 [-1.4, +0.1]** | -0.0 [-0.7, +0.7] | -0.6 [-1.3, +0.0] |

**Run 2, each app's shipped profile: Scroll Settings**

| metric | n | KMP | twinui JNA | twinui JNI | **JNI − KMP** | JNI − JNA | JNA − KMP |
|---|---:|---:|---:|---:|---|---|---|
| frame p50, ms | 10 | 16.4 | 16.6 | 16.5 | **+0.1 [-0.1, +0.4]** | -0.1 [-0.2, +0.2] | +0.2 [-0.0, +0.3] |
| frame p90, ms | 10 | 17.5 | 21.8 | 17.5 | **-0.0 [-3.1, +4.4]** | -4.3 [-4.7, +0.2] | +4.2 [+0.6, +4.8] |
| frame p99, ms | 10 | 19.8 | 30.0 | 20.0 | **+0.2 [-8.8, +11.1]** | -10.0 [-11.6, +1.4] | +10.2 [+0.7, +11.7] |
| jank, % | 10 | 0.0 | 4.1 | 0.0 | **+0.0 [-2.7, +5.4]** | -4.1 [-5.6, +1.5] | +4.1 [+0.0, +5.6] |

**Run 2: Scroll Contacts**

| metric | n | KMP | twinui JNA | twinui JNI | **JNI − KMP** | JNI − JNA | JNA − KMP |
|---|---:|---:|---:|---:|---|---|---|
| frame p50, ms | 10 | 16.4 | 16.4 | 16.4 | **+0.0 [-0.1, +0.1]** | -0.0 [-0.5, +0.1] | +0.0 [-0.1, +0.5] |
| frame p90, ms | 10 | 17.6 | 17.4 | 17.4 | **-0.2 [-2.4, +2.0]** | +0.0 [-2.6, +2.4] | -0.2 [-2.4, +2.0] |
| frame p99, ms | 10 | 21.9 | 20.4 | 19.8 | **-2.1 [-7.5, +2.7]** | -0.6 [-3.5, +4.5] | -1.5 [-6.9, +1.4] |
| jank, % | 10 | 0.2 | 0.0 | 0.0 | **-0.2 [-0.4, +0.5]** | +0.0 [-0.9, +0.5] | -0.2 [-0.4, +0.7] |

**Run 3, every app with its own Baseline Profile: Scroll Settings** (with the main thread's CPU
over the measured steps, which `twinui bench` records for journeys since this lane)

| metric | n | KMP | twinui JNA | twinui JNI | **JNI − KMP** | JNI − JNA | JNA − KMP |
|---|---:|---:|---:|---:|---|---|---|
| frame p50, ms | 10 | 16.4 | 16.5 | 16.5 | **+0.1 [-0.1, +0.3]** | +0.0 [-0.1, +0.2] | +0.1 [-0.1, +0.3] |
| frame p90, ms | 10 | 17.2 | 17.6 | 17.4 | **+0.2 [-0.3, +4.7]** | -0.3 [-4.3, +4.2] | +0.4 [-0.2, +4.5] |
| frame p99, ms | 10 | 18.4 | 20.0 | 19.4 | **+0.9 [-2.3, +10.7]** | -0.6 [-11.3, +8.7] | +1.6 [-1.1, +11.5] |
| jank, % | 10 | 0.0 | 0.0 | 0.0 | **+0.0 [+0.0, +4.2]** | +0.0 [-2.7, +2.8] | +0.0 [-0.0, +2.7] |
| main-thread CPU, ms | 10 | 70.2 | 66.5 | 66.7 | **-3.5 [-11.5, +2.2]** | +0.2 [-7.5, +6.3] | -3.7 [-11.6, +3.6] |

**Run 3: Scroll Contacts**

| metric | n | KMP | twinui JNA | twinui JNI | **JNI − KMP** | JNI − JNA | JNA − KMP |
|---|---:|---:|---:|---:|---|---|---|
| frame p50, ms | 10 | 16.4 | 16.4 | 16.4 | **+0.0 [-0.0, +0.0]** | +0.0 [-0.1, +0.0] | +0.0 [-0.0, +0.1] |
| frame p90, ms | 10 | 17.3 | 17.3 | 17.4 | **+0.0 [-0.1, +0.7]** | +0.0 [-1.5, +0.7] | -0.0 [-0.2, +1.6] |
| frame p99, ms | 10 | 20.9 | 20.2 | 20.3 | **-0.6 [-2.3, +1.1]** | +0.1 [-3.4, +1.3] | -0.6 [-1.6, +2.3] |
| jank, % | 10 | 0.2 | 0.0 | 0.0 | **-0.2 [-0.4, +0.5]** | +0.0 [-0.5, +0.5] | -0.2 [-0.6, +0.3] |
| main-thread CPU, ms | 10 | 582.3 | 473.3 | 475.0 | **-107.3 [-126.7, -84.9]** | +1.8 [-14.5, +28.8] | -109.0 [-135.8, -91.7] |

**Run 3: add a contact** (the scroll to the Add button not measured)

| metric | n | KMP | twinui JNA | twinui JNI | **JNI − KMP** | JNI − JNA | JNA − KMP |
|---|---:|---:|---:|---:|---|---|---|
| frame p50, ms | 10 | 16.3 | 16.3 | 16.3 | **-0.0 [-0.2, +0.1]** | -0.0 [-0.2, +0.1] | -0.0 [-0.1, +0.1] |
| frame p90, ms | 10 | 19.0 | 18.1 | 19.0 | **+0.1 [-1.2, +0.6]** | +0.9 [-0.4, +1.4] | -0.9 [-1.6, -0.2] |
| frame p99, ms | 10 | 35.0 | 34.2 | 33.2 | **-1.8 [-4.5, +2.5]** | -1.0 [-5.5, +3.5] | -0.8 [-3.6, +3.7] |
| jank, % | 10 | 4.6 | 3.6 | 3.5 | **-1.1 [-2.0, +0.7]** | -0.2 [-1.7, +1.8] | -0.9 [-2.0, +0.6] |
| main-thread CPU, ms | 10 | 1252.9 | 1219.2 | 1092.1 | **-160.8 [-179.5, -131.3]** | -127.1 [-153.0, -91.1] | -33.7 [-53.0, -14.2] |


- Settings' fling sometimes misses one vsync (a ~29 ms frame, 2.7% jank for that iteration), and
  that's what moves p90/p99 and the CIs. Iterations with a missed frame, run 1: KMP 4/20, JNA 9/20,
  JNI 12/20; run 2: KMP 4/10, JNA 8/10, JNI 4/10. twinui-JNA's Settings misses more often than
  KMP's in both runs, JNI's in one; JNA and JNI swap places between runs, so the bindings aren't
  what decides it (a fling doesn't cross into Rust).
- Contacts and adding a contact: no difference in frames between the three.
- **The main thread's CPU is where the journeys differ** (run 3, 10 rounds): adding a contact (two
  fields typed a character at a time, each keystroke an action into Rust, a `changed` callback and
  re-reads) costs twinui-JNI **127 ms less than JNA** (−127.1 [−153.0, −91.1]) and **161 ms less
  than KMP** (−160.8 [−179.5, −131.3]); JNA is 34 ms under KMP. Scrolling Contacts, twinui is ~107 ms
  under KMP with either binding (why wasn't traced), and
  Settings is level. Where an interaction crosses into Rust often, JNI's per-call savings show up
  as main-thread time.

## Memory (Mac arm64 emulator, run 1)

PSS (`dumpsys meminfo`, TOTAL PSS) 5 s after a cold launch to Home, 10 launches each, interleaved:

| | KMP | twinui JNA | twinui JNI | JNI − KMP | JNI − JNA | JNA − KMP |
|---|---:|---:|---:|---|---|---|
| PSS, MB (median) | 27.1 | 29.0 | 25.0 | **−2.1 [−2.1, −2.0]** | −4.0 [−4.0, −3.9] | +1.9 [+1.8, +2.0] |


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

Devbox unless it says the Mac. twinui at 34a92b5 for the verify runs (the commits after it touch
only FfiBench's Swift, docs and the bench's results); nijii's flows on 0a40ba1, its checks on
34a92b5.

| What | JNA (default) | JNI |
|---|---|---|
| `CARGO_INCREMENTAL=0 scripts/verify rust editor swift android` | pass | pass (`TWINUI_ANDROID_BINDINGS=jni` for the whole run: every example and `twinui new`'s app built with JNI) |
| `scripts/verify ios` (Mac, Xcode 27.2; every example and `twinui new`'s app for the simulator) | pass (iOS doesn't depend on the Android bindings) | — |
| nijii, 14 Maestro flows (`PORT=5580 twinui/scripts/flows`) | 14/14 | 14/14 |
| nijii, `BUILD=1 twinui/scripts/check` (tests, doctor, goldens, Android build) | pass | pass |
| nijii golden/ (28 files) | byte for byte | byte for byte |
| nijii-core's own tests on 0.33 (`core/`, `cargo test --locked`) | pass | (the same crate) |
| gallery `scripts/ui-diff base 3365425` (0.32.2/JNA → 0.33/JNI) | | 0 pixels differ, light, dark, large text |

- The flows first failed in every flow, on both bindings, at onboarding's name step: the devbox's
  nijii-pixel7 AVD had a test IME left as the default (2026-11-14), so the flows' hide-keyboard
  back press left the screen. BackToSafety main fixed this in cc9a747 (prepare-android.sh selects
  LatinIME); twinui-app's copy of the harness predates it. With that fix applied in the lane's
  worktree (uncommitted, for the orchestrator), all pass.
- Two bugs found on the way, fixed here: the runtime's class cache on Rust threads (above), and
  FfiBench.swift, which the ffi-cost spike wrote but never built (Swift 6's main actor).
- One found, not fixed: generating an app under a new id leaves the old id's package directory in
  target/twinui/<app>/android/app/src/main/kotlin, and its stale screens break the Kotlin build.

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

- **A phone.** Every number here is an emulator's; JNI's per-call ratios should hold on a phone,
  absolute times won't.
- **The hand-written apps beside nijii's core** (twinui-app's android/ and ios/, if they still
  build from core/) weren't rebuilt on 0.33; core's tests and its bindgen were.
- **JNI's APK size:** dropping UniFFI's C-ABI scaffolding from the JNI build (~600 KB of the
  library, a guess) needs the `macro-scaffolding` feature off for Android only; not tried.
- **Startup's remaining gap to KMP** with profiles (7.5 ms) is twinui's first frame being Home with
  its data; startup.md's question, not the bindings'.
