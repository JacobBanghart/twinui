# nijii, all of it: twinui vs the hand-written rust-port app (2026-11-02)

**twinui:** `examples/nijii` on branch `nijii-port`. Every screen is a `screen!`, on nijii's own
Rust core (`nijii-rust/core`, a path dependency), with nijii's app id, database file and
translations. The app crate has no Kotlin or Swift.
**Reference:** nijii's hand-written app on that same core: `nijii-rust` (rust-port worktree,
`c4ae5d0`). It has a Jetpack Compose UI and a SwiftUI UI, over UniFFI adapters.

Android only. The iOS side is generated but has never been compiled, because the Mac was
offline for this whole port (PLAN item 0).

## What's ported

| Screen | twinui source | rust-port Kotlin / Swift (lines) |
|---|---|---|
| Home (live countdown when a search is on, profile photo) | `home.rs` 274 | 322 / 232 |
| Onboarding: Welcome, Name, Photo, Appearance, Contact, Complete | `onboarding.rs` 579 | 871 / 439 |
| Contacts: list (drag to reorder), form, import from the address book, call, delete | `contacts.rs` 461 | 500 / 406 |
| Emergency: countdown, checklist, wearing, alerts on screen and while away, four modals, outcomes | `emergency.rs` 640 | 871 / 659 |
| Readout (911 script, copy, identity, medical, contacts) | `readout.rs` 434 | 491 / 374 |
| Profile: four sections, 23 fields, date picker, hand, mobility, photo, unsaved-changes guard | `profile.rs` 571 | 476 / 447 |
| Places: list (drag to reorder), form, categories, risk, detail sheet, maps | `destinations.rs` 626 | 587 / 498 |
| Settings: theme (applied app-wide), delete account, device ID, developer mode, language | `settings.rs` 231 | 262 / 212 |
| Analytics: PostHog, every event and screen view nijii sends | `analytics.rs` 149 | `core/Analytics.kt`, `PostHogSetup.swift`, the calls in each screen |
| Shared components; startup, store, alerts adapter | `components.rs` 213, `lib.rs` 228 | `ui/` 1,063 + `core/` 384 / `UI/` 1,242 + `Core/` 274 |

## Lines of code

| | lines | non-blank, non-comment |
|---|---|---|
| rust-port Android UI (Kotlin, `android/app/src/main`) | 6,239 | 5,545 |
| rust-port iOS UI (Swift, `ios/BackToSafety`) | 5,046 | 4,420 |
| **rust-port, both UIs** | **11,285** | **9,965** |
| **twinui app (Rust, `examples/nijii/src`, tests left out)** | **4,417** | **3,898** |
| twinui app config (`theme.toml`, `twinui.toml`, `build.rs`, `Cargo.toml`) | 218 | |

One twinui app is 39% of rust-port's two UIs, and smaller than either one. Both count only the
app: the shared core, generated code, and twinui's framework are left out. The framework grew
by about 4,400 lines in `crates/` over the port (elements, modals, photos, contacts,
analytics, reorder, dialogs, haptics, choice and form bindings, the CLI's Info.plist, library
and Swift package handling); any app gets them.

What the app's lines are:

- **Layout, about 1,800 lines** (`screen!` views and components), 190 of them `Spacer`s that
  copy nijii's exact rhythm.
- **nijii's own behavior, about 1,000:** the emergency's countdown, steps, alerts and
  outcomes; import with its duplicate check; the 911 script; validation; mobility parsing;
  photos; analytics calls.
- **Plumbing, absorbed since:** each choice's getter and setter pair (`fn role_family(&self)
  -> bool`, `fn choose_family`) is now `chosen: role == "family"` / `tap: set(role,
  "family")` in the view, the DSL writing the methods; and a form is a record the state holds
  (`form: ContactForm`, bound as `form.name`), its dirty check `self.form == self.opened_as`
  in place of a hand-built `snapshot()` string. That took 24 lines, not the 250 estimated:
  the comparisons moved into the views rather than going away, and each form record needs
  its declaration. Copying a form to and from nijii-core's store rows (optional fields) is
  still written out. The generated Kotlin and Swift draw the same UI with the same 356 test
  IDs (methods renamed: `roleFamily` → `formRoleIsFamily`).
- No JNI or Swift glue: the app crate holds none.

Absorbed earlier in this round: optional component parameters (`param?`, an attribute left
out when not passed) and a theme `[field]` look for text fields. Profile went from 630 to 571
lines with the date picker added; the generated Kotlin and Swift were byte-identical before
and after. The visual gaps closed below added about 35 lines back.

## nijii's own Maestro flows, unchanged

`scripts/nijii-flows`: each flow on a fresh emulator (Android 16, Pixel 7 AVD), run from
`nijii-rust/maestro/flows` exactly as nijii runs them against its own app.

| flow | result |
|---|---|
| alerts-and-calls | pass |
| contacts-import | pass |
| contacts | pass |
| destinations | pass |
| emergency-catchup | pass |
| emergency-countdown | pass |
| emergency-outcomes | pass |
| emergency-resume | pass |
| onboarding | pass |
| profile-photo | pass |
| profile | pass |
| readout | pass |
| settings-dev-mode | pass |
| settings | pass |

**14 of 14.** The flows drive the real UI: system pickers (contacts, photo, cropper),
notifications, the clock test seam over `backtosafety://` links, and cold restarts. They check
what lands in the database and on other screens. The final build passes all 14.

Also unchanged from nijii's harness:

- **Upgrades** (`maestro/upgrade/upgrade.sh`): the twinui app installed over nijii's KMP app
  (`nijii-app` 9fb6bff) and over the rust-port app, each after `fill.yaml`: data, device ID,
  theme and the running emergency survive. And `restore` of the committed fixture: it reads
  back, and opening it runs the schema migration (v1 to v2, `data_migrated`).
- **Gestures** (`maestro/gestures/reorder.sh`): drag to reorder contacts and places, kept
  across a restart. 3 of 4 runs passed; the one miss was the first drag after a fresh install
  of the debug build, not seen again. Two drags in a row work too.

## Analytics

nijii-core defines the events; the screens send them. twinui-posthog drives PostHog's own
Android and iOS SDKs with nijii's options (lifecycle events, session replay with masking, crash
reports), the key from `POSTHOG_KEY` at build time; without one nothing is sent.

- `tests/analytics_parity.rs`, nijii's AnalyticsParityTest for this app: every event in
  `spec/analytics-events.json` is sent (by the app or by nijii-core), nothing else is, and the
  same two named screens are reported.
- On the device: debug builds log each event to logcat, and `scripts/nijii-flows` keeps each
  flow's log. Across the 14 flows, an extra flow for copy, calls, maps, the camera and the
  language, and the upgrade fixture, every spec event fired except the two failure events
  (`dial_failed`, `save_failed`) and `notifications_permission`, which release builds send
  (the prompt and its recorded answer were checked on a release build). The onboarding flow's
  sequence matches the Kotlin app's call sites one for one: route screen views, each step
  viewed and completed or skipped, `onboarding_completed`, the named `home` view, `app_ready`.

## Visual diff: every state, mode and dataset

`scripts/ui-diff nijii` with `EXAMPLE=examples/nijii NIJII=~/github/nijii-rust`. It
captures both apps on one emulator, in light, dark and large text (font scale 1.3), with the
same data seeded into each. The datasets are `empty`, `typical`, `extreme` (long text, many
rows) and `special` (accents, RTL, emoji). Onboarding is captured on a first launch
(`_fresh`). That's 90 pairs: pixels changed (status and navigation bars excluded), and the
worst test-ID bounds difference in dp.

| screen | light | dark | large text | worst bounds Δ (dp), light / large text |
|---|---|---|---|---|
| home | 2.9–8.6% | 2.3–8.0% | 10.5–18.5% | 1.9 / 26.7* |
| contacts (list) | 1.4–9.6% | 1.3–8.4% | 5.4–25.1% | 2.3 / 40.4* |
| places | 5.9–10.8% | 5.6–9.5% | 8.2–16.0% | 23.2* / 37.7* |
| profile | 9.1–10.2% | 6.4–7.5% | 9.2–10.2% | †  |
| readout | 8.3–13.6% | 8.2–13.9% | 11.9–19.0% | 14.5 / 19.4 |
| settings | 5.4% | 4.1% | 16.3% | 5.3 / 47.6 |
| onboarding: welcome | 3.3% | 4.2% | 7.7% | 0.0 / 7.2 |
| onboarding: name | 1.5% | 1.5% | 6.4% | 0.0 / 19.4 |
| onboarding: photo | 1.7% | 1.6% | 7.3% | 0.0 / 19.5 |
| onboarding: appearance | 1.8% | 1.7% | 7.5% | 0.8 / 24.0 |
| onboarding: contact | 3.8% | 3.7% | 13.0% | 0.8 / 27.8 |
| onboarding: complete | 3.7% | 3.7% | 7.9% | 0.0 / 2.3 |

\* A row at the bottom edge is on screen in one app and just off it in the other.
† Profile's date-of-birth calendar button is a gap in twinui, so that ID is in nijii only.
Excluding it, Profile's worst offset is 11.4 dp (the photo buttons, under a header 8 dp
shorter).

What the numbers are made of. The reference is nijii's Kotlin app, and it stays the reference;
but that app was written to match the React Native app's pixels, so part of the difference is
its imitation of RN, which twinui doesn't copy (twinui generates Compose's and SwiftUI's
defaults). Those differences are accepted, not targets:

- **Light and dark, 1.3–10%**: mostly text rendering and vertical rhythm. nijii's hand-written
  Compose imitates React Native on purpose (unhinted glyph advances, line heights and borders
  rounded to whole pixels). twinui generates Compose's defaults. Headers differ by a few dp:
  twinui keeps Android's 48 dp minimum touch target where nijii turns it off (listed in
  `examples/nijii/ui-states/accepted`). Readout's script toggle and copy buttons are 11–14 dp
  apart for that reason.
- **Large text, up to 25%**: at font scale 1.3, twinui's line heights grow with the text (as
  Compose and Android's TextView scale an sp line height, keeping its ratio to the font size),
  and nijii's grow less (RN converts each size on its own). Each paragraph is a little taller in twinui, and the offsets add up down
  the screen (Settings' version row is 47.6 dp lower).
- **The datasets** move the numbers inside each row (more text, more difference). The
  `extreme` and `special` captures above show long text wrapping and non-Latin text in both
  apps alike.

![Readout, light, typical](images/light-readout@typical.webp)
![Home, light, typical](images/light-home@typical.webp)
![Profile, light, typical](images/light-profile@typical.webp)
![Places, light, typical](images/light-places@typical.webp)
![Contacts, light, special characters](images/light-contacts-list@special.webp)
![Home, dark, extreme data](images/dark-home@extreme.webp)
![Settings, large text](images/large-text-settings@typical.webp)
![Onboarding name, first launch](images/light-onboarding-name@_fresh.webp)

The contacts form and the emergency screens, added after review (the same modes and datasets;
the numbers are the same in every dataset):

| screen | light | dark | large text | worst bounds Δ (dp), light / large text |
|---|---|---|---|---|
| contacts form | 8.4% | 8.4% | 13.6% | 13.0 / 38.4 |
| emergency | 9.2% | 8.2% | 21.0% | 13.8 / 37.8 |
| emergency, timer expired | 9.2% | 8.1% | 24.5% | 13.8 / 37.8 |
| emergency, leave dialog | 7.6% | 6.6% | 16.7% | 5.0 / 5.0 |

The capture got `a|b` IDs (the form's Add button differs when the list is empty), `link` steps
(the clock test seam: each emergency starts at a frozen time) and `reseed` (a state that
changes the data starts from the dataset and puts it back). Their first run found real
differences, fixed in twinui: dialogs dimmed by the platform's default instead of nijii's
overlay (40% black in light, 60% in dark) and wider than its 340 dp card (the leave dialog was
57% changed); the step rows' numbers centered where nijii's sit at the top; the wearing field
80 tall instead of 64. `Modal` has `scrim:`, `max_width:` and `padding:` now, `Row` has
`align: top`, and a text area takes its minimum from `height:`. One behavior differs still:
twinui's dialog closes on a tap outside it, nijii's ignores the tap.

## Release size (Android, arm64-v8a)

| | Rust library | dex | resources | assets | ≈ download (arm64 split) |
|---|---|---|---|---|---|
| rust-port (core: `opt-level = "z"`, fat LTO, 1 codegen unit) | 1.70 MB (`libnijii_core.so`) | 1.61 MB | 1.43 MB | 0.47 MB | **5.48 MB** |
| twinui, the same release profile | 3.04 MB (`libnijii.so`: core, screens, runtime) | 1.86 MB | 0.72 MB | 0.01 MB | **5.81 MB** |
| twinui, the same profile, before the review follow-ups (no PostHog, haptics, appearance…) | 2.79 MB | 1.55 MB | 0.63 MB | 0.01 MB | 5.21 MB |
| twinui, the workspace's default profile (thin LTO, opt-level 3), before the follow-ups | 4.22 MB | 1.55 MB | 0.63 MB | 0.01 MB | 6.64 MB |

The screens' logic is in the Rust library (+1.3 MB over the core alone). The follow-ups cost
0.6 MB: the PostHog Android SDK and the new runtime pieces in the dex (+0.31 MB), haptics,
appearance, dialogs and the rest in the library (+0.25 MB). twinui is now 0.33 MB larger than
rust-port, which ships the same PostHog SDK; its dex is 0.25 MB larger (rust-port's is
1.61 MB). rust-port
carries more resources: its icon font, logo variants and baseline profiles. Whole APKs:
rust-port 11.1 MB with 4 ABIs; twinui 8.6 MB with 2 ABIs (arm64-v8a, x86_64), same profile.

The comparison found a fix: cargo-ndk was also copying nijii-core's own cdylib into the APK,
2.3 MB per ABI that nothing used. The CLI now ships only the app's library and points every
dependency's UniFFI bindings at it (`uniffi.component.<name>.libraryOverride`).

## Emulator memory

The emulators on the devbox kept growing until the memory watchdog stopped them at 12 GB.
That's the emulator, not the app. The box has no GPU, so the emulator renders on the CPU
(Mesa's lavapipe through gfxstream) and its allocator keeps what it frees.
`TCMALLOC_AGGRESSIVE_DECOMMIT=true` slows the growth; it doesn't stop it.

Measured with `scripts/emulator-memory`: a fresh emulator for each run, the same six of
nijii's flows, and a sample every 5 seconds of the emulator's resident memory and the app's
own (`dumpsys meminfo`, total PSS). Release builds of both apps.

| run | flows | emulator, peak | the app (PSS) | frames drawn in 60 s idle on Home |
|---|---|---|---|---|
| twinui, tcmalloc decommit on | 6 of 6 | 9.8 GB | 35 MB | 0 |
| hand-written, tcmalloc decommit on | 6 of 6 | 10.2 GB | 31 MB | 0 |
| twinui, without it | 6 of 6 | 11.3 GB | 34 MB | 0 |
| hand-written, without it | stopped | 12.5 GB 11 s after its install | — | — |

Both apps leave the emulator about the same size, both draw nothing when idle, and the apps
themselves use 31 to 35 MB. The emulator grew while nothing was drawn (6.7 to 8.5 GB in a
minute in an earlier run), and the growth varies a lot from boot to boot; on 2026-10-11 a
rust-port run's emulator reached 31 GB. Phones don't do this: it's the CPU rendering here.

## Closed after review

- **Analytics:** above.
- **Date picker:** `twinui::dialog::date` (Android's DatePickerDialog; a wheel UIDatePicker in a
  sheet on iOS), from Profile's calendar button, up to today.
- **The theme, app-wide:** `twinui::appearance` (Android 12+'s app night mode, and the
  configuration's night bits under `TwinTheme`; iOS's `overrideUserInterfaceStyle`). Dark
  covers the whole app and the status bar with the system light, and survives a restart.
- **Pickers when the activity is recreated:** the photo and contact pickers (and the
  notification prompt) are `TwinResult`s, registered under the same key in every activity as
  it's created, so an answer that comes back for the old activity reaches the new one. Proof:
  rotating while the cropper is open lost the photo before and keeps it now (from a fresh app,
  both ways). Process death still loses it: Rust's waiting answer goes with the process.
- **iOS group texts:** `twinui_links::compose_text` uses MFMessageComposeViewController and
  reports sent, cancelled or failed (Android hands off to the messages app); nijii's
  `emergency_sms_result` goes with it.
- **Drag to reorder:** `for row, index in rows, reorder: moved { … }`, in contacts and places.
- **Notifications permission** (found by the analytics check): the port never asked, so on
  Android 13+ the countdown's alerts had no permission. It asks once on Home after onboarding,
  outside test builds, as nijii does, and the answer goes to nijii-core.
- **Upgrade and gesture tests:** run, above.
- **The visual gaps:** the empty photo circles' dashed border (`Card(border_style: dashed)`);
  the countdown's alerts vibrate (twinui-haptics: a new search, opening an expired one, each
  alert on the screen or caught up); Home's active button sweeps with the idle red as the
  window runs out (`Card(progress:)`); dates in the phone's locale
  (`twinui::platform::format_date`, ICU skeletons, as nijii's); Welcome's scroll hint goes once
  the content scrolls (`Scroll(scrolled:)`). Checked on the emulator: the circles and the
  sweep in the visual diff (new state `home-active`: 7:30 left, half the button the lighter
  red, as nijii's); the vibrator's log shows a double click at the start and at the 5-minute
  warning and 500-200-500 ms at time up; "last seen" reads `02/11/2026, 09:00:00` in en-GB
  and `11/2/2026, 9:00:00 AM` in en-US; the hint goes after a small scroll and comes back at
  the top.
- **The in-app countdown alerts never fired** (found checking the vibration): `on_appear` runs
  on every resume (a link, the notification shade), and Emergency re-read the countdown
  there, leaving `tick` nothing to cross; the 5-minute and time-up alerts, their vibration and
  `countdown_alert` didn't happen, in the flows either (the clock links resume the activity).
  It re-reads now only for a new search or after the screen was left, as nijii's `ON_START`;
  `a_resume_keeps_the_marks_for_the_tick` fails without it. Only the port had this.
- **A tap outside an emergency dialog** closed it; nijii's ignores it. `Modal(dismiss_outside:
  false)`: the scrim takes the tap and does nothing; back still dismisses.
- **Profile's date of birth** sat centered in its box (`align: center` on the row); it's
  left-aligned with the calendar at the end, as nijii's.

## Found in the hand-written app

- [BackToSafety#3](https://github.com/JacobBanghart/BackToSafety/issues/3): a photo taken with
  the camera is lost if Android kills the app while the camera is open (`cameraTarget` is a
  plain `remember`; the KMP app on main uses `rememberSaveable`). Reproduced on the emulator,
  with a control run.

## Gaps

- **iOS: never compiled** (the Mac was offline for the whole port). The Swift is generated and
  was reviewed by reading, not by building. That includes this round's: the message sheet,
  the date sheet, the appearance override, reorder, PostHog through a Swift package, and the
  visual gaps' (the dashed border, the sweep, `twinScrolled`, twinui-haptics, the date
  formatter).
- Copying a form to and from nijii-core's store rows is still written out (above).
