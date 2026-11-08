# nijii's Android startup: the setup twinui owns (lane start26, 2026-11-07)

Lane perf left nijii's twinui app barely ahead of the KMP app to Home with its data (TTFD −8.0 ms
[−14.5, −1.5]) and behind it on main-thread CPU (+13.6 [+11.7, +15.6]): twinui spent ~26 ms more
in `bindApplication`. This lane cut that, and found what made the splash go dark on the devbox.

**Setup.** `twinui bench` on the owner's Mac, emulator nijii-pixel7 (API 36 arm64, `-gpu host`),
compilation `none`, both apps seeded as in [bench.md](bench.md), launches interleaved. KMP is
bts-kmp-perf perf/baseline-profile with `reportFullyDrawn`, the same build in every run. twinui is
nijii (BackToSafety-twinui twinui-app) as `com.backtosafety.twinui`, release, on this lane's
commits. Each run's iterations are in [startup/](startup/); the change between two runs is
`startup/did.py`: the shift in median(twinui) − median(KMP), with a bootstrap 95% CI, so drift on
the Mac between runs (KMP's own medians moved up to 3 ms) cancels.

## Where the time went

A trace of bba215b with sections around each install (Perfetto, 3 cold launches): of twinui's
~25 ms in `bindApplication`, JNA registration was ~10 ms (`Native.register` binds every native
method of a UniFFI component when the app first touches it: nijii's own component 974 of them,
5.3 ms), the components' callback vtables ~5 ms, `System.loadLibrary` 2–4 ms, and nijii's `start`
proper (catalog, SQLite open, seed, theme) ~2.6 ms. The "DB open, 11 ms" was mostly nijii's
component registering on its first call.

## The changes

| change | TTFD | main-thread CPU | TTID |
|---|---|---|---|
| R8 drops the bindings' unused natives (f006bc9) | −9.0 [−15.5, −1.0] | −4.9 [−6.6, −2.8] | −3.5 [−8.0, +2.0] |
| `start-in-background` (ad38e8c, 7c1b766), on top | −1.0 [−9.5, +4.5] | −6.8 [−9.9, −5.1] | −0.5 [−5.5, +4.0] |
| both, against bba215b (final run) | **−12.0** [−19.0, −3.0] | **−13.1** [−14.7, −11.2] | −5.5 [−10.0, +1.5] |

Each is the change in twinui − KMP between runs of 50 a side (the final run 60).

**R8.** The app's rules kept `uniffi.**` whole. JNA only reflects on its structures and callbacks,
which the JNA rules keep, and binds natives by name, which `keepclasseswithmembernames` keeps; the
rest now shrinks like any code. Natives registered at launch: 1,525 → 489 (nijii's 974 → 431,
twinui's 134 → 28, each capability's ~60 → 4–6). The nijii component's registration fell from
5.3 to 3.5 ms, each capability's from ~0.5 to 0.05–0.08 ms.

**`start-in-background`.** The start runs on a thread of its own from the end of
`Application.onCreate`; the activity waits for it in `onAttachedToWindow`, just before its first
screen composes. In between, the main thread creates the activity and its window, much of it
asleep on the window manager (~15 ms in `activityResume`), so the start (nijii's component, its
13 vtables, the database) is done before it's waited for: no `twinui start: waiting` slice in any
traced launch. TTFD hardly moved because the emulator's 4 vCPUs are busy at launch (the start
thread was runnable but not running for 10 of its 27 ms); the main thread's CPU is what it saved.

**Found on the way:** Android 15+ sends `BOOT_COMPLETED` to an app leaving the stopped state, so
every `am force-stop`ped launch (the bench's, Macrobenchmark's) runs nijii's boot receiver before
the activity. A first version that waited for the start there held the main thread 11 ms; the
receivers now queue their work behind the start with `goAsync()`.

## Twinui against KMP, final (60 a side)

| metric | twinui | KMP | twinui − KMP | 95% CI |
|---|---|---|---|---|
| TTFD (Home with data) | 163.0 | 186.0 | **−23.0** | [−28.0, −16.5] |
| main-thread CPU | 75.0 | 75.7 | **−0.7** | [−1.7, +0.7] |
| TTID (KMP's first frame is blank) | 163.0 | 97.5 | +65.5 | [+63.0, +70.5] |

Before this lane, in the same setup: TTFD −11.0 [−17.0, −6.0], CPU +12.5 [+11.0, +13.5], TTID
+71.0 [+67.0, +75.0] (50 a side).

What twinui still does on the main thread before the first frame (~8 ms): `TwinRuntime.install`
3.8–4.1 ms (JNA's own start and twinui's component ~2 ms, its 7 vtables 1.1 ms), the six capability
installs 3.2 ms, `System.loadLibrary` 0.6–0.9 ms. These register adapters and lifecycle callbacks
that must exist before the activity, and two threads initializing UniFFI components at once is
the deadlock lane perf hit, so they stay first on the main thread. The first frame itself is
real content: its RenderThread compiles Skia's shaders for it (~19 ms of the frame), which KMP
pays a frame later.

## iOS

Same semantics (`TwinStart.swift`): the start on a queue of its own while the background frame
shows, the root waiting for it on the next turn. nijii's iOS `start` is ~0.7 ms, so there was
little to win; on simulator start26-iphone (iPhone 17 Pro, iOS 26.4), 40 a side, background start
against the same build without it: launch +0.4 ms [−3.5, +4.4], responsive +2.4 [−4.6, +6.3]. No
slower that the runs can tell.

## Tried and not kept

- **One combined UniFFI component, or UniFFI's JNI bindings.** UniFFI 0.32.2's Kotlin is JNA
  direct mapping only; and after R8 a capability's registration is 0.05–0.08 ms, so one
  registration for all of them would save under half a millisecond.
- **Checksums (`omit_checksums`).** Never run: a Kotlin component checks its checksums only when
  another component's `uniffiEnsureInitialized` asks, which nijii never does (no
  `IntegrityCheckingUniffiLib` in any trace).
- **Compiling the first frame's shaders on the idle RenderThread** (an offscreen `HardwareRenderer`
  drawing one of each primitive). The first frame still spent 18.7–19.8 ms compiling (Compose's
  draws need other program variants), and the warm-up's thread made `bindApplication` 15 ms
  longer. Reverted.

## The devbox's darkening splash

On the devbox's x86_64 emulator (`-gpu guest`, rendering in software), twinui's splash sometimes
fades to black before Home; KMP's never does. Recorded launches (screenrecord, the screen's mean
luma per frame): 2 of 48 at aec20ec, and they were the two slowest (2,430 and 2,570 ms to the
first frame against ~1.1–1.6 s); with three busy loops in the guest, 1 of 12, again the slowest
(3,962 ms). With logcat streaming, the launch that went black logged:

    E/SurfaceSyncGroup: Failed to receive transaction ready in 1000ms. Marking SurfaceSyncGroup(wmsSync-VRI[MainActivity]#0) as ready

`ViewRootImpl`'s first draw is a sync with the window manager that gives up after 1 s
(`TRANSACTION_READY_TIMEOUT`, times `ro.hw_timeout_multiplier`, unset there). When the
RenderThread's first frame takes longer, the window counts as drawn without its buffer, the
system plays the splash's exit (the icon fades, a sweep reveals the window), and the window under
it is black until the frame lands; Home follows within ~0.2 s. It's ours in that our first frame
is the content, whose shaders software GL compiles for over a second; KMP's first frame is blank
and cheap, so it never reaches the limit. On the Mac's emulator, with host or SwiftShader
rendering and even on one core, 0 of 52 launches went dark (first frames 0.4–1.0 s).

**Not changed.** The fix would be a cheap first frame (the background, or the splash's look) with
Home a frame later, which costs every phone a frame of time to Home with data to avoid a limit
only a software-rendering emulator reaches. That's the owner's call.

## Verification

nijii pinned to 606c7a9 with `start-in-background = true` (on twinui-app 08c8e79):
`BUILD=1 scripts/check` ok, its 28 golden files byte for byte; its 14 Maestro flows 14/14 on the
debug build (devbox, slot 5580), and 14/14 again on the release build, R8-shrunk and marked
debuggable for the flows' clock seam, since the debug build doesn't run R8.
`CARGO_INCREMENTAL=0 scripts/verify rust editor swift android`: ok (348 tests, editor 31 of 31,
142 Swift files parsed, every example's bindings and stores typechecked in Swift 5 and 6, every
example built for Android). nijii's iOS Release build with the background start builds on the Mac
(Xcode 27.2).

## Notes for the next run

- The CLI's generated project keeps the old package's sources when an app's `id` changes (two
  `MainActivity`s, an unresolved `R`); building nijii under another id for the bench needs that
  directory removed.
- On the devbox, slot 5580's emulator was stopped twice from outside this lane while its lock was
  held (21:57 and 22:09), each time just after the other slot's emulator was recreated.
