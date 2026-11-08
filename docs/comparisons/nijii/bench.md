# nijii: twinui vs KMP with `twinui bench` (lane bench, 2026-11-07)

`twinui bench` on the owner's Mac (M4 Pro, 48 GB), both apps on the same device, interleaved
A B B A: nijii's twinui app (BackToSafety-twinui twinui-app 417fc1a on twinui aec20ec, Release,
its id changed locally to `com.backtosafety.twinui` so both install side by side) and the KMP
app (bts-kmp-perf perf/baseline-profile cc49ae1: Android `benchmarkRelease`, iOS Release).
Both seeded the same way (seed.yaml, add-contacts.yaml: Margaret Smith, 14 contacts on Android,
7–8 on iOS). Every iteration of every app's numbers is in [bench/results.jsonl](bench/results.jsonl);
the journeys are beside it.

- **Android:** emulator nijii-pixel7 (pixel_7, API 36 google_apis arm64-v8a, 4 GB, `-gpu host`),
  compilation `none` (as an adb install runs; nijii at aec20ec has no profileinstaller, so
  `--compilation baseline` can't run for it).
- **iOS:** simulator iPhone 17 Pro A00C1D28 (iOS 26.4).
- The Mac wasn't quiet when the runs began (load average 8–14 from mediaanalysisd and Spotlight,
  falling to 5–6); the interleaving puts that on both apps alike.

## Results

Medians; twinui − KMP with a bootstrap 95% CI (scripts/bench-stats).

| platform | journey | metric | n | twinui | KMP | twinui − KMP | 95% CI |
|---|---|---|---|---|---|---|---|
| Android | startup | startup_ttid_ms | 20/20 | 170.0 | 96.0 | +74.0 | [+67.0, +79.0] |
| Android | startup | startup_main_cpu_ms | 20/20 | 94.9 | 83.2 | +11.7 | [+9.6, +14.1] |
| Android | scroll Settings | frame_duration_p50_ms | 10/10 | 16.53 | 19.58 | −3.04 | [−3.40, +0.17] |
| Android | scroll Settings | frame_duration_p90_ms | 10/10 | 20.03 | 21.71 | −1.68 | [−4.70, +2.62] |
| Android | scroll Settings | frame_duration_p99_ms | 10/10 | 24.82 | 25.63 | −0.81 | [−6.07, +5.47] |
| Android | scroll Settings | jank_pct | 10/10 | 1.08 | 0.90 | +0.19 | [−0.99, +1.36] |
| Android | scroll Contacts | frame_duration_p50_ms | 10/10 | 16.58 | 16.43 | +0.15 | [−0.04, +0.22] |
| Android | scroll Contacts | frame_duration_p90_ms | 10/10 | 20.31 | 17.35 | +2.96 | [−0.18, +3.69] |
| Android | scroll Contacts | frame_duration_p99_ms | 10/10 | 24.03 | 20.28 | +3.75 | [−1.33, +5.56] |
| Android | scroll Contacts | jank_pct | 10/10 | 0.68 | 0.00 | +0.68 | [−0.34, +1.02] |
| iOS | startup | startup_launch_ms | 20/20 | 531.2 | 538.1 | −6.9 | [−10.6, −3.2] |
| iOS | startup | startup_responsive_ms | 20/20 | 667.2 | 683.5 | −16.3 | [−19.4, −11.3] |
| iOS | scroll Settings | scroll_main_fps | 10/10 | 59.98 | 59.97 | +0.02 | [−0.21, +0.23] |
| iOS | scroll Settings | scroll_main_late_ms_per_s | 10/10 | 0.00 | 0.00 | 0 | [0, 0] |

- **Android startup:** twinui's first frame comes 74 ms after KMP's, and its main thread works
  12 ms more for it. Why wasn't traced here (the kept traces have the main thread's slices: run
  with `--keep-traces`). No app reports `Fully drawn` at these commits, so there's no TTFD; lane
  perf adds it to twinui.
- **Android scrolling:** no difference either way that the intervals rule out, on either list.
  An emulator's frames are a vsync apart (16.6 ms) whatever the app does; the tails hint at
  twinui's Contacts rows costing more, which a phone would say.
- **iOS startup:** twinui is first by 7 ms to its first frame and by 16 ms to responsive. The
  ios-start lane's video harness (settled Home −65 ms [−67, −61], first frame −16 [−31, −10],
  150 launches a side) times what the user sees settle, which these signposts don't; it stays
  the number for "Home is there".
- **iOS scrolling: needs a device.** A simulator has no hitch ratio: Instruments' Hitches and
  graphics instruments refuse it ("not supported on this platform"), and it signposts no
  scrolling, so XCTest's scroll metrics record nothing (lane ios-xctperf saw the same). The
  `scroll_main_…` rows are the app's main thread's frames (UIKit's update cycle signposts): both
  apps' main threads kept up at 60 fps with no late frame. They say nothing about the render
  server's hitches, which a user sees.
- **Contacts on iOS:** neither app's list scrolls under synthetic drags on the simulator
  (Maestro's swipes, XCTest's scroll), seemingly because the cards' press-and-hold reorder takes
  them, so iOS scrolled Settings in both apps, and Android scrolled both lists.

## Validation

**Android, against Macrobenchmark's StartupTimingMetric** (the KMP lane's module, CompilationMode
None, its target package made an instrumentation argument), on the same emulator:

- *The same launches:* Macrobenchmark's per-iteration `timeToInitialDisplayMs` against the
  `Displayed` line `twinui bench` reads, for those launches: Macrobenchmark − Displayed is
  −0.3 ms median (−0.7 to +0.1) for twinui and −0.4 ms (−2.9 to +0.2) for KMP, 10 each:
  `Displayed` is whole milliseconds.
- *Separate runs, alternated:* twinui 175.0–179.5 (`twinui bench`) against 171.3–183.8
  (Macrobenchmark), KMP 100.5–104.5 against 94.2–96.2: within each harness's own run-to-run
  spread for twinui, 6–8 ms high for KMP. The launches themselves are the same event; what's
  left is how each harness's conditions fall on the app.
- Two harness bugs this found, fixed: Maestro's `launchApp` starts an app from its driver's uid,
  which the system launches ~20 ms faster for twinui than a home-screen launch, so the CLI now
  launches as Macrobenchmark does; and profileinstaller's shader-cache broadcast starts the app's
  process, which made the next "cold" launch warm (64 ms for KMP), so the app is stopped after it
  and a launch into a running process is an error.

**iOS, against XCTApplicationLaunchMetric** (lane ios-xctperf's `--perf` tests, built for nijii,
`testLaunch`) on the same simulator, with `twinui bench`'s reader on the same launches' signposts:
XCTest kept 5 of its 10 iterations (it drops launches on a simulator; the first run kept none),
and those five are `twinui bench`'s value + 0.29 to 0.34 ms. XCTest's launches take ~865 ms
against ~550 ms for `simctl launch`'s: the same measurement of a launch XCTest makes differently.

## Time per iteration

From stopping the app to the iteration's numbers (median), and with Maestro's steps between:

| run | iterations | per iteration | with Maestro |
|---|---|---|---|
| Android startup | 40 | 2.2 s | 2.3 s |
| Android scroll Settings | 20 | 6.1 s | 6.5 s |
| Android scroll Contacts | 20 | 7.7 s | 8.0 s |
| iOS startup | 40 | 3.1 s | 3.3 s |
| iOS scroll Settings | 20 | 10.0 s | 10.3 s |

A scroll iteration is mostly Maestro's own steps: the launch and taps before the measuring, and a
wait for the screen to settle after each of the four swipes.
