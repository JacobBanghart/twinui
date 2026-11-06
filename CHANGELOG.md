# Changelog

What changed in each twinui release, for the apps on it. The groups: **Breaking** (what an app
must change, by docs/versioning.md), **Added**, **Changed**, **Generated code** (what the
goldens in `crates/twinui-dsl/tests/golden/examples/` show changing), **Platforms** (the pinned
Android and iOS versions), **Fixed**, and **Maintainers** (twinui's own tooling and docs, nothing
an app sees). docs/upgrading.md is how to take a release; docs/releasing.md how one is made.

## [Unreleased]

Everything since main (434bd08, the untagged 0.1.0): the port of nijii, the spikes and their
decisions (docs/decisions.md). The next release is breaking (0.2.0): `scripts/semver-check
main` finds 7 major changes in the capabilities' Rust API alone.

### Breaking

- **Lifecycle hooks:** `view(on_appear:)` is gone, an error that names its replacement. A view
  takes `on_enter`/`on_exit` (top of the navigation stack), `on_start`/`on_stop` (showing),
  `on_resume`/`on_pause` (interactive), `every_second` and `on_back`, with one meaning on both
  platforms (C1; docs/reference/elements.md, "The view's arguments"). 5be5b76
- **The box model (D9, D12, M5):** one set of attributes on every element, in one order; each old
  name is an error that says what to write, and docs/upgrading.md walks through it.
  - `spacing:` is `gap:`; `Stack` is `Box`; a Card's `size:` is `frame:` (`size:` stays on Icon,
    Image, Photo and Spacer); a Modal's `padding:` is `margin:`; `[defaults.Card]` is `[look.card]`.
  - Fill is explicit (D9d): `rigid` is gone, and containers and a Row's first Text no longer fill
    by themselves. `fill: true` says so; a Card's look does, and `fill: false` turns that off. What
    has no size of its own (TextField, Canvas, Progress, Toggle, Flow) takes the space anyway.
  - A component's parameter named like a shared attribute is an error (D9c).
- **Row:** `align` is across the row and `justify` along it; `Row(align: center)` is an error
  that names `justify: center` (D5). 2879e91
- **Reserved names:** a screen method named `close`, `destroy`, `to_string` or `hash_code` is an
  error (UniFFI's Kotlin and Swift objects own them). d2a642f
- **iOS:** two crates exporting one type name is a `twinui generate ios` error (iOS compiles
  every crate's bindings into one module). 01f4936
- **twinui-links:** the platform trait's `open` is `open_url`, and it gains `compose_text`
  (texts to several people): a test fake of `LinksPlatform` changes. 30db9f1, 4be2b8e
- **twinui-notifications:** `request_permission` takes a callback with the answer, and
  `NotificationsPlatform` gains `exact_alarms`: fakes change. 684000b, f427d90
- **CLI:** `generate`, `build` and `run` refuse a CLI whose twinui-dsl isn't the app's (another
  version, checkout or commit) and an app whose twinui crates come from more than one release;
  `TWINUI_ALLOW_MISMATCH=1` goes on anyway. cea1ae9

### Added

- **Elements:** `Modal` (the app's own dialog: `shown:`, `on_dismiss`, `scrim`, `max_width`,
  `dismiss_outside`), `Flow` (wrapping chips), `Progress`, `Photo` (a file or URI, with
  twinui-photos), and `Native("Name", …)`: the app's own @Composable and SwiftUI View for what no
  element does, the one sanctioned exit from "the app holds only Rust" (C2). 72094d9, 6b1d422,
  924e6ce, 253c01e
- **Shared attributes:** margin (`margin`, `_x`, `_y`, `_top`, `_bottom`, `_start`, `_end`), the same
  for `padding`, `frame`, `width`, `height`, `min_width`, `fill`, `shadow`, `radius`, `background`,
  `border`, `border_width`, `border_style`, `opacity`, `action`, `label`, `enabled` and `dimmed`, on
  every element that has the part (docs/reference/elements.md lists each), and given at a
  component's use they go on its root (D9c). A childless `Box` is a shape (D9e), the `card` look goes
  on anything (D9f), and a slot may sit in a Row or a Flow.
- **Numbers:** `gap`, `radius`, `lines`, `tracking`, `thickness`, `max_width` and every other number
  take `if` and Rust expressions, as `padding` did.
- **Attributes:** Card `enabled`, `size`, `border_style: dashed`, `progress`/`progress_color`;
  `Scroll(padding:, scrolled:)`; styled TextFields; Row `align: top`; `List(key:)` for row
  identity (opt-in, L1); and more, all in the generated reference
  (docs/reference/elements.md, D7). 6e0baf0, 261fed4, 83cdb87, 0610e44, 1725111
- **View expressions:** a single Rust expression wherever a view reads a bool or words
  (`if !contacts.is_empty()`, `Text(format!("{}/{}", done, total))`), compiled into a method of
  the state so rustc checks it (D10). ba89c7b
- **Bindings:** `field == "value"` as a bool and `set(field, "value")` as an action; a state
  field of a record type holds a whole form. ab60c4a
- **Components:** `src/components.rs` components every screen can use, optional parameters.
  13679d5, f427d90
- **Theme:** `[defaults.Element]` (what every element of a kind gets) and `[look.name]`, with
  `look: [a, b]` on any element (D3, D4); `[field]`: what a TextField gets. 2879e91, f427d90
- **Editor support:** rust-analyzer sees inside `view { }` (completion and hover, also inside
  expressions); errors list what there is (D1). 7ad2010, 72ee69e
- **Runtime:** `twinui::task` (work off the UI thread on a built-in pool, `tokio` feature
  opt-in, A1), `Loadable`, `update()` from any thread (4ca4e17, e1801cb, 325f845);
  `twinui::platform` (data dir, locale, dark mode, `format_date`, incoming links through
  `on_link`) and `twinui::i18n` (`t("ns:key")` in views) (13679d5, d071eca, 31ac25d).
- **twinui.toml:** `start` (an exported function run once at launch, before any screen) and
  `links` (URL schemes the app opens). 13679d5, d071eca
- **Capabilities:** twinui-contacts (pick and import), twinui-photos (camera and library),
  twinui-haptics, twinui-posthog (analytics), twinui-http (the platform's client by default,
  ureq + rustls with `rust`; certificate pins are platform config, N1). fddd25a, 924e6ce,
  e6fedd8, f427d90, d7d04ff, dc9ef07, 91382c5
- **CLI:** `twinui doctor`: this CLI against the app's twinui (the release the app asks for, the
  one it gets, whether every twinui crate is that one, whether a pinned tag is that release),
  the pinned platform versions, the next Google Play targetSdk deadline, the tools. Capabilities
  may declare Maven repositories and R8 rules; a capability only in dev-dependencies stays out of
  the app. cea1ae9, 91382c5, e2db36c

### Changed

- **Lists cross as splices:** only the rows that changed reach Compose and SwiftUI, so a big
  list's update costs its change, not its length (docs/spikes/lists.md). 1725111, 8913ee0
- **Big views are split** into composables and Views of their own (over 40 lines, list rows
  too), under the JVM's method-size and ART's compile limits (C4). 1f0d852

### Generated code

- The shared attributes are one chain: `around` and `boxed` in kotlin.rs, `dress` in swift.rs. A
  Card is a Column; `Card { Text }` flattened in an app's view is one node in the generated code.
  SwiftUI clips to `radius:` as Compose does, and `.padding(0)` is gone.
- iOS: an `action:` is a plain Button around the element (`.twinTappable`, a new runtime file), so
  a press shows, as Android's ripple does (D9i). A List's `on_select:` row too.
- Every screen's Compose and SwiftUI changed with the hooks, splitting, splices and expressions
  above: diff `crates/twinui-dsl/tests/golden/examples/` between the tags for each example app.
- Compose stores refresh on the main thread (4ca4e17); test IDs show as resource-ids inside
  dialog windows too (3984af6).

### Platforms

Unchanged: AGP 9.4.1, Gradle 9.8.0, Kotlin 2.4.20, Compose BOM 2026.09.00, compileSdk 37,
targetSdk 36, minSdk 26 by default, iOS 17.0, Swift 5 mode, UniFFI 0.32.2, wgpu/naga 30.

### Fixed

- iOS couldn't build an app with twinui-links (a Swift keyword in UniFFI's C header). 30db9f1
- Dialog content keeps its taps; iOS reorder ends on cancel; theme `[field]` is checked at load.
  d4ae933
- A panic in a task's work ends only that task. 325f845

### Maintainers

- examples/nijii, the whole of nijii on its own core (14 of its Maestro flows pass), is its own
  Cargo workspace, outside twinui's, so the repository and CI build without the private
  nijii-rust (M3; docs/building-nijii.md, scripts/nijii-check).
- examples/gallery (every element, attribute and keyword, held to it by tests/coverage.rs),
  examples/feed and examples/biglist; goldens of every example's generated code.
- `scripts/swift-check-linux` (parse all Swift, typecheck bindings and stores on Linux),
  `scripts/semver-check` (cargo-semver-checks on the runtime and capabilities),
  `scripts/release`, `scripts/nijii-flows`, `scripts/flow-emulator`, `scripts/emulator-memory`.
- The attributes are one table, attributes.rs: each with what it takes, the elements that take
  it and its words (M5). The checker reads an element's attributes from it, and the reference,
  `twinui::view` (the editor's completion and hover) and tests/coverage.rs are made from it.
- CI (.github/workflows/ci.yml): tests, goldens, the Linux Swift check and every example's
  Gradle build; the macOS job waits for the owner's Mac (M2).
- docs: decisions.md, opinions.md, versioning.md, releasing.md, using-twinui.md, upgrading.md,
  and the spike reports in docs/spikes/.
