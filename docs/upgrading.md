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
  "purple.900", dark = "purple.300" }`, `on_primary = "white"`, `"white@75%"`). Hex roles still
  work; a view that names a palette entry is an error.
- A role named like one of twinui's core roles (`surface`, `text`, `border`, `primary`…) now
  means that: a Card with no `background:` is `surface` edged in `border`, a Text with no
  `color:` is `text`, Material's components take `primary`. Rename an app role that means
  something else (nijii's light gray `surface` became `surface_variant`). The same for type
  styles: an app's `label` becomes Material's button text.
- A Card that sets `background:` has no border unless it sets `border:` or `border_width:`;
  drop a `border:` that repeated the fill, and add `border: border` where a filled card relied
  on a default edge. Card `spacing` defaults to 0 (was 8).
- Android no longer takes the wallpaper's colors when the theme sets colors;
  `[platform] dynamic_color = true` brings them back under the theme's roles.

If the app's own Rust core uses UniFFI (nijii-core does), it must be on the same UniFFI minor
version as twinui: one library, one set of bindings. `twinui doctor` fails on two.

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
code, so bless only what's intended; the Linux Swift check; every example's Gradle build;
nijii's), and `twinui build ios` on a Mac. Add it to CHANGELOG.md's **Platforms** group, and
under **Breaking** if an app must change for it (a raised minimum, a UniFFI minor:
docs/versioning.md). .github/workflows/ci.yml runs scripts/verify too.
