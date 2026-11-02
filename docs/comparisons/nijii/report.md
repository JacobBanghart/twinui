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
| Home (live countdown when a search is on, profile photo) | `home.rs` 248 | 322 / 232 |
| Onboarding: Welcome, Name, Photo, Appearance, Contact, Complete | `onboarding.rs` 552 | 871 / 439 |
| Contacts: list, form, import from the address book, call, delete | `contacts.rs` 430 | 500 / 406 |
| Emergency: countdown, checklist, wearing, alerts on screen and while away, four modals, outcomes | `emergency.rs` 605 | 871 / 659 |
| Readout (911 script, copy, identity, medical, contacts) | `readout.rs` 425 | 491 / 374 |
| Profile: four sections, 23 fields, hand, mobility, photo, unsaved-changes guard | `profile.rs` 630 | 476 / 447 |
| Places: list, form, categories, risk, detail sheet, maps | `destinations.rs` 591 | 587 / 498 |
| Settings: theme, delete account, device ID, developer mode, language | `settings.rs` 225 | 262 / 212 |
| Shared components; startup, store, alerts adapter | `components.rs` 216, `lib.rs` 201 | `ui/` 1,063 + `core/` 384 / `UI/` 1,242 + `Core/` 274 |

## Lines of code

| | lines | non-blank, non-comment |
|---|---|---|
| rust-port Android UI (Kotlin, `android/app/src/main`) | 6,239 | 5,545 |
| rust-port iOS UI (Swift, `ios/BackToSafety`) | 5,046 | 4,420 |
| **rust-port, both UIs** | **11,285** | **9,965** |
| **twinui app (Rust, `examples/nijii/src`)** | **4,123** | **3,670** |
| twinui app config (`theme.toml`, `twinui.toml`, `build.rs`, `Cargo.toml`) | 204 | |

One twinui app is 37% of rust-port's two UIs, and smaller than either one of them. Both count
only the app: the shared core, generated code, and on twinui's side the framework are left
out. The port added about 2,300 lines of general-purpose framework to `crates/`. That covers
elements, text-field styling, modals, bound icons and photos, screen hooks, dialogs, the
clipboard, links, the contacts and photos capabilities, and the CLI's Info.plist and library
handling. Any app gets these.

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
what lands in the database and on other screens. Not run: `maestro/upgrade/` (installs from
the RN and KMP apps first) and `maestro/gestures/`.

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

What the numbers are made of:

- **Light and dark, 1.3–10%**: mostly text rendering and vertical rhythm. nijii's hand-written
  Compose imitates React Native on purpose (unhinted glyph advances, line heights and borders
  rounded to whole pixels). twinui generates Compose's defaults. Headers differ by a few dp:
  twinui keeps Android's 48 dp minimum touch target where nijii turns it off (listed in
  `examples/nijii/ui-states/accepted`). Readout's script toggle and copy buttons are 11–14 dp
  apart for that reason.
- **Large text, up to 25%**: at font scale 1.3, twinui's line heights grow with the text, and
  nijii's grow less. Each paragraph is a little taller in twinui, and the offsets add up down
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

The contacts form and the emergency screens aren't in the diff. A state replays taps from Home
on top of the seeded data. The empty and extreme datasets have no contact to reach the form
through. An emergency changes the data for every state after it. Their behavior is covered by
the contacts and five emergency flows above.

## Release size (Android, arm64-v8a)

| | Rust library | dex | resources | assets | ≈ download (arm64 split) |
|---|---|---|---|---|---|
| rust-port (core: `opt-level = "z"`, fat LTO, 1 codegen unit) | 1.70 MB (`libnijii_core.so`) | 1.61 MB | 1.43 MB | 0.47 MB | **5.48 MB** |
| twinui, the same release profile | 2.79 MB (`libnijii.so`: core, screens, runtime) | 1.55 MB | 0.63 MB | 0.01 MB | **5.21 MB** |
| twinui, the workspace's default profile (thin LTO, opt-level 3) | 4.22 MB | 1.55 MB | 0.63 MB | 0.01 MB | 6.64 MB |

The screens' logic is in the Rust library (+1.1 MB over the core alone). The Compose code the
generator writes is about the size of the hand-written Compose (dex −0.06 MB). rust-port
carries more resources: its icon font, logo variants and baseline profiles. Whole APKs:
rust-port 11.1 MB with 4 ABIs; twinui 8.6 MB with 2 ABIs (arm64-v8a, x86_64), same profile.

The comparison found a fix: cargo-ndk was also copying nijii-core's own cdylib into the APK,
2.3 MB per ABI that nothing used. The CLI now ships only the app's library and points every
dependency's UniFFI bindings at it (`uniffi.component.<name>.libraryOverride`).

## Gaps

- **iOS: never compiled** (the Mac was offline). The Swift is generated and was reviewed by
  reading, not by building.
- **Analytics**: nijii-core's analytics sink (PostHog in nijii's apps) isn't wired. There's no
  PostHog capability yet, so nothing is sent.
- The calendar date picker (Profile's date of birth can be typed only).
- Applying the theme choice app-wide: it's saved, but the app follows the system.
- Android's photo and contact pickers (each covered by a passing flow) lose their answer if
  the activity is recreated while one is open (a rotation in the camera app), because they
  register outside composition.
- iOS: an alert to several contacts goes through an `sms:` URL. nijii uses
  MFMessageComposeViewController, which takes a list of recipients.
- Visual: the dashed photo circle, vibration for in-app alerts, the active button's sweep
  fill, locale date formats (twinui shows US formats), hiding the Welcome scroll hint after a
  scroll.
- Not run: nijii's upgrade tests (installing over the RN and KMP apps) and gesture flows.
