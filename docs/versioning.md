# Versions, and what counts as breaking

twinui is released as one unit: every crate in `crates/` (the runtime `twinui`, `twinui-dsl`,
`twinui-macros`, the CLI `twinui-cli` and each capability) has the workspace's one version, and a
release is the git tag `v<version>` on the commit that sets it (docs/releasing.md). An app takes
all of its twinui crates and its CLI from the same tag; `twinui doctor` checks that, and
`twinui generate|build|run` refuses a mix.

## Pinning an app to a release

Nothing is on crates.io. An app depends on the tag:

```toml
[dependencies]
twinui = { git = "https://github.com/JacobBanghart/twinui", tag = "v0.2.0" }
# Each capability from the same tag:
twinui-links = { git = "https://github.com/JacobBanghart/twinui", tag = "v0.2.0" }
# twinui's UniFFI, exactly (one library, one set of bindings): `twinui doctor` prints it.
uniffi = "=0.33.0"
```

and installs the CLI of that tag:

```sh
cargo install --locked --git https://github.com/JacobBanghart/twinui --tag v0.2.0 twinui-cli
```

Cargo.lock records the tag's commit, so a build is reproducible until the app changes the tag.
A `branch =` or `rev =` pin works too, but only a tag is a release with a changelog section;
`twinui doctor` says which one the app has (`twinui 0.2.0: the app asks for tag v0.2.0 of …`) and
fails when the tag's crates carry another version. A twinui checkout as a path dependency (what
the examples in this repository do) is for working on twinui itself.

## The version number

[Semantic Versioning](https://semver.org) as Cargo reads it. Before 1.0 the minor number is the
breaking one: 0.2.x → 0.3.0 may break an app, 0.2.0 → 0.2.1 may not. From 1.0 that's the major.

A release is **breaking** when an app that built and passed its tests on the previous release
can fail to build, fail its tests (unit tests or UI tests), or behave differently for its users,
without the app changing. Everything below is twinui's public surface. A breaking change is
allowed in a breaking release only, and its CHANGELOG entry is under **Breaking**, says what
the app changes, and links the commit.

| Surface | Breaking | Not breaking |
|---|---|---|
| **The view language** (`screen!`: elements, attributes, keyword values, the view's arguments like `on_enter`, `for`/`if`/`List` rows, view expressions, `Native(…)`) | removing or renaming any of them; a new required attribute; an accepted program that becomes a compile error (a new reserved name, a stricter check); a different default (what an element does when the view doesn't say); a change in layout or behaviour the docs promise (docs/reference/elements.md) | a new element, attribute or keyword value; a new error for a program that was already wrong at run time; a better error message |
| **The Rust a screen generates** (`<Name>Model`, `::shared()`, `update`, `<Name>::ROUTE`, hidden expression methods' names when the app calls them) | renaming or changing a signature an app calls | new methods |
| **theme.toml** (`[spacing]`, `[radius]`, `[palette]`, `[colors]` with `dark` and `on`, `[text]`, `[defaults.X]`, `[look.name]`, `[platform]`) | removing or renaming a section or key; a key that changes meaning or unit; a new required key | a new optional key or section |
| **twinui.toml** (`[app]`: `id`, `name`, `version`, `build`, `root`, `start`, `start-in-background`, `links`, `min-sdk`, `icon-background`, `android-icon-foreground`, `android-icon-background`, `orientation`; `[ios]`'s `devices`, `full-screen`, `info` and `[ios.privacy]`; `[i18n]`; `[[http.pins]]`; each capability's section) | removing or renaming a key; a new required key (a capability needing a new setting is breaking for the apps that use it) | a new optional key |
| **Test IDs** (`id:` on an element: Android's resource-id through `testTagsAsResourceId`, iOS's `accessibilityIdentifier`) and accessibility (`label:`, `value:`, the roles each element reports) | an ID that moves to another node or stops showing in the tree; a label or role an element reported before that changes; UI tests (Maestro, Espresso, XCUITest) find elements through these | — |
| **Capabilities** (each capability crate's Rust API, its `…Platform` foreign trait, which app tests implement as fakes, and its `[package.metadata.twinui]`) | removing or changing a function or type; a new trait method without a default (every fake must add it); a new permission or entitlement the app must declare or explain | a new function; a trait method with a default |
| **The runtime's Rust API** (`twinui::navigation`, `twinui::task`, `Loadable`, `twinui::platform`, the canvas) | what [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks) calls major (scripts/semver-check) | what it calls minor |
| **The native runtime a capability builds on** (Android's `dev.twinui.runtime`: `TwinResult` and its `launch`; `TwinRuntime.application`, `TwinRuntime.activity`, `TwinRuntime.onIntent`; `TwinStart`'s `afterStart`, `post` and `await`. iOS's, in the app's one Swift module: `TwinStart.afterStart` and `TwinStart.post`) | removing or changing any of them; one that behaves differently for an adapter that uses it | a new member; a new optional parameter |
| **The CLI** (`generate`, `build`, `run`, `doctor`, their `--flags`, the environment it reads: `TWINUI_KEYSTORE*`, `TWINUI_KEY_ALIAS*`, `TWINUI_ALLOW_MISMATCH`; where it writes: `target/twinui/<app>/<platform>`, the APK and AAB paths) | removing or renaming a command, flag or variable; another output location | a new command or optional flag |
| **Native escape hatch** (`Native("Name", …)`: the Kotlin and Swift signature it calls, the app's `android/kotlin/` and `ios/` directories) | another signature for the same view | — |
| **Minimum platforms** (Android `min-sdk`'s default 26, iOS deployment target 17.0, the Rust toolchain, UniFFI's minor version, which an app's own UniFFI core must match) | raising any of them; a UniFFI minor (0.32 → 0.33) | — |
| **Target platforms** (targetSdk, compileSdk, AGP, Gradle, Kotlin, Compose BOM, AndroidX, JNA, the Swift language mode) | a change that needs the app to change (a new permission prompt, a manifest key) | a bump the app doesn't see, noted in the changelog's **Platforms** group (Google Play's targetSdk deadline lands every August 31: docs/upgrading.md) |

The native runtime's row is what a capability needs from twinui to share the app's process: the
application, the activity in front, the intents the app is opened with, and an activity result
that survives the activity. A capability outside this repository compiles its adapter against
these, so they're a contract, whatever they look like from inside a release that moves as one
(`crates/twinui/tests/native_runtime.rs` fails when an adapter here uses something else). The rest
of `dev.twinui.runtime` is public to Kotlin only because the generated screens are in another
module: it's what generated code calls, and changes with it. On iOS the runtime's Swift and every
adapter share the app's one module, so an adapter can see every runtime type, but only what the
row lists is promised: `TwinStart.afterStart` (TwinNotifications.swift runs a tapped
notification's `notification_opened` after the app's start) and `TwinStart.post`
(TwinPostHog.swift queues calls behind the SDK's setup). The same test reads the Swift adapters.

Not public, and free to change in any release: the generated Kotlin and Swift text itself
(formatting, private names, how a body is split), as long as nothing above changes; files under
`target/twinui/`; the rest of the Kotlin and Swift runtime; twinui-dsl's Rust API (only the macro
and the CLI call it, and they're the same release); anything under `examples/`, `scripts/` and
`docs/spikes/`. Changes to generated code
still go in the changelog's **Generated code** group, because the goldens
(`crates/twinui-dsl/tests/golden/examples/`) show an app what it gets.

A visual change (spacing, a color, a font size from the same attributes) is breaking if it
changes a value the reference documents, and otherwise a **Changed** entry with the ui-diff that
shows it.

Deprecation: where it's cheap, a rename keeps the old spelling for one breaking release as an
error that names the new one (as `on_appear` → `on_enter` did), never a silent alias.
