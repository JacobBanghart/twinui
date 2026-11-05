# twinui

Write a mobile screen once in Rust (its state, its actions and its layout) and ship it as
**SwiftUI on iOS** and **Jetpack Compose on Android**, with **wgpu canvases** wherever the UI
wants custom GPU drawing. The widgets are the platform's own, so text input, accessibility,
scroll physics and the design language come from the OS instead of being re-implemented.

A prototype: one example app, a small widget set, two capabilities. The app crate holds only
Rust and a `twinui.toml`; the Android and iOS projects are generated.

**Building an app on twinui:** [docs/using-twinui.md](docs/using-twinui.md). Releases are git
tags ([CHANGELOG.md](CHANGELOG.md), [docs/versioning.md](docs/versioning.md) for what counts as
breaking, [docs/releasing.md](docs/releasing.md) for making one).

```rust
twinui::screen! {
    pub struct Notes { draft: String, notes: Vec<String>, paused: bool }

    impl Notes {
        fn add(&mut self) { … }
        fn remove(&mut self, index: u32) { … }
        fn summary(&self) -> String { … }
        pub fn orbit_uniforms(&self) -> [f32; 4] { … }
    }

    view(on_resume: appeared) {
        Column(spacing: 12, padding: 16) {
            Row(spacing: 8) {
                TextField(draft, placeholder: "New note", on_submit: add)
                Button("Add", action: add)
            }
            Canvas(shader: "shaders/orbits.wgsl", uniforms: orbit_uniforms, height: 200,
                   label: "Orbit visualization", value: summary)
            Toggle("Pause orbits", bind: paused)
            List(notes) |note, index| {
                Text(note)
                Button("✕", action: remove(index), style: plain, label: "Delete note")
            }
        }
    }
}
```

## How it works

```
examples/notes/src/lib.rs ── screen! { struct, impl, view }
        │
        ├─ cargo build ── twinui-macros (proc macro, compile time)
        │      checks names, types, actions and the WGSL shader (naga), then expands to:
        │      • the struct + impl as written
        │      • NotesModel: a UniFFI object that owns the state behind a mutex, with getters,
        │        setters for bound inputs, the actions, and an observer it notifies after
        │        every change
        │      • NotesCanvas0: a UniFFI object wrapping twinui::canvas::ShaderCanvas (wgpu)
        │
        └─ twinui (the CLI) ── UniFFI's Kotlin (JNA) and Swift bindings for every crate, then
               the same checker, then:
               • NotesScreen.kt: a NotesStore (Compose snapshot state) + @Composable NotesScreen
               • NotesScreen.swift: an @Observable NotesStore + SwiftUI NotesScreen
               • the app around them: entry points, manifest/entitlements, each capability's
                 adapter, and the twinui runtime (TwinCanvas: a TextureView / CAMetalLayer view
                 that hands its native surface to Rust and draws a frame per display refresh)
```

Rust owns the state. The native store mirrors it: an input calls the setter, Rust mutates and
names the shown values that changed, and the store re-reads just those, all synchronously on
the UI thread, so a TextField keeps its
IME composition. Because the state lives in Rust and not in an Activity or a View, it
survives Android's Activity recreation (rotation) unchanged.

The parser and checker live in one crate (`twinui-dsl`), used by both the proc macro and
the CLI, so the Rust, Swift and Kotlin always come from the same checked tree.

### Compile-time checks

Mistakes are rustc errors at the right span:

```
error: no field `drfat` on the screen's struct (available: draft)
51 |                 TextField(drfat, placeholder: "New note", on_submit: add)
   |                           ^^^^^
error: shaders/orbits.wgsl: error: invalid field accessor `usr`
error: Canvas needs `label: "…"`: it's what VoiceOver and TalkBack read
```

The checker also covers type mismatches, actions that don't take `&mut self`, indexed actions
used outside a List, unknown elements and arguments, and generated-name collisions.

### Elements

| Element | Arguments | SwiftUI | Compose |
|---|---|---|---|
| `Column` | `spacing`, `padding` | `VStack` | `Column` |
| `Scroll` | `spacing`, `padding` | `ScrollView` + `VStack` | `Column` + `verticalScroll` |
| `Row` | `spacing`, `align: center` (children at natural width, centered) | `HStack` | `Row` |
| `Stack` | `align: center\|top_start\|top_end\|bottom_start\|bottom_end`; children layered (a badge over a picture) | `ZStack` | `Box` |
| `Text` | `"literal"` or a binding; `style: title\|headline\|body\|caption`, `weight`, `upper: true`, `lines`, `tracking`, `align: center` | `Text` | `Text` |
| `Card` | `padding` (or `padding_x`/`padding_y`), `spacing`, `radius`, `border_width`, `size` (a fixed square, contents centred), `action` (tappable, read as one element) | `VStack` + rounded border | `Column` + border, `clickable` |
| `for x in items { }` | a `Vec<String>` or `Vec` of records field; children per item (not lazy) | `ForEach` | `forEach` |
| `Icon` | an SF Symbols name (30 mapped to Material), `size`, `color`, `label` or `decorative: true` | `Image(systemName:)` | `Icon` (material-icons-core) |
| `if c { } else { }` | a bool field or `&self -> bool` method, `!` to negate | `if` | `if` |
| `TextField` | String field; `placeholder`, `on_submit: action` | `TextField` | `OutlinedTextField` |
| `Button` | `"title"`; `action: f` or `f(index)`; `style: prominent\|plain\|destructive`; `label` | `Button` | `Button` / `TextButton` |
| `Toggle` | `"title"`; `bind: bool_field` | `Toggle` | toggleable `Row` + `Switch` |
| `List` | `Vec<String>` field; `\|item, index\|`; `padding`; an optional `header(spacing) { … }` that scrolls with the rows; a row | `List` + `ForEach` | `LazyColumn` |
| `Canvas` | `shader`, `uniforms`, `animate` (bool field/method: draw every frame only while true; otherwise once per change), `height`, `label` (required), `value` | `TwinCanvas` | `TwinCanvas` |
| `Image` | `asset: "file.png"` (from the crate's `assets/`), `label` or `decorative: true`, `size`, `shape: square\|rounded\|circle` | `Image` (asset catalog) | `Image` + `painterResource` |
| `Divider` | `color`; a hairline rule (down a Row) | `Divider` | `HorizontalDivider` / `VerticalDivider` |
| `Spacer` | `size` (a fixed gap, number or spacing token); without it, takes the free space | `Spacer` / clear frame | `Spacer` |
| `Native` | `"Name"`, then any `param: value`: state (any field or `&self` method), `bind(field)`, an action, a string or a number | the app's `struct Name: View` (its `ios/`) | the app's `@Composable fun Name` (its `android/kotlin/`) |

A screen can declare `component Name(param, …) { … }` pieces between its impl and its view; a
use (`Name(param: value, …)`) is expanded inline with the arguments in place of the parameters.

Components every screen in a crate can use go in its `src/components.rs`, inside
`twinui::components! { … }` (the macro and the CLI read it, as they do theme.toml).

Words for people can be `t("ns:key")` instead of a literal (Text, Button titles and labels,
TextField placeholders, Toggle titles, Icon and Image labels): the generated views show
`twinui::i18n::translate("ns:key")`, through a translator the app installs with
`twinui::i18n::set_translator`.

What only the platform knows is in `twinui::platform`: the app's data directory, the locale and
language, and whether the system is in dark mode (the runtime sets them at launch and when they
change), and `format_date(epoch_ms, "yMdjms")`: a date as the phone writes it, from an ICU
skeleton. twinui.toml's `start = "fn_name"` names a `#[uniffi::export] fn` the app calls once at
launch, before any screen (to open a database, install a translator).

An app can have a `theme.toml` of design tokens: `[spacing]`, `[radius]`, a raw `[palette]`,
`[colors]` roles that name it (light and dark, and `on` for the color of content on them),
`[text]` styles, `[defaults.Element]` and `[look.name]`. Lengths take numbers or token names
(`padding: lg`); colors take roles (`color: text_secondary`; a palette name in a view is an
error). twinui knows a core set of roles (`background`, `surface`, `text`, `text_secondary`,
`border`, `primary`, `on_primary`, `error`, `on_error`) and type styles (`display`, `title`,
`headline`, `body`, `label`, `caption`, `small`): its elements read them where a view says
nothing, and they become Material's color scheme and typography and iOS's tint, so the native
controls wear the app's colors. Text styles follow the user's text size on both platforms (to
`max_scale` if a style sets one). Names are checked at compile time, and the CLI generates
`Tokens` for Compose and SwiftUI. The roles and sections are in
[docs/reference/elements.md](docs/reference/elements.md#the-theme).

A view's arguments name actions run as the screen moves through its lifecycle, with the same
meaning on both platforms (the runtime's TwinLifecycle.kt and TwinLifecycle.swift do it):

| Hook | Runs when | Android | iOS |
|---|---|---|---|
| `on_enter` / `on_exit` | the screen comes to / leaves the top of the navigation stack (pushed, uncovered by a pop, the first screen; popped, covered) | composed on top of TwinNavHost | on top of the Rust stack |
| `on_start` / `on_stop` | entered and the app in the foreground / covered, popped or the app in the background | ON_START / ON_STOP | scene out of / into `.background` |
| `on_resume` / `on_pause` | started and interactive; the shade, a permission dialog or a link pauses | ON_RESUME / ON_PAUSE | scene `.active` / `.inactive` |
| `every_second` | each second between on_start and on_stop, the first at the start | | |
| `on_back` | back (the button, the gesture) asks the screen instead of leaving | BackHandler | |

They come in order and in pairs (enter, start, resume … pause, stop, exit); rotation calls none.
Load what a screen shows in `on_enter`; use `on_start`/`on_stop` for what must stop while it
isn't seen (a countdown's in-app alerts).

Any element takes `id: "…"`: a Compose testTag (a resource-id for uiautomator and Maestro) and
an iOS accessibilityIdentifier.

A binding is a field, a `&self` method, a List item, or a field of a List item's record
(`note.text`). Text shows String, `Option<String>` (None as nothing), i32 and f64. Records are
structs declared in the `screen!` after the state struct; their fields are String,
`Option<String>`, bool, i32 or f64. In a Row, the first Text or TextField fills the space. Actions are
`fn(&mut self)` or `fn(&mut self, index: u32)`.

Canvas shaders get a prelude (`crates/twinui-dsl/src/prelude.wgsl`) with
`twin.resolution`, `twin.time` and `twin.user` (the `uniforms` method's `[f32; 4]`, read every
frame), and supply `fs_main`.

## The app holds only Rust

```
examples/notes/
  Cargo.toml     depends on twinui, twinui-links, twinui-notifications
  twinui.toml    id, name, version, root screen, icon background, and settings capabilities ask for
  assets/        icon.png: 1024 px, opaque
  src/lib.rs     screen! { state, logic, view }
  shaders/       the canvas shader
  tests/         the model and its platform calls, against fake adapters
```

```sh
twinui run android --app examples/notes      # build, install and start on a device/emulator
twinui build android | generate android
twinui build android --release               # R8-shrunk APK + AAB; signed with TWINUI_KEYSTORE…
twinui generate ios                          # anywhere; twinui build ios needs a Mac
twinui doctor                                # this CLI vs the app's twinui, pinned versions, tools
```

Everything native is generated under `target/twinui/<app>/`:

- **Android**: a Gradle project. `:bindings` holds UniFFI's Kotlin. There's one module per
  capability crate, with its adapter and manifest; Android's manifest merger combines their
  permissions, services and receivers. `:app` holds the generated screens, `TwinApplication`
  (loads the library and installs each capability) and `MainActivity`.
- **iOS**: an XcodeGen project with the bindings, the screens, each capability's Swift, a
  generated `App`, the entitlements the capabilities need, and one module map for the C modules.

Unless it uses `Native`: what no element does, the app can write itself, once per platform,
and keep its state in Rust. `Native("FocusSlider", minutes: bind(focus_minutes), longest: 30,
label: "Focus length")` calls `FocusSlider(minutes = store.focusMinutes, onMinutesChange = { … },
longest = 30.0, label = "Focus length", modifier = …)` in Compose and `FocusSlider(minutes:
Binding(…), longest: 30, label: "Focus length")` in SwiftUI (arguments in the order written:
Swift's memberwise init wants the View's properties in that order). The views go in the app
crate's `android/kotlin/` (package: the app's id) and `ios/`, as a capability's native code
does; one that's missing is a CLI error showing the signature the screen calls.
examples/notes has one (its focus-length slider).

## Capabilities

A capability is an ordinary crate with a Rust API, a Kotlin and a Swift adapter, and a
`[package.metadata.twinui]` section. Depending on it is all an app does:

```rust
twinui_notifications::schedule(Alert { id: 1, channel: "reminders".into(), title: …, body: …,
                                      at_ms: now_ms() + 10_000, time_sensitive: true });
twinui_links::dial("+1 555 0100");
```

The adapter implements a UniFFI foreign trait (`NotificationsPlatform`, `LinksPlatform`) and
installs it at startup; the Rust API calls through it. Tests install fakes and assert what the app
asked the phone to do (`examples/notes/tests/model.rs`).

```toml
[package.metadata.twinui]
name = "notifications"                      # its section in the app's twinui.toml
android-namespace = "dev.twinui.notifications"
android-install = "dev.twinui.notifications.TwinNotifications.install"
android-placeholders = { twinuiOngoingReason = "ongoing-reason" }   # manifest ← twinui.toml
ios-install = "TwinNotifications.install"
ios-frameworks = ["UserNotifications"]
ios-entitlements = ["com.apple.developer.usernotifications.time-sensitive"]
```

Native sources live in the crate's `android/` (`AndroidManifest.xml`, `kotlin/`, `res/`) and
`ios/` directories. A setting a capability needs that the app didn't give is a build error naming
the key.

| Crate | What |
|---|---|
| `twinui` | `screen!`; the runtime: current activity and intents, theme, GPU canvas (`canvas` feature) |
| `twinui-links` | `open`, `dial`, `sms`: the platform's own apps, with each platform's URL quirks |
| `twinui-haptics` | `play(Haptic::Warning / Error / Alarm)`: iOS's notification feedback (and the long vibration for an alarm), Android's vibrator and reject haptic |
| `twinui-http` | `send`/`get` with a callback answer: the platform's client (HttpURLConnection, URLSession) by default, or ureq + rustls (`rust` feature); certificate pins from twinui.toml, held by both clients (`HttpError::Pinning`); see docs/spikes/networking.md |
| `twinui-notifications` | channels; alerts at a time (Android: timer + wake lock + inexact alarm backstop, persisted and re-armed after restarts; iOS: notification center, time-sensitive); an ongoing countdown (Android foreground service; iOS: none yet); a tapped alert pushed to `on_opened(|id| …)` on the UI thread, in front or from a cold start |

Certificate pins are platform config in twinui.toml. The CLI writes them into Android's network
security config and iOS's Info.plist (`NSPinnedDomains`), and checks them when it generates: base64
SHA-256 keys, at least two (a backup), and a warning for an expiry that's missing or past.

```toml
[[http.pins]]
domain = "api.example.com"
include-subdomains = false
expires = 2027-06-01          # Android stops enforcing them then; iOS builds after it leave them out
ca = ["…", "…"]               # a CA's key in the chain (or leaf = […]): openssl … | openssl dgst -sha256 -binary | base64
```

## Visual diffs

`scripts/ui-diff` captures screenshots, test-ID bounds and the TalkBack tree on the Android
emulator in light, dark and large-text modes, and writes before | after | changed images and a
report to `target/ui-diff/<name>/` (OUT= to put it in docs). It prints only the summary table.

```sh
scripts/ui-diff base main      # examples/nijii-home at main vs the working tree: a PR's visual diff
scripts/ui-diff nijii home     # nijii's hand-written Compose app vs examples/nijii-home
```

The reference side is captured once per commit (cached in ~/.cache/twinui-ui-diff). The
emulator is booted if none is running and stopped afterwards; if it goes away mid-run it's
booted again and the run resumes. Options: `AVD=` (the device; twinui-small, twinui-tablet and
twinui-fold are set up), `MODES=`, `DATASETS=` (examples/nijii-home/datasets: empty, typical,
extreme, special, put into both apps by scripts/ui-diff-seed), `GPU=swiftshader_indirect` (the
tablet and fold), `OUT=`. States beyond Home are test IDs to tap (examples/nijii-home/ui-states);
known differences go in its `accepted` list and stay out of the summary's worst Δ.

## Layout

| Path | What |
|---|---|
| `crates/twinui-dsl` | parser, checker, Rust/Swift/Kotlin emitters; golden and error tests |
| `crates/twinui-macros` | the `screen!` proc macro |
| `crates/twinui` | runtime (Rust + `android/` + `ios/`) |
| `crates/twinui-cli` | the `twinui` command: project discovery, bindings, Gradle and XcodeGen projects |
| `crates/twinui-links`, `crates/twinui-notifications`, `crates/twinui-contacts`, `crates/twinui-photos`, `crates/twinui-posthog`, `crates/twinui-haptics` | capabilities |
| `examples/notes` | the example app |
| `examples/gallery` | every element, attribute and keyword once (tests/coverage.rs holds it to the checker): building it compiles every construct the emitters write |
| `examples/nijii` | nijii (Back to Safety) on its own Rust core (`nijii-core`, a path dependency on the private rust-port checkout at ../nijii-rust): its own Cargo workspace, outside twinui's, so the repo builds without it (docs/building-nijii.md) |

## Status (2026-11-02)

nijii (Back to Safety), the whole app, is ported in `examples/nijii`: every screen a
`screen!` on nijii's own Rust core, with its analytics (PostHog). All 14 of nijii's own
Maestro flows pass against it unchanged, and so do its upgrade tests (over the KMP and
rust-port apps, and from its fixture) and drag-to-reorder gesture tests.
docs/comparisons/nijii/report.md has the visual diff against the hand-written app, the
release size and the line counts (4,406 lines of Rust against 11,285 of Kotlin and Swift).
iOS is generated but hasn't been compiled yet (the Mac was offline).

Earlier (2026-10-31), with the Notes example:

Verified on an Android 16 (API 36) emulator, built and run only through `twinui run android`:
- the screen, canvas, accessibility tree and rotation, as before
- the notification permission prompt
- a reminder delivered on time
- the ongoing countdown as a foreground service, switching to its ended text
- killing the process: the service is restarted and the pending reminder still arrives on time
- a reboot: the countdown resumes, and a reminder due while the phone was off is posted
- Stop
- Call opening the dialer with the number
- the reminder tapped with Notes in front, and after its process was killed: `on_opened` (set in
  Notes' `start`) puts it on the status line (examples/notes/flows)

The merged manifest has every permission, service and receiver from the capability crates, and
the foreground-service reason comes from twinui.toml.

Not yet:

- **iOS is unbuilt**: generated and inspected, never compiled (the Mac was offline).
- `twinui run ios`; iOS archives and signing (Android release builds, signing and icons are in).
- Images are bundled assets (`Image`) or files (`Photo`, a path or file:// URI), not URLs;
  navigation has no route parameters (the opening screen fills in the next).
