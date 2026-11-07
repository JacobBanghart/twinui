# Building examples/nijii

examples/nijii is nijii (Back to Safety) on twinui: every screen a `screen!` on nijii's own Rust
core. That core is private, so nijii is **its own Cargo workspace**, outside twinui's:
`cargo test --workspace`, CI and a fresh clone of twinui build without it. It depends on twinui's
crates by path (`../../crates/…`), as an app in this repository, and on nijii's rust-port branch:

| From nijii-rust | Used by |
|---|---|
| `core/` (`nijii-core`: the store, rules, emergency logic) | `[dependencies]` in examples/nijii/Cargo.toml |
| `i18n/locales/` (the translations, compiled in) | examples/nijii/twinui.toml `[i18n]` |
| `spec/` (the analytics events) | examples/nijii/tests/analytics_parity.rs |
| `maestro/flows/` (its 14 UI flows) | scripts/nijii-flows |

## Setup

Check out the rust-port branch as `nijii-rust` beside the twinui checkout (read only: nothing
here writes to it):

```sh
cd ~/github                     # the directory twinui is in
git clone -b rust-port https://github.com/JacobBanghart/BackToSafety.git nijii-rust
```

Then, from the twinui checkout:

```sh
scripts/nijii-check             # nijii's tests, twinui doctor, generate android and ios
BUILD=1 scripts/nijii-check     # …and the Android build (x86_64)
cargo run -p twinui-cli -- build android --app examples/nijii --abis x86_64
cargo run -p twinui-cli -- run android --app examples/nijii --abis x86_64 --serial emulator-5580
PORT=5580 scripts/nijii-flows   # nijii's 14 Maestro flows, each on a fresh emulator
EXAMPLE=examples/nijii NIJII=$HOME/github/nijii-rust scripts/ui-diff nijii home
```

Without nijii-rust, `scripts/nijii-check` prints that it skipped and exits 0 (`STRICT=1` makes
it fail), and `scripts/swift-check-linux` leaves nijii out.

## What's where

- **Target directory:** `examples/nijii/target/`, not twinui's `target/`. The generated
  projects are in `examples/nijii/target/twinui/nijii/{android,ios}`, the debug APK in
  `…/android/app/build/outputs/apk/debug/app-debug.apk`. The CLI finds it through cargo metadata,
  so `--app examples/nijii` works from the twinui checkout as for any example.
- **Cargo.lock:** `examples/nijii/Cargo.lock`, its own. Keep it on the versions twinui's lock has:
  when twinui's lock moves a crate both use, `cargo update --manifest-path
  examples/nijii/Cargo.toml -p <crate> --precise <version>`. scripts/nijii-check lists the
  differences and fails on UniFFI's, which nijii-core and twinui must share.
- **Goldens:** nijii's generated Compose, SwiftUI and tokens are held by twinui's workspace tests
  (`crates/twinui-dsl/tests/examples.rs`, and `emit.rs`'s splitting test), which read only its
  screens' source and theme.toml, so they run without nijii-rust. Its catalog is checked when
  nijii-rust is beside the checkout; without it, the tests read the screens without checking keys.
- **SQLite:** examples/nijii/.cargo/config.toml trims SQLite the way nijii-core's own config does
  (cargo reads it from the directory the CLI runs cargo in: the app's).

## Exact alarms

From Android 14 exact alarms start off, so nijii asks, in two places. Settings has a card
(`settings-allow-alarms`) while `twinui_notifications::exact_alarms()` is `Some(false)`, re-read on
each resume, so coming back from the system's page is enough. Home has a one-time dialog
(`home-alarms-allow`, `home-alarms-not-now`), remembered in the `exact_alarms_asked` setting after
either answer; a tap outside and Back answer it too, so it's one tap from the emergency button. It
waits for onboarding and for notifications to be allowed, and never shows during a search. Nor on
the Home that opening the app shows, resumed or not: only once Home is back from another screen in
the same process, so it can't take the first tap of someone opening the app to start a search.

Debuggable builds leave the dialog out, as they leave out the notifications prompt. Maestro's
`launchApp` grants notifications, and exact alarms are off on API 36, so it would sit over all 14
flows. Neither the flows nor `scripts/ui-diff` cover it, so check it on a release build
(`twinui build android --app examples/nijii --abis x86_64 --release`), turning the setting with
`adb shell cmd appops set --uid com.backtosafety.app SCHEDULE_EXACT_ALARM allow` (`default` takes it
back, and stops the process). With it at `default`, onboarded, notifications allowed and the dialog
unanswered (`pm clear` starts over): a cold start shows Home with no dialog, and back on Home from
Contacts or Settings it shows. The Settings card is in every build, and shows on those emulators.
