# Upgrading

## An app, to a new twinui

What an app gets from twinui comes from two places that must be the same release: its
dependencies (`twinui`, whose proc macro writes each screen's Rust, and the capability crates
with their Kotlin and Swift adapters) and the `twinui` CLI (which writes each screen's Kotlin and
Swift, the Gradle and XcodeGen projects, and pins their toolchains). `twinui generate|build|run`
stops when they differ: another version, or another checkout for a path dependency.

1. Read the release's section in CHANGELOG.md (**Breaking** says what the app changes;
   docs/versioning.md what counts). Move every twinui crate in the app's Cargo.toml to the new
   tag (`tag = "v0.3.0"`), and install the CLI of the same tag (`cargo install --locked --git
   https://github.com/JacobBanghart/twinui --tag v0.3.0 twinui-cli`), or `cargo run -p
   twinui-cli` in the checkout an app takes by path.
2. `twinui doctor --app <dir>`: the versions match, the tools are there, and what the generated
   projects are pinned to (AGP, Gradle, Kotlin, Compose BOM, compileSdk/targetSdk, the iOS
   deployment target). Those move with twinui, not with the app.
3. Read what changed in the generated code. twinui's own goldens
   (`crates/twinui-dsl/tests/golden/examples/`) show it for each example app; for yours, keep a
   copy of `target/twinui/<app>/android/app/src/main/kotlin` and `ios/Sources/Screens` from before
   and diff after `twinui generate android` / `generate ios`.
4. Build both platforms and run the app's UI tests. Nothing under `target/twinui/` survives a
   generate: a fix there is lost; it belongs in twinui.

### Theming (the roles release)

- theme.toml's `[field]` is now `[defaults.TextField]`, with the same attributes; the old name is
  an error that says so.
- Raw colors go in `[palette]`, and `[colors]` roles name them (`primary = { light =
  "indigo.700", dark = "indigo.300" }`, `on_primary = "white"`, `"white@50%"`). Hex roles still
  work; a view that names a palette entry is an error.
- A role named like one of twinui's core roles (`surface`, `text`, `border`, `primary`…) now
  means that: a Card with no `background:` is `surface` edged in `border`, a Text with no
  `color:` is `text`, Material's components take `primary`. Rename an app role that means
  something else (a light gray `surface` that isn't the cards' fill becomes `surface_variant`). The same for type
  styles: an app's `label` becomes Material's button text.
- A Card that sets `background:` has no border unless it sets `border:` or `border_width:`;
  drop a `border:` that repeated the fill, and add `border: border` where a filled card relied
  on a default edge. Card `spacing` defaults to 0 (was 8).
- Android no longer takes the wallpaper's colors when the theme sets colors;
  `[platform] dynamic_color = true` brings them back under the theme's roles.

### The box model (one set of attributes on every element)

An old name is an error that says what to write. In the order that's easiest:

- `spacing:` is `gap:`, in views and in theme.toml's looks and defaults. A List's `header(spacing:)`
  too.
- `Stack` is `Box`, and `[defaults.Stack]` is `[defaults.Box]`.
- A Card's `size:` is `frame:`, in looks too; `size:` stays on Icon, Image, Photo and Spacer.
- `[defaults.Card]` is `[look.card]`. A Card is `Column(look: card)`, and the look goes on anything.
- A Modal's `padding:` is `margin:` (`margin_x:` for the sides alone).
- A component's parameter named like a shared attribute is an error: rename it (one app's `label`
  became `heading`, `fill` became `tone`). A use may then give the shared attribute itself, and it
  goes on the component's root.
- `rigid: true` goes, and on a Card it's `fill: false`. Nothing fills by being a container or the
  first Text in a Row any more:
  - A Text that took a row's free space says `fill: true`, as does a Column or a Row that took a
    share of a Row. A TextField, Canvas, Progress, Toggle or Flow still takes the space; the second
    TextField in a Row used to keep its natural width, and now says `fill: false`.
  - A Column or Row in a Column says `fill: true` where its width shows: a background, a border, an
    action, a test ID (its bounds), or `align: center`, which centers across its own width.
  - Without any of those it hugs what's in it, and looks the same.

Then flatten what the new attributes make unnecessary: `Card { Row { … } }`
is `Row(look: card, …) { … }`, `Card { Text(…) }` is `Text(…, look: card)`, and `Card { Spacer(size:
0) }` a childless `Box`. A Spacer at the start or end of a container is its padding, one between
siblings `gap:` if they're all alike and a `margin_*` on a neighbour if not (a Spacer sat between
two gaps, so a margin counts them too). `background: clear, padding: 0, radius: 0` on a tap target
is nothing to write: put `action:` on what it held.

If the app's own Rust core uses UniFFI (a core kept from a port often does), it must be on the same
UniFFI minor version as twinui: one library, one set of bindings. `twinui doctor` fails on two.

### UniFFI 0.33

twinui is on UniFFI 0.33.0, and an app has one UniFFI: put the app crate's (and its own core's)
on the same version, `uniffi = "=0.33.0"`. `twinui doctor` names both when they differ.

- Nothing changes in what an app writes: `#[uniffi::export]`, records and objects are as they
  were, and the generated Kotlin (`uniffi.<crate>`) and Swift keep their names.
- A crate whose `[lib] name` isn't its package name with `-` as `_` now gets its *library's* name
  for its Kotlin package and Swift module (0.33's default). Set `bindings.kotlin.package_name` in
  its uniffi.toml to keep the old one, if native code of the app's own (`android/kotlin/`,
  `ios/`) imports it.
- An app core with its own bindings generator (a `uniffi-bindgen` binary of its own, as a
  hand-written app beside it may have) follows UniFFI's CHANGELOG: `disable_java_cleaner` is
  `java_8_compatible`, and the library-mode API is `BindgenLoader`.

## twinui, to new platform versions

The pins are constants at the top of `crates/twinui-cli/src/android.rs` (AGP, Kotlin, Compose
BOM, AndroidX, JNA, compileSdk, targetSdk), the Gradle wrapper in
`crates/twinui-cli/templates/android/gradle/wrapper/`, `DEPLOYMENT_TARGET` and `SWIFT_VERSION`
in `crates/twinui-cli/src/ios.rs`, `uniffi`/`wgpu`/`naga` in the workspace Cargo.toml, and the
toolchains in mise.toml. What comes due when:

| What | When | Note |
|---|---|---|
| Android targetSdk | every August 31 (Google Play: the previous year's Android) | `twinui doctor` prints the next deadline |
| AGP, Gradle, Kotlin | AGP and Gradle a major a year; Kotlin twice a year (x.0, x.20) | the Compose compiler plugin is Kotlin's version |
| Compose BOM, AndroidX | monthly | material-icons-core is frozen at 1.7.8, outside the BOM |
| Xcode, iOS SDK | every September; App Store uploads need the new SDK from spring | needs the Mac |
| UniFFI | a breaking 0.x minor two or three times a year | apps' cores move with it |
| wgpu, naga | a major about every quarter | the Canvas feature and the checker's shader validation |

For each: bump, then `scripts/verify` (the tests, where the goldens show any change in generated
code, so bless only what's intended; the Linux Swift check; every example's Gradle build), and
`twinui build ios` on a Mac. Add it to CHANGELOG.md's **Platforms** group, and
under **Breaking** if an app must change for it (a raised minimum, a UniFFI minor:
docs/versioning.md). .github/workflows/ci.yml runs scripts/verify too.
