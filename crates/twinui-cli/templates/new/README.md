# __NAME__

An Android and iOS app written in Rust with [twinui](https://github.com/JacobBanghart/twinui):
each screen's state, logic and layout are a `screen!` in `src/`, and the `twinui` CLI generates
the Compose (Android) and SwiftUI (iOS) projects from them under `target/twinui/__PACKAGE__/`. You
don't edit what it generates.

| Path | What |
|---|---|
| `src/lib.rs` | the screens: Home (a list) and Detail (one place, opened with a route parameter) |
| `src/components.rs` | `Tag`, a component every screen can use |
| `theme.toml` | design tokens: spacing, radii, colors for light and dark mode |
| `i18n/locales/en/app.json` | the words the views show (`t("app:…")`), checked when the crate builds |
| `twinui.toml` | the app's id, name, version, first screen; signing for iOS |
| `assets/icon.png` | the icon: 1024 px, opaque |
| `tests/model.rs` | the screens' logic, tested without a phone (`cargo test`) |
| `flows/places.yaml` | a UI test for both platforms ([Maestro](https://maestro.dev)) |
| `mise.toml` | the toolchain, pinned as twinui pins it |

```sh
twinui doctor                    # this CLI vs the app's twinui, and the tools a build needs
cargo test                       # the model tests
twinui run android               # build, install and start on the emulator or a phone
twinui run ios                   # on a Mac: build, boot a simulator, install, start
maestro test flows/places.yaml   # the UI test, on whichever is running
```

`twinui doctor` and every build check that the `twinui` CLI is the same commit as the twinui in
`Cargo.toml`. To move to another twinui, change the `rev` on every twinui line and install that
commit's CLI.

The id, `__ID__`, is the Android application id and the iOS bundle id. The stores refuse
`com.example` ids and an id can't change after the first upload, so make it yours first.

Next: twinui's [getting started](https://github.com/JacobBanghart/twinui/blob/main/docs/getting-started.md)
(editing a screen, adding one, capabilities, release builds), and the
[view reference](https://github.com/JacobBanghart/twinui/blob/main/docs/reference/elements.md).
