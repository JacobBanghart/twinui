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

## Waiting on words

nijii doesn't ask for exact alarms yet. twinui can (`open_exact_alarm_settings`, and alerts already
set turn exact when they're allowed), but saying why takes words nijii's catalog doesn't have, the
catalog is nijii-rust's (D13b), and twinui has no way to add an app's own. `common:openSettings`
is the button; the rest needs these two keys, in `settings.json`:

```json
"sections": {
  "alerts": {
    "title": "Alerts on Time",
    "description": "During a search, the app warns you when 5 minutes are left and when it's time to call {{emergencyNumber}}. Android can delay those alerts unless you allow alarms and reminders for this app."
  }
}
```

Then, in examples/nijii/src/settings.rs, Settings gains the state, a card that shows only while
Android holds exact alarms back, and a re-read on each resume, so coming back from the system's
page is enough (nothing here asks during a search, and a search never waits on it):

```rust
exact_alarms_off: bool,                  // a field of Settings

fn check_exact_alarms(&mut self) {
    self.exact_alarms_off = twinui_notifications::exact_alarms() == Some(false);
}
fn allow_exact_alarms(&mut self) {
    twinui_notifications::open_exact_alarm_settings();
}

view(on_enter: appeared, on_resume: check_exact_alarms) {   // the view's arguments

if exact_alarms_off {                    // after the appearance card, its margin_bottom: 28 kept
    SettingsCard(symbol: "bell.fill", symbol_color: text, heading: t("settings:sections.alerts.title"),
                 words: t("settings:sections.alerts.description"), margin_bottom: 28) {
        Button(t("common:openSettings"), action: allow_exact_alarms, id: "settings-allow-alarms")
    }
}
```

Android 14 and up starts with exact alarms off, so this card changes Settings' pixels on such a
phone, and `ui-states/accepted` needs an entry for it.
