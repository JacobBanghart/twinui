# Decisions from the 2026-11-03 spikes

One row per decision the spikes left for the owner. Status: **decided**, **direction** (decided in
principle, a question remains), **researching**, or **open** (not yet discussed). The spike write-ups
are on the local `spike-*` branches, in `docs/spikes/`.

## View language (spike-dsl)

| # | Decision | Status | Answer |
|---|---|---|---|
| D1 | Ship the editor support (rust-analyzer sees inside `view { }`, errors list options, generated reference) | decided | Ship it. |
| D2 | Rely on rust-analyzer specifically, and run the editor probe in CI | decided | Yes. Alternatives considered: see the reply of 2026-11-03 (own LSP, plain-Rust builder views, `.twin` files). |
| D3 | Theme defaults may hide values from the view | decided | Yes, and more defaults may follow (Card spacing 0, Text color). |
| D4 | `look:` takes several looks | decided | Yes: `look: [tile, warning]`, later looks override earlier ones, and an explicit attribute overrides every look. |
| D5 | Row `align: center` later becomes a no-op | decided | No: it stays an error that names `justify: center`. One spelling per meaning. |
| D6 | `components.rs` becomes a real module | decided | Yes, required: a loose file is an error. |
| D7 | README's element table becomes a link to the generated reference | decided | Yes. |
| D8 | Write down twinui's opinions | decided | `docs/opinions.md`: each rule twinui enforces on purpose, and why. |
| D9 | Card vs shared modifiers + `Box` | decided | Card is twinui's own (a Column plus modifiers); only Button keeps the native look. Recommended: every element takes the same attributes in one fixed box model, Card becomes a look. Sub-questions D9a–j. `docs/spikes/modifiers-and-box.md` (spike-dsl). |
| D10 | Rust expressions in views (`Text(name.len())`) | decided | Wanted. Prototyped on spike-expr: each expression becomes a hidden method, so rustc checks it. Sub-questions D10a–f. `docs/spikes/view-expressions.md` (spike-expr). |
| D11 | Attribute creep: Android's doing or ours? What theming should mean | decided | Ours: hand-written Compose and SwiftUI carry the same styling per element; twinui's extra comes from copied branches and components without children. Sub-questions D11a–i. `docs/spikes/theming.md` (spike-dsl). |
| D12 | Fewer brackets and Spacers | decided | Chaining vs shared attributes makes no difference; flattening wrappers does. Folded into D9. |
| D13 | Translations | decided | Needs a fix. Recommended: keep i18next JSON, Rust formats with arguments, checked at compile time, CLI writes the OS locale files. Sub-questions D13a–h. `docs/spikes/translations.md` (spike-i18n). |

### Sub-questions (recommendation in brackets; all accepted 2026-11-03)

D11c: pixel parity stays the goal for nijii (default). D13b: nijii-rust's i18n/ is the source of truth, read-only here, so D13g waits.

**D9, modifiers and Box**
- D9a Normalize modifier order into one box model (margin, size, background, border, clip, padding) [yes]
- D9b A chained `.padding()` spelling as well [no: one spelling]
- D9c Component parameters that clash with shared attribute names (`label`) [error: shared names are reserved]
- D9d Fill: keep the implicit rule (containers fill, first Text in a Row fills) or explicit `fill` [explicit]
- D9e Rename Stack to Box [yes]
- D9f Card: a look plus an alias, or removed [look plus alias]
- D9g nijii's 69 irregular Spacers become margins [yes]
- D9h `frame:` for a fixed box, `size:` only for Icon, Image, Spacer [yes]
- D9i A pressed state for tappables on iOS [yes]
- D9j Components take children next [yes]

**D10, view expressions**
- D10a How much logic: any single Rust expression, no blocks or closures [yes]
- D10b A panicking expression: crash with the view line in the log, or fall back [crash, with a panic hook]
- D10c Rust formats bound numbers too, so `Text(x)` and `Text(x + 1)` agree [yes]
- D10d Row expressions: separate value lists or one generated row record [one record]
- D10e Accept two evaluations per action for now [yes]
- D10f Hidden method names: readable or numbered [readable]

**D11, theming**
- D11a Fix iOS text styles ignoring Dynamic Type and line height [yes, a bug]
- D11b Look: identical on both, native on each, or brand surfaces with native controls [brand surfaces, native controls]
- D11c Pixel parity with the RN app stays a goal for nijii [owner]
- D11d A fixed core set of color and type roles, apps may add [yes]
- D11e Wallpaper (dynamic) color off when the theme sets colors [yes]
- D11f A filled Card has no border by default [yes]
- D11g Views name roles only, the raw palette stays in theme.toml [yes]
- D11h Subtree overrides now [no, when an app needs them]
- D11i Cap text scaling for display text like the countdown [yes, per style]

**D13, translations**
- D13a i18next JSON v4 or Fluent [JSON]
- D13b nijii's catalog source of truth (nijii-app's has drifted) [owner]
- D13c Ship only `en` in release until Spanish is reviewed, as the reference apps do [yes]
- D13d In-app language picker uses the OS per-app language [yes]
- D13e `t()` arguments may be expressions [yes, with D10]
- D13f `emergencyNumber` as a default argument in code [yes]
- D13g Add `_zero` plural forms to the shared catalog [yes, if D13b allows]
- D13h iOS permission prompts and app name move into the catalog [yes]

## Async (spike-async)

| # | Decision | Status | Answer |
|---|---|---|---|
| A1 | Default executor: built-in pool with tokio opt-in, or tokio always | decided | Built-in pool by default; `tokio` feature opt-in. |
| A2 | Cancel a screen's tasks when it leaves, or keep them running | decided | Keep running; a screen cancels in `on_exit` if it wants. |
| A3 | `Loadable`'s error: a string, or typed errors the view can read | decided | String now; typed errors later through view expressions. A panic in the work is an error too, with the panic's message. |
| A4 | `update()` from inside an action: keep the panic, or queue it | decided | Keep the panic. `with_state` and a getter panic the same way there, and inside a read, where they'd deadlock. |

## Networking (spike-network)

| # | Decision | Status | Answer |
|---|---|---|---|
| N1 | Certificate pinning: needed? config or code? | decided | Needed. Pins are platform config (network security config, Info.plist) for the platform client. A pinned host is reached over verified TLS or not at all (docs/opinions.md). |
| N2 | Uploads that must finish while iOS suspends the app | decided | Not needed. |
| N3 | App cores that run off the phone (server, desktop) | decided | Not needed: phone builds only. |
| N4 | OkHttp on Android, or HttpURLConnection | decided | HttpURLConnection until HTTP/2 or a cache is needed. |
| N5 | `[http] cleartext-hosts` in twinui.toml for dev servers | decided | Not now. |

## Big lists (spike-lists)

| # | Decision | Status | Answer |
|---|---|---|---|
| L1 | `List(key:)` stays opt-in | decided | Opt-in. |
| L2 | A dirty flag (`twinui::Rows<T>`) so untouched lists cost nothing | decided | Wait for real-phone numbers. |
| L3 | Paging (`List(source:)`) as a later, separate feature | decided | Later, separate feature. |
| L4 | Real-phone measurements before tuning | decided | No phone available; emulator numbers only. |

## Lifecycle, escape hatch, giant screens (spike-lifecycle)

| # | Decision | Status | Answer |
|---|---|---|---|
| C1 | Replace `on_appear`/`on_leave` with `on_enter`/`on_exit`, `on_start`/`on_stop`, `on_resume`/`on_pause` (old names become errors) | decided | Adopt now. |
| C2 | The `Native("Name", …)` escape hatch, and "the app holds only Rust" becoming "unless it opts in" | decided | Ship, opt-in; documented in opinions.md as the one sanctioned exit. |
| C3 | The escape hatch's next steps: native dependencies, callbacks with values, children | decided | When an app needs them; native dependencies first. |
| C4 | Split threshold (40 lines), and splitting list rows too | decided | Adopt splitting now; tune the threshold later. |
| C5 | Pushed events (`on_opened(callback)`) instead of polling on resume | decided | Yes, with the async work. |

## Maintainer story (spike-maintainer)

| # | Decision | Status | Answer |
|---|---|---|---|
| M1 | Is twinui meant for teams that don't maintain it? | decided | Yes: twinui serves separate consumers. Releases, semver, changelog, CI. |
| M2 | Mac for CI: hosted runners (~$50–60/month) or a Mac mini (~$500 once) | decided | The owner's Mac, when available. Android first until it's at 100%, then iOS. |
| M3 | Move examples/nijii out of the workspace | decided | Yes: nijii leaves the workspace. Then out of the repository (2026-11-07): nijii is in its own (JacobBanghart/BackToSafety-twinui, branch `twinui-app`, `twinui/`), on twinui from git, and twinui is the framework only (M1). |
| M4 | Report UniFFI's keyword-in-C-header bug | decided | Skip; keep the workaround and the generate-time check. |
| M5 | A declarative attribute table in the checker | decided | Yes, with the shared modifiers (D9). |
| M6 | twinui.toml overrides for targetSdk, extra Gradle deps | decided | Not now. |
| M7 | Renovate/Dependabot on the CLI's pinned versions | decided | Not now. |

## Landing

| # | Decision | Status | Answer |
|---|---|---|---|
| X1 | Land editor support, lifecycle and splitting as a second PR after #1 | decided | Fold into PR #1 (push to nijii-port). |

## What's built

As of 2026-11-06, on the `nijii-port` branch, proven on Android. On iOS every example builds and
runs on the simulator, and what can be proven without a tap has been; taps and nijii's flows can't
run yet (M2, docs/comparisons/nijii/ios.md). nijii, which proved them, has been in its own
repository since 2026-11-07 (M3); what's below about it is about that app. The decisions above are
built, except:

- **D9 differs:** elements take the attributes in the table for what they have, not all of them.
  Button and Toggle are native, so they take size, margin and opacity; Spacer takes `size` and `id`;
  `frame:` is on eight elements. `docs/reference/elements.md` lists each.
- **D9d differs:** `Row(justify: center)` and `Text(align: center)` still fill unless they say
  `fill: false`, and what has no size of its own takes the space. Nothing else fills by itself.
- **D12 differs:** seven of nijii's centered buttons stay `Row(justify: center) { Text }` rather than
  a flattened leaf. `Text(align: center)` rounds differently, 1 px off, and pixel parity (D11c)
  outranked flatter code.
- **D13g, D13h:** `_zero` plurals and translated iOS permission prompts wait for keys in
  nijii's catalog, which nijii-rust keeps (D13b). The app's name is in the catalog.
- **L2, L3, C3, M6, M7:** later or not now, as decided.
- **Not asked for, from the first iOS run:** no screen shows a system navigation bar: each draws its
  own header, on both platforms, and the edge swipe stays. A screen with no back button of its own
  has only that swipe on iOS.
- **Beyond C4:** what the 40-line rule leaves too big for ART to compile (a long run of small
  elements: the gallery's Scroll, past ART's real limit of 10,000 code units) is cut into runs
  by an estimate of its dex size made from the tree, in Compose only (`lower::PART_BUDGET`;
  docs/spikes/lifecycle-and-codegen.md, "Since").
- **Inputs (2026-11-08):** Picker, Segmented, Slider and DatePicker. A day and a time of day are
  twinui's own `twinui::Date` and `twinui::Time` (days since 1970-01-01, minutes since midnight
  underneath), not a date crate's: they cross to Kotlin and Swift as one number each, the
  platforms' own java.time and Foundation apply time zones from the OS's tz data (nothing bundled
  in the app), and the `time` crate can't find the local offset in a threaded process. A moment
  is an `i64` of ms since the epoch, as `twinui_notifications` already takes it, picked in
  `zone: local` or `zone: utc`. A Picker binds the chosen option's index (`u32`), so options can
  be translated words.
- **Not asked for:** the Rust client holds pins too (N1 said the platform client), and
  `[platform] dynamic_color` is an opt-in beyond D11e.
- **Beyond the hand-written app:** nijii runs an ongoing foreground service with a search, which
  the hand-written app doesn't. From Android 14 exact alarms are off until the user allows them,
  so it's what keeps alerts on time with the phone locked. twinui can send the user to allow them
  (`open_exact_alarm_settings`), and an alert already set turns exact when they do. nijii asks in
  Settings and once on Home (how to check it on a release build: docs/building-nijii.md as of
  f247720, "Exact alarms"); the owner made a one-off
  exception to D13b to add those words to nijii-rust's catalog.
