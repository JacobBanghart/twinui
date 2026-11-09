# Spike: the maintainer story (2026-11-03)

What it costs to keep twinui working, for the people who maintain twinui and for the people who
maintain an app on it. Each claimed downside was checked against the repository (71 commits,
one author), by building, and by compiling what could be compiled; the cheap mitigations are
implemented on this branch (`spike-maintainer`), the rest are ranked below.

Measured on this branch: every example (gallery, notes, and the two that were a production app's) builds with Gradle;
the Swift side was checked on Linux as far as Linux allows (below). The Mac
was unreachable again today (`ssh … true`: connection timed out).

## For twinui maintainers

### 1. Each element feature touches three or four languages

| | |
|---|---|
| **Verified?** | **Yes, refined.** 42 of 70 non-merge commits touch both the Kotlin side (kotlin.rs or runtime .kt) and the Swift side (swift.rs or runtime .swift). This round's attributes, from `git log --stat`: `Scroll(scrolled:)` 7 files / 131 lines (check.rs, kotlin.rs, swift.rs, emit.rs, errors.rs, a new runtime TwinScroll.swift, the app); `Card(border_style: dashed)` 8 files / 97 (+ runtime TwinDraw.kt); `Card(progress:)` 7 / 79; `Modal(dismiss_outside:)` 6 / 119; `Progress` 5 / 71. The Rust emitter (rust.rs) is rarely in it: 443 lines of churn in its whole history against 1,295 for kotlin.rs and 967 for swift.rs, since attributes are view-only. Churn over the history: checker 3,746, Kotlin emitter 1,295, Swift emitter 967, runtime Kotlin 1,641, runtime Swift 927, runtime Rust 2,208, CLI 1,246. So: three languages always (Rust checker, a Kotlin string template, a Swift string template), a fourth file (a runtime helper in Kotlin or Swift) when the platform lacks a one-liner. |
| **Cost per attribute** | 70–130 changed lines, 6–8 files; about half is the checker and its tests, 10–20 lines per platform. A new capability (twinui-haptics): 9 files, 195 lines, three languages plus manifest metadata. The hidden part is verification: the Android half is proven on an emulator; the Swift half was written by reading and never compiled (item 3). |
| **Impact** | **M.** Cheap per item, but every attribute is a promise on two platforms that only one has ever kept. And the checker has no table of attributes: they're `args.…(self, "name")` calls spread over a 2,235-line match, so docs drift (README's Card row lists 8 of Card's 24 attributes). |
| **Likelihood** | Certain: every gap an app hits becomes one (item 6). |
| **Mitigations** (value/cost) | 1. Coverage gallery + test that fails when an attribute isn't in it (**done**, 9343730): the cost of a new attribute now includes its compile coverage, automatically. 2. A declarative attribute table in the checker (name, type, default, per-element), from which the README table, the coverage test and error messages come: M cost, removes drift. 3. Keep runtime helpers (TwinDraw, TwinScroll) as the place platform logic goes, so emitters stay one-liners per platform. |
| **Next** | Do 2 when the DSL-ergonomics spike settles the attribute surface. |

### 2. Emitters build code with `format!`; errors surface in Gradle, or on a Mac

| | |
|---|---|
| **Verified?** | **Yes.** kotlin.rs has 186 `format!` calls, swift.rs 149; rust.rs uses `quote!` (36), so the Rust side is token-checked by rustc at the macro site but Kotlin and Swift are strings. Tests before this spike: tests/emit.rs, 10 tests (two Notes goldens, eight substring assertions, whose expected strings are themselves unverified Kotlin/Swift); tests/errors.rs, 33 checker errors. Compile coverage was whatever the examples happened to use: 103 of 121 element×attribute pairs, and no keyword-value coverage (e.g. `Column(align: start)`, `Scroll(align: center)` were never emitted), and only when someone ran Gradle by hand. |
| **Found today** | The first build of the gallery failed in Gradle: a screen action named `close` collides with the UniFFI Kotlin object's `AutoCloseable.close()` ("Conflicting overloads"); rustc and every test were happy. Now a checker error (d2a642f), with `destroy`, `to_string`, `hash_code`. |
| **Impact** | **H** for Swift (never compiled), **M** for Kotlin (compiled, but only by hand and only for constructs some example used). Parent context multiplies cases: the Kotlin emitter switches on `Parent::{Root, Column, Row, RowRigid, Wrap}` and on list/modal/stack nesting, and those combinations aren't enumerated anywhere. |
| **Likelihood** | High: one real failure in the first full-coverage build. |
| **Mitigations** | 1. **Done:** examples/gallery uses every element, attribute and keyword value (tests/coverage.rs enforces it); its Android build passes. 2. **Done:** goldens of every example's generated Kotlin, Swift and Tokens (tests/examples.rs, 48 files): an emitter change is a reviewed diff of what each real app gets. 3. **Done (not pushed):** CI building every example with Gradle on each PR. 4. Next: gallery sections that put each element in each parent (Row, List row, Modal, rigid Card, Stack) — a matrix generated from the attribute table of item 1. 5. Longer: emit through a small typed builder (an `Expr`/`Modifier` tree per platform) instead of strings; worth it only if the string bugs keep coming. |

### 3. The Swift side has never been compiled

| | |
|---|---|
| **Verified?** | **Yes**, and it was already broken. A production app port's iOS project: 7,709 lines of generated SwiftUI screens, 74 of App.swift, 891 of runtime and capability Swift (crates/*/ios), plus 25,886 of UniFFI bindings. On Linux (open-source swiftc 6.4.2 in docker) this spike found **two errors that would have failed the first Xcode build**: (a) UniFFI 0.32.2 writes a Swift keyword into the *C header*: twinui-links' `LinksPlatform.open` became a vtable field `` `open` ``, which clang rejects — every app with twinui-links (Notes, the app) fails (fixed: `open_url`, 30db9f1); (b) all crates' bindings compile into the one app module, so the app's screen record `MobilityOption` and its core crate's `MobilityOption` are "ambiguous for type lookup" — Kotlin keeps them in separate packages, so Android never noticed (fixed: renamed, and `twinui generate ios` now reports such clashes, 01f4936). |
| **What Linux can check** | `scripts/swift-check-linux` (6d7a019): `swiftc -parse` on all 104 Swift files (all pass), and a typecheck of each app's bindings and each screen's store and observer relay (the non-SwiftUI half of a screen: every model call, type, Equatable) in Swift 5 and Swift 6 language modes: all four apps pass now, including Swift 6 strict concurrency for the stores (61 `@MainActor`, 24 `@unchecked Sendable`, 15 `MainActor.assumeIsolated` in the generated and runtime code). |
| **What it can't** | Anything importing SwiftUI or UIKit: every view body, the runtime, the adapters. SwiftUI is closed source; it exists only as the iOS SDK's `.swiftinterface`/`.tbd` files. Pointing Linux swiftc at an SDK taken from Xcode.xip is technically possible (xtool-style toolchains do it), but the Xcode and Apple SDKs agreement restricts the SDK to Apple-branded machines, the download needs an Apple ID, and the interfaces track Apple's compiler builds — not a CI foundation. A stub SwiftUI for typechecking doesn't work either: the generated code leans on implicit member expressions (`.infinity`, `.leading`, `.uppercase`) and generic `some View` modifiers, which need SwiftUI's real signatures; a stub faithful enough to catch real errors re-implements SwiftUI's API surface and drifts from it. |
| **Risky constructs** (by reading) | Huge single `body` expressions: Profile's runs about 1,000 lines, nesting 14–15 deep (Contacts, Places, Emergency similar): type-checker time and "unable to type-check this expression in reasonable time" are a known SwiftUI failure for exactly this shape. iOS 17 APIs (`@Observable`, two-argument `onChange`) are fine at the 17.0 deployment target; lowering it would break them and reintroduce ViewBuilder's 10-child limit. `SWIFT_VERSION: "5.0"` keeps strict concurrency to warnings for now; Xcode's Swift 6 mode default for new projects will surface the `@unchecked Sendable` adapters that call UIKit from Rust's threads (11 `DispatchQueue.main.async` hops guard them by hand). Runtime semantics differ by platform (on_appear: Compose's resume vs SwiftUI's onAppear + scenePhase, "may run twice at launch"); none of the app's 14 Maestro flows has run on iOS. |
| **Impact** | **H.** Half the product's promise is unproven; two of the first two checks failed. |
| **Likelihood** | Certain that the first Mac build finds more (view bodies are 90% of the unchecked lines). |
| **Mitigations** | 1. **Done:** the Linux check, in CI. 2. **macOS runner in CI** (the `ios` job in .github/workflows/ci.yml: `twinui build ios` per example, xcodebuild for the simulator, no signing). GitHub's price is $0.062/min for macOS vs $0.006 for Linux (docs.github.com, Actions runner pricing); a cached run of three apps is roughly 30–40 min, about $2–2.50, so main pushes + weekly + `ios`-labeled PRs at ~25 runs/month is ~$50–60/month; every PR (~60/month) adds ~$130. 3. A used M1/M2 Mac mini (~$400–600 once) as a self-hosted runner: cheaper after ~10 months, always on (unlike the laptop that sleeps), and it can run the simulator and XCUITest/Maestro iOS flows, which hosted runners do slowly. 4. Emit each view body as several `@ViewBuilder` functions (one per Card/section) — also fixes item 7's Kotlin method size. |
| **Next** | Get the Mac reachable (or a mini/runner), run `twinui build ios` on all four examples, fix what it finds, then make the ios job required on main. |

### 4. Required skills: the ones twinui tells app authors they won't need

| | |
|---|---|
| **Verified?** | **Yes.** From the history, maintaining twinui took: proc macros and syn (the DSL, 5,202 lines), Compose internals (snapshot state, `LifecycleResumeEffect`/`LifecycleStartEffect`, lazy-list constraints, IME insets, edge to edge, testTagsAsResourceId inside dialog windows), SwiftUI (`@Observable`, NavigationStack bound to Rust, preference keys for scroll offset), UniFFI (foreign traits, `libraryOverride` for a dependency's cdylib, module maps, now its keyword-escaping bug), Gradle/AGP (manifest merger, placeholders, R8 keep rules for JNA), cargo-ndk, XcodeGen (Info.plist keys, Swift packages, entitlements), Android activity results across recreation (TwinResult), SELinux contexts for test seeding, and the Android emulator's memory behavior. 71 of 71 commits have one author. |
| **Impact** | **H** for a separate-consumer model (the app team can't help when twinui breaks); **L–M** when the same people own both. |
| **Likelihood** | Certain. |
| **Mitigations** | 1. Write down platform contracts per hook/element (what `on_appear` means on each platform, with a test on each) so the knowledge lives in tests, not in one head. 2. CI that fails in the language that broke (done for Kotlin; Swift pending the Mac). 3. A second maintainer who reads Swift. |

### 5. Platform churn lands on twinui

| | |
|---|---|
| **Verified?** | **Yes.** The CLI pins AGP 9.4.1, Gradle 9.8.0, Kotlin 2.4.20, Compose BOM 2026.09.00, activity-compose 1.13.0, lifecycle 2.9.4, core-ktx 1.18.0, JNA 5.17.0, compileSdk 37, targetSdk 36, material-icons 1.7.8 (frozen, outside the BOM), iOS 17.0, Swift 5 mode; the workspace pins UniFFI 0.32.2 and wgpu/naga 30. Cadence: UniFFI breaking 0.x minors 0.28 (2024-06), 0.29 (2025-02), 0.30 (2025-10), 0.31 (2026-01), 0.32 (2026-06) — 2–3 a year (crates.io); wgpu/naga majors 26–30 between 2025-07 and 2026-07 — 4 a year; Google Play's targetSdk deadline every August 31 (36 now, 37 from 2027-08-31); Xcode yearly; AGP/Gradle a major a year; Kotlin twice; the BOM monthly. About 10–15 upgrade events a year, each needing all examples regenerated and built on both platforms. An app can't bump any of these itself (twinui.toml has only `min-sdk`). And an app whose own core uses UniFFI (the app's core pinned 0.32.2) must move in lockstep with twinui. |
| **Impact** | **M.** Routine work, but blocking: a missed targetSdk deadline stops store updates for every app on twinui at once. |
| **Likelihood** | Certain, yearly. |
| **Mitigations** | 1. **Done:** `twinui doctor` prints the pins and the next Play deadline (cea1ae9); docs/upgrading.md lists what comes due when and the upgrade procedure. 2. CI (done) makes each bump one PR with a green/red answer per platform. 3. Renovate/Dependabot on the CLI's constants (they're plain strings; a regex manager works). 4. Let twinui.toml override targetSdk/compileSdk for emergencies. |

## For app maintainers

### 6. Any gap blocks on a framework change; generated code can't be patched

| | |
|---|---|
| **Verified?** | **Yes.** `twinui generate` rewrites `target/twinui/<app>/` every time: `write()` overwrites changed files, `mirror()` deletes files a capability no longer has, stale screens are removed, every file says "Do not edit"; there's no hook for app-owned Kotlin or Swift (by design: "the app crate holds only Rust"). This round's five visual gaps became four DSL attributes (`Card(border_style:)`, `Card(progress:)`, `Scroll(scrolled:)`, then `Modal(dismiss_outside:)`), one new crate (twinui-haptics) and one runtime API (`platform::format_date`). Also not app-controllable: Gradle dependencies, targetSdk, AGP version, Info.plist beyond capabilities' keys, Proguard rules. |
| **Impact** | **H** for a separate team (a release of someone else's framework per gap); **L** for the team that owns both (it's what this round did, ~1 hour each). |
| **Likelihood** | High: a production app's port added dozens of elements, attributes and capabilities (PLAN items 16–21). |
| **Mitigations** | 1. An escape hatch (a native view/composable an app provides by name) — being spiked separately (lifecycle/escape-hatch/codegen). 2. twinui.toml overrides for build settings (targetSdk, extra Gradle deps). 3. Treat the framework as part of the app's repo (vendored or a workspace path dependency) so a gap is an app PR. |

### 7. Debugging means reading the generated Kotlin and Swift anyway

| | |
|---|---|
| **Verified?** | **Yes, and it's a size limit too.** From a production app port's debug APK (dexdump): `EmergencyScreen` is 20,177 dex code units (the logcat "exceeds compiler instruction limit" figure exactly), and 8 of 13 screens are over 10,000, the size above which ART skips compiling a method; `ProfileScreen` is 40,286. In JVM bytecode (javap), `ProfileScreen` is 53,346 bytes: **81% of the JVM's 64 KB method limit**. A few more profile fields and the Kotlin compile fails with "Method too large", which the app author can't fix except by splitting the screen. The emitter writes each screen as one composable and one SwiftUI `body`. The lifecycle bug in 982179e (Emergency re-read its countdown in `on_appear`, which Compose runs on every resume, so the in-app alerts never fired, also in the flows) needed Compose's lifecycle semantics to diagnose; Swift's `on_appear` is defined differently and unverified. Crashes and logcat point into `target/twinui/…/*Screen.kt`. |
| **Impact** | **M–H.** Readable code (it is), but the abstraction leaks exactly where bugs are hardest: lifecycle, performance, platform limits. |
| **Likelihood** | High for any non-trivial app. |
| **Mitigations** | 1. Emitter splits bodies into child composables / `@ViewBuilder` functions per Card/section (also restores ART compilation and recomposition skipping): **highest-value emitter change**. 2. A test over the goldens that fails when a generated composable passes a size budget, until 1 is done. 3. Per-platform semantics doc + tests for each hook (`on_appear`, `on_leave`, `every_second`, `on_back`). 4. Source mapping: emit `// screen.rs:LINE` comments on each element. |

### 8. Upgrades: pinning, silent output changes

| | |
|---|---|
| **Verified?** | **Yes, and worse than claimed.** Nothing is published; examples use path dependencies; the workspace version has been 0.1.0 for all 71 commits; there's no changelog. The CLI carried its own copy of the emitters and nothing compared it with the app's proc macro: running one checkout's CLI on another's app mixed emitters silently (shown today with this branch's CLI on main's Notes). Generated output could change with only Notes' two goldens to show it. |
| **Impact** | **H** for separate consumers; **M** in one repo. |
| **Likelihood** | Certain at the first external app. |
| **Mitigations** | 1. **Done:** generate/build/run refuse a CLI whose twinui-dsl isn't the app's (version, or checkout path), `TWINUI_ALLOW_MISMATCH=1` to override; `twinui doctor` reports it (cea1ae9). 2. **Done:** goldens for every example's generated code (411b12b), the diff an upgrade brings. 3. Semver, publish the crates and the CLI together, a CHANGELOG with a "generated code" section per release. 4. Long term: put the CLI's emitters behind the app's dependency (the CLI runs the app's twinui-dsl, e.g. via a build-script-generated binary) so a mismatch can't exist. |

## Missing from the list

| Downside | Evidence | Impact | Mitigation |
|---|---|---|---|
| **UniFFI naming hazards cross languages** | Three in one day: a Kotlin `close` clash, a Swift keyword in a C header, two crates' types in one Swift module. Each passes rustc and fails in one platform's build. | M | The Linux Swift check and the CLI clash check (done); add a reserved-name list per language to the checker and to a capability lint. |
| **The public repo can't build without a private one** | The app's port was a workspace member with a path dependency on its private core crate: every `cargo` command in a fresh clone (and every CI job) needed that private repository beside it. | M | Move the app out of `members` (or into `default-members` exclusions / its own workspace); CI checks it out with a token meanwhile (done in the workflow). |
| **Docs drift from the checker** | README's element table lists 8 of Card's 24 attributes; attributes live only in check.rs code. | L–M | The attribute table of item 1, generating the README section. |
| **Platform semantics diverge silently** | `on_appear` = Compose resume vs SwiftUI onAppear + scenePhase (documented "may run twice at launch"); Modal = Dialog window vs overlay; all behavior proven on Android only. | M–H | Per-hook contract tests on both platforms (needs the Mac); Maestro flows on iOS. |
| **Verification depends on one heavy machine** | Proof is emulator runs (14 flows, ui-diff 90 pairs) on the devbox, which needs a memory watchdog (emulators to 12 GB+); none of it runs in CI. | M | Keep the build-level checks in CI (done); run a smoke Maestro flow on a CI emulator nightly. |

## Overall assessment

twinui is viable when **the same team owns the framework and the app**, in one repository or
with the framework vendored: a gap is then an hour's PR (this round shows it), the generated code
is readable, and the people who hit a Compose lifecycle bug can fix it in the emitter. It costs
them a standing ~10–15 upgrade events a year and Kotlin/Swift/UniFFI/Gradle/Xcode skills on the
team, which is the same knowledge a hand-written app needs, concentrated in fewer lines (a production app port:
4,417 lines of Rust against 11,285 of Kotlin and Swift).

It is **not yet viable for separate consumers** (a framework other teams depend on): every gap
blocks them on a release, they can't patch output, there's no versioning or changelog, platform
pins move under them, and half the platform promise (iOS) has never compiled. The minimum before
that: a Mac in CI with green iOS builds of every example, semver releases with a generated-code
changelog, an escape hatch, and split view bodies so apps can't hit method-size limits.

### Top 5 mitigations, in order

1. **A Mac in the loop** — hosted macOS runner (~$50–60/month as configured) or a used Mac mini
   runner (~$500 once): `twinui build ios` on every example, then iOS Maestro flows. The ios job
   is written; it needs the runner. Until then iOS is a claim.
2. **Turn on CI** (.github/workflows/ci.yml, committed, not pushed): cargo test with the goldens
   and coverage test, Gradle builds of all four examples, the Linux Swift check. Needs a token
   secret for the app's private repository, or the app out of the workspace.
3. **Split generated view bodies** into per-section composables / `@ViewBuilder` functions:
   ProfileScreen is at 81% of the JVM method limit, 8 of 13 screens skip ART compilation, and the
   same shape is the SwiftUI type-checker risk.
4. **A declarative attribute table in the checker** driving the README, the gallery coverage
   (extended to element × parent), and errors: makes item 1's per-attribute cost predictable.
5. **Release discipline**: semver, CLI and crates released together (the mismatch check is in),
   a CHANGELOG with generated-code diffs (the goldens are in), Renovate on the platform pins, and
   twinui.toml overrides for targetSdk.

## Implemented on this branch

| Commit | What |
|---|---|
| d2a642f | Checker error for methods named like UniFFI Kotlin's own (`close`, `destroy`, `to_string`, `hash_code`); found by the gallery's first Gradle build |
| 9343730 | `examples/gallery` (every element, attribute and keyword value) and `tests/coverage.rs` holding it to the checker |
| 30db9f1 | twinui-links: `open` → `open_url` (UniFFI put the Swift keyword into the C header; iOS couldn't build) |
| 01f4936 | `twinui generate ios` fails on two crates exporting one type name; the app's record renamed `MobilityChoice` |
| 6d7a019 | `scripts/swift-check-linux`: parse all Swift, typecheck bindings and stores, Swift 5 and 6 |
| 411b12b | Goldens for every example app's generated Compose, SwiftUI and Tokens |
| cea1ae9 | `twinui doctor`; generate/build/run refuse a CLI that isn't the app's twinui |
| cb979a9 | `.github/workflows/ci.yml`: rust, android ×4, swift-linux, ios ×3 (macOS) — actionlint-clean, never run |
| e1a5d2a | docs/upgrading.md; this report; README lists the gallery and `twinui doctor` |

## Open questions

- Hosted macOS minutes or a Mac mini runner? (Cost above; the mini also unlocks iOS Maestro.)
- Should the app's port leave the workspace so the repo builds without its private repository?
- Is "separate consumers" a goal? If not, items 6 and 8 drop to low and the escape hatch matters
  less than splitting view bodies.
- Report the C-header keyword escaping to UniFFI (a `with_foreign` trait method named like a
  Swift keyword produces an invalid header in 0.32.2)?
