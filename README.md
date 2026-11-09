# twinui

twinui lets you write a mobile app's screens once, in Rust, and ships them as **SwiftUI on iOS**
and **Jetpack Compose on Android**. A screen's state, its actions and its layout live in one
`screen!`. At build time, twinui checks the screen and generates ordinary Compose and SwiftUI
source from it, and that source is what runs. The widgets are the platform's own, so text input,
accessibility, scroll physics and the look come from the OS. Your app crate holds only Rust (plus a
`twinui.toml` and optional theme and translation files), and the `twinui` CLI generates, builds and
runs the Android and iOS projects. twinui is a prototype with one real app behind it: nijii (Back
to Safety), ported whole.

```rust
twinui::screen! {
    pub struct Notes { draft: String, notes: Vec<String> }

    impl Notes {
        fn add(&mut self) {
            if !self.draft.trim().is_empty() { self.notes.push(std::mem::take(&mut self.draft)); }
        }
        fn remove(&mut self, index: u32) { self.notes.remove(index as usize); }
    }

    view {
        Column(gap: 12, padding: 16) {
            Row(gap: 8) {
                TextField(draft, placeholder: "New note", on_submit: add, fill: true)
                Button("Add", action: add)
            }
            List(notes) |note, index| {
                Text(note, fill: true)
                Button("Delete", action: remove(index), style: plain)
            }
        }
    }
}
```

A misspelled field, a wrong type, or an attribute one platform can't honour is a rustc error at
the right span, and your editor shows it too.

## Get started

**[docs/getting-started.md](docs/getting-started.md)** goes from installing the tools to an app
running on an Android emulator and an iOS simulator, then through a screen of your own, a
capability, a UI test and release builds:

```sh
twinui new places --id com.yourname.places && cd places
twinui doctor
twinui run android        # or, on a Mac: twinui run ios
maestro test flows/
```

The repository is private for now, so you need read access to install the CLI and build an app.

## What there is

- **Both platforms, from one source.** Android 8+ (API 26) through Compose, and iOS 17+ through
  SwiftUI. `twinui run` builds, installs and starts the app on an emulator, phone or simulator.
  `twinui build android --release` makes a signed APK and AAB, and `twinui build ios --archive` a
  signed .ipa.
- **26 elements:** Column, Row, Box, Flow, Scroll, Card, Modal, Text, TextField, Button, Toggle,
  Picker, Segmented, Slider, DatePicker, List, Canvas (wgpu shaders), Image, Photo, Icon, Progress,
  Spacer, Divider, Native, Tabs and Tab. Every attribute is in
  [docs/reference/elements.md](docs/reference/elements.md).
- **The rest of an app:** components with children and slots, a theme of tokens and roles with
  light and dark colors, translations checked at compile time, a navigation stack in Rust with
  typed route parameters, tabs, deep links and navigation that survives the process, lifecycle
  hooks, background tasks, and `Native("Name", …)` for a view you write once per platform.
- **Seven capabilities**, each a crate you add to Cargo.toml:

  | Crate | What |
  |---|---|
  | `twinui-links` | open URLs, dial, compose texts |
  | `twinui-notifications` | alerts at a time, an ongoing countdown, tap-to-open |
  | `twinui-contacts` | pick contacts with the platform's picker |
  | `twinui-photos` | a photo from the camera or the library |
  | `twinui-haptics` | warning, error and alarm haptics |
  | `twinui-http` | HTTP through the platform's client, with certificate pins |
  | `twinui-posthog` | PostHog analytics |

- **Testing:** the screens' models are plain Rust that `cargo test` drives, and capabilities take
  fake platforms. Every element takes an `id:` that Maestro, Espresso and XCUITest find, and
  `twinui bench` measures startup and scrolling on both platforms.

nijii is about 4,400 lines of Rust where its hand-written Kotlin and Swift UIs were 11,285, on the
same core, and its arm64 build is 0.33 MB larger. All 14 of its Maestro flows pass unchanged on
Android and on the iOS simulator
([docs/comparisons/nijii/report.md](docs/comparisons/nijii/report.md)).

## What's not there yet

- **More capabilities.** There's no share sheet, secure storage, biometrics, location, sign-in,
  web view, background work, remote push, maps or in-app purchases yet. Each one has a spec ready
  to build in [docs/contributing/capabilities/](docs/contributing/capabilities/), and they're
  ordered in [docs/contributing/](docs/contributing/README.md).
- **A real iPhone.** Everything on iOS has run on the simulator only. The .ipa that `--archive`
  signs hasn't been installed on a phone, and `twinui run ios` targets simulators.
- **iOS's edge swipe back** is unproven: XCTest's synthesized drags don't start it on the
  simulator, so no flow covers it. Each screen's own back button works on both platforms.
- **The theme's `background` on iOS** colors only the launch screen and the first frame. Behind
  each screen it's still the system's white or black, where Android uses the theme's color.
- **No hot reload and no previews:** a change means a rebuild. Phones only: no desktop or web.
- **No releases yet.** Nothing is tagged or on crates.io: apps pin a commit (docs/versioning.md).

## How it compares

- **Kotlin Multiplatform** shares the logic, but every screen is still written twice. twinui
  generates both.
- **Compose Multiplatform** draws its own components on iOS. A twinui screen is SwiftUI there.
- **React Native** and **Expo UI** drive native views from a JS engine at run time. twinui has no
  runtime of its own: the generated code is ordinary Compose and SwiftUI.
- **Flutter** draws every control itself. twinui uses the OS's controls.

The full comparison, WaterUI included, and how a screen becomes Compose and SwiftUI are in
[docs/how-it-works.md](docs/how-it-works.md).

## Documentation

| | |
|---|---|
| [docs/getting-started.md](docs/getting-started.md) | from nothing to an app on both platforms |
| [docs/using-twinui.md](docs/using-twinui.md) | building an app: twinui.toml, navigation, capabilities, iOS signing, benchmarks |
| [docs/reference/elements.md](docs/reference/elements.md) | every element, attribute and theme section (generated) |
| [docs/how-it-works.md](docs/how-it-works.md) | the compiler, the generated projects, capabilities, the repository's layout |
| [docs/opinions.md](docs/opinions.md) | the rules twinui enforces on purpose, and why |
| [docs/decisions.md](docs/decisions.md) | the owner's design decisions |
| [docs/versioning.md](docs/versioning.md), [docs/upgrading.md](docs/upgrading.md), [CHANGELOG.md](CHANGELOG.md) | what counts as breaking, moving an app to a new twinui, what changed |
| [CONTRIBUTING.md](CONTRIBUTING.md) | working on twinui: building, the checks, adding an element |
| [docs/contributing/](docs/contributing/README.md) | adding a capability, and a spec for each missing one |

nijii (Back to Safety) on twinui is in its own private repository,
[JacobBanghart/BackToSafety-twinui](https://github.com/JacobBanghart/BackToSafety-twinui) (branch
`twinui-app`, directory `twinui/`). It pins twinui by commit, d3941a8 as of 2026-11-08.
