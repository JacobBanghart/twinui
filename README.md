# twinui

Write a mobile screen once in Rust (its state, its actions and its layout) and ship it as
**SwiftUI on iOS** and **Jetpack Compose on Android**, with **wgpu canvases** wherever the UI
wants custom GPU drawing. The widgets are the platform's own, so text input, accessibility,
scroll physics and the design language come from the OS instead of being re-implemented.

A prototype with one real app behind it. nijii (Back to Safety) is ported whole: about 4,400 lines
of Rust against 11,285 of hand-written Kotlin and Swift on the same core, 0.33 MB larger on arm64,
and all 14 of its Maestro flows pass unchanged on Android and on the iOS simulator
([Status](#status)). It's a consumer of twinui in its own repository; this one
is the framework. twinui has 26 elements and 7 capability crates. The app crate holds only Rust
and a `twinui.toml`; the Android and iOS projects are generated.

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
        Column(gap: 12, padding: 16) {
            Row(gap: 8) {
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

## How it differs

twinui is a compiler, not a UI layer that runs on the phone. A screen becomes ordinary Compose and
SwiftUI source when the app builds, and that source is what runs: there's no JS engine, no renderer
of its own and no view tree in Rust. What ships is a Rust library (the state and the logic), the
generated screens, and about 1,800 lines of Kotlin and Swift runtime (navigation, lifecycle, dialogs,
the canvas view and the like). The only pixels twinui draws itself are inside a `Canvas`.

As of 2026-11, and the others move:

| | You write | Who draws | On the phone |
|---|---|---|---|
| **twinui** | Rust, once | SwiftUI and Compose, generated at build time | Rust library, generated native UI |
| **Kotlin Multiplatform, native UI** | Kotlin logic, then each UI by hand | SwiftUI and Compose | Kotlin library, your two UIs |
| **Compose Multiplatform** | Kotlin, once | Compose on Android, its own canvas on iOS | Kotlin, the Compose runtime |
| **React Native** | JS or TS, once | Native views, created and updated at run time | JS engine, your bundle |
| **Expo UI** | JS or TS, once | SwiftUI and Compose, driven from React at run time | JS engine, your bundle |
| **Flutter** | Dart, once | Its own widgets, through its own engine | Engine, compiled Dart |
| **WaterUI** | Rust, once | UIKit on iOS, self-drawn on Android | Rust library and its backend |
| **Tauri** | Web UI, Rust backend | The system's WebView | Rust binary, your web bundle |
| **Electron** (desktop) | Web UI, JS | Bundled Chromium | Chromium, Node.js, your bundle |

- **Kotlin Multiplatform** is the closest in shape: a shared core under native UI. It stops at the
  logic, so every screen is still written twice, which is what twinui generates. nijii's
  hand-written Compose and SwiftUI over a shared core are 11,285 lines; on that core, its twinui app
  is about 4,400.
- **Compose Multiplatform** shares the UI too, but on iOS it draws its components on a canvas. A
  twinui screen is SwiftUI there.
- **React Native** shows native widgets as well, through a tree that JS builds and diffs while the
  app runs, and what TypeScript doesn't catch turns up there. In twinui it's a rustc error at the
  right span. **Expo UI** is the nearest thing in TypeScript: real SwiftUI and Compose, with React
  still driving them.
- **Flutter** takes the other side. It has its own implementation of every control, so an app looks
  the same on every OS version. twinui follows the OS, and that means text input, accessibility and
  scroll physics are the OS's too.
- **Tauri** is Rust behind a web UI, and **Electron** ships a browser with the app. Neither shows
  native widgets.

What that costs:

- Phones only: no desktop and no web.
- No hot reload and no previews. A change is a rebuild.
- 26 elements, and what the two platforms can't do alike is an error or a `Native`.
- One real app, not yet on a real iPhone, and seven capability crates against years of packages.

### twinui and WaterUI

WaterUI is the nearest Rust project, and from outside they look alike: an app crate that holds only
Rust, and a CLI that generates and manages the native projects. Both are pre-1.0. They part over
what happens to a view. This is WaterUI's `dev` branch in 2026-11; its 0.5.2 release still lists
Android Views.

| | twinui | WaterUI |
|---|---|---|
| A view is | input to a compiler: `screen!` becomes SwiftUI and Compose source | a Rust value, live while the app runs |
| iOS | SwiftUI | UIKit, through objc2 |
| Android | Compose, the platform's widgets | Hydrolysis: self-drawn, through HWUI `RenderNode` display lists |
| Elsewhere | nothing | macOS (AppKit); Hydrolysis on macOS, Linux, Windows and web; GTK4, experimental |
| Writing a screen | a checked DSL with one spelling per meaning | ordinary Rust functions and modifiers |
| State | a plain struct behind a lock; the native store re-reads what changed | `Binding` and `Computed`; the views that read a value update |
| Reading the UI | generated source, in Xcode and Android Studio | Rust; `water preview` renders a view to an image |

WaterUI reaches far more platforms, and a screen is plain Rust. twinui gives up both so that every
screen, on Android too, is the platform's current UI framework, in source you can open and debug.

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

### The pipeline

```
screen! ─ parse (ast.rs) ─ check (check.rs) ─┬─ rust.rs: the model, at compile time
                                             └─ lower (lower.rs) ─┬─ kotlin.rs: Compose
                                                                  └─ swift.rs: SwiftUI
```

The checker says what was written. `lower` says what it means, once, in a tree with no Kotlin or
Swift in it. The two emitters print that tree, and neither can name the checker's elements, so
Android and iOS agree by structure: what an element takes of its parent (`Fill`), the parent it sits in, the rows
around it and what it reads of them, the color a Text falls back to, what's drawn of an edge,
defaults both platforms share, which Modals go over the screen, what a component's function is, and
what can move into a function of its own. What's left in kotlin.rs and swift.rs is how each
platform spells it.

Two decisions aren't all in the tree. How many lines make a piece big is one rule (`SPLIT_LINES`),
but it counts each emitter's own lines, so a screen is cut in different places on each. What a Text
on a fill gets is worked out by the checker, because a component's use depends on it (its key, and
whether a parameter can choose a fill).

`crates/twinui-dsl/tests/lower.rs` prints every example from one tree and asserts on the tree.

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

Every element, every attribute it takes, `if`, `for`, expressions and components are in
[docs/reference/elements.md](docs/reference/elements.md). It's generated from the checker, so
it's complete and current (the editor shows the same words when hovering a view). The
elements: Column, Row, Box, Flow, Scroll, Card, Modal, Text, TextField, Button, Toggle, Picker,
Segmented, Slider, DatePicker, List, Canvas, Image, Photo, Icon, Progress, Spacer, Divider,
Native, Tabs and Tab.

A screen can declare `component Name(param, …) { … }` pieces between its impl and its view, used
as `Name(param: value, …)`. A component takes children where its body says `children`, and a
parameter written alone in its body is a named slot:

```rust
component Section(heading, open) {
    Card(padding: 0) {
        Text(heading, style: title)
        if open { Column(padding: lg) { children } }
    }
}

Section(heading: t("profile:medical"), open: expanded == "medical") {
    ProfileField(…)    // the screen's own fields, actions and rows
}
```

A use of a component with children becomes a function of its own, a `@Composable` with content
lambdas and a SwiftUI View generic over its content. Components every screen in a crate can use
go in `twinui::components! { … }` in its `src/components.rs`, a module of the crate
(`mod components;`).

Words for people can be `t("ns:key")` instead of a literal (Text, Button titles and labels,
TextField placeholders, Toggle titles, Icon and Image labels), from the catalog twinui.toml's
`[i18n]` names, which a crate that says `t()` must have: keys are checked when it compiles.

What only the platform knows is in `twinui::platform`: the app's data directory, the locale and
language, and whether the system is in dark mode (the runtime sets them at launch and when they
change), and `format_date(epoch_ms, "yMdjms")`: a date as the phone writes it, from an ICU
skeleton. twinui.toml's `start = "fn_name"` names a `#[uniffi::export] fn` the app calls once at
launch, before any screen (to open a database, install a translator). With `start-in-background =
true` it runs on a thread of its own while the first frame is prepared, and what touches the app
(the first screen, a link, a tapped notification, what Rust posts to the main thread) waits for it.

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
| `on_enter` / `on_exit` | the screen comes to / leaves the top of the navigation stack (pushed, uncovered by a pop, the first screen, its tab chosen; popped, covered by a push or another tab) | composed on top of TwinNavHost | on top of the Rust stack |
| `on_start` / `on_stop` | entered and the app in the foreground / covered, popped or the app in the background | ON_START / ON_STOP | scene out of / into `.background` |
| `on_resume` / `on_pause` | started and interactive; the shade, a permission dialog or a link pauses | ON_RESUME / ON_PAUSE | scene `.active` / `.inactive` |
| `every_second` | each second between on_start and on_stop, the first at the start | | |
| `on_back` | back (the button, the gesture) asks the screen instead of leaving | BackHandler | |

They come in order and in pairs (enter, start, resume … pause, stop, exit); rotation calls none.
Load what a screen shows in `on_enter`; use `on_start`/`on_stop` for what must stop while it
isn't seen (a countdown's in-app alerts).

Navigation is a stack in Rust (`twinui::navigation`). A screen's `#[param]` fields make a typed
route (`push(ContactRoute { id: 42 })`, checked by rustc, given to the model before `on_enter`),
and a view can be a tab bar, each tab a stack of its own:

```rust
view {
    Tabs {
        Tab(Inbox, title: "Inbox", icon: "envelope", badge: unread)
        Tab(People, title: "People", icon: "person.2.fill")
    }
}
```

A tab switched away from is covered (its top screen exits, and enters when it's chosen again), a
tap on the chosen tab pops it to its root, and Android's back leaves a tab's stack, then goes to
the first tab. With `restore-navigation = true` the navigation comes back after the OS ends the
app (docs/using-twinui.md, "Navigation").

Any element takes `id: "…"`: a Compose testTag (a resource-id for uiautomator and Maestro) and
an iOS accessibilityIdentifier.

A binding is a field, a `&self` method, a List item, or a field of a List item's record
(`note.text`). Text shows String, `Option<String>` (None as nothing), i32 and f64. Records are
structs declared in the `screen!` after the state struct; their fields are String,
`Option<String>`, bool, i32 or f64. Actions are `fn(&mut self)` or `fn(&mut self, index: u32)`.

Every element has one box, in one order from the outside in, whatever order it's written in:
margin, size, shadow, the fill and border on one `radius`, padding, content. A Card is a Column in
the `card` look, which goes on anything, so a tappable pill is the Text, not a wrapper around it:

```rust
Text(place.risk, style: small, color: error, radius: radius_sm, background: risk_wash, padding_x: sm,
     margin_bottom: xs, action: open(index), id: place.tag)
Row(look: card, gap: sm, action: open_settings) {
    Icon("gearshape", size: 18, decorative: true)
    Text(t("home:settings"), fill: true)        // nothing fills unless it says
    Icon("chevron.right", size: 16, decorative: true)
}
Box(frame: 8, radius: round, background: success)    // a dot
```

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
twinui run ios --app examples/notes          # build, boot a simulator, install, start, follow its output (a Mac)
twinui build ios --archive                   # .xcarchive + signed .ipa for devices, from twinui.toml [ios]
twinui generate ios                          # anywhere; twinui build ios needs a Mac
twinui doctor                                # this CLI vs the app's twinui, pinned versions, tools
twinui bench --compare kmp=com.example.kmp   # startup and scrolling by the OS's numbers, vs another app
```

Everything native is generated under `target/twinui/<app>/`:

- **Android**: a Gradle project. `:bindings` holds UniFFI's Kotlin. There's one module per
  capability crate, with its adapter and manifest; Android's manifest merger combines their
  permissions, services and receivers. `:app` holds the generated screens, `TwinApplication`
  (loads the library and installs each capability) and `MainActivity`.
- **iOS**: an XcodeGen project with the bindings, the screens, each capability's Swift, a
  generated `App`, the entitlements the capabilities need, and one module map for the C modules.

Unless it uses `Native`: what no element does, the app can write itself, once per platform,
and keep its state in Rust. `Native("Sparkline", values: points, level: bind(level), size: 24)`
calls `Sparkline(values = store.points, level = store.level, onLevelChange = { … }, size = 24.0,
modifier = …)` in Compose and `Sparkline(values: …, level: Binding(…), size: 24)` in SwiftUI
(arguments in the order written: Swift's memberwise init wants the View's properties in that
order). The views go in the app
crate's `android/kotlin/` (package: the app's id) and `ios/`, as a capability's native code
does; one that's missing is a CLI error showing the signature the screen calls.
examples/gallery has two (GalleryBadge, GalleryRowMark).

## Capabilities

A capability is an ordinary crate with a Rust API, a Kotlin and a Swift adapter, and a
`[package.metadata.twinui]` section. Depending on it is all an app does:

```rust
twinui_notifications::schedule(Alert { id: 1, channel: "reminders".into(), title: …, body: …,
                                      at_ms: now_ms() + 10_000, time_sensitive: true });
twinui_links::dial("+1 555 0100", |opened| { … });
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

# What goes into the app only with one of the crate's features on (twinui-http's platform-verifier).
[package.metadata.twinui.android-features.platform-verifier]
dependencies = ["org.rustls:rustls-platform-verifier:0.2.0"]
repositories = ["https://…"]
network-security = true                     # android/network-security.xml, into the config for pins
```

Native sources live in the crate's `android/` (`AndroidManifest.xml`, `kotlin/`, `res/`) and
`ios/` directories. A setting a capability needs that the app didn't give is a build error naming
the key.

| Crate | What |
|---|---|
| `twinui` | `screen!`; the runtime: current activity and intents, theme, GPU canvas (`canvas` feature) |
| `twinui-links` | `open`, `dial`, `sms`: the platform's own apps, with each platform's URL quirks; each answers whether the phone took it |
| `twinui-contacts` | pick a person from the address book with the platform's own picker; the answer comes back to a closure |
| `twinui-photos` | a photo from the library or the camera, cropped square with the platform's own screens; a temporary JPEG's path comes back to a closure |
| `twinui-posthog` | product analytics through PostHog's own Android and iOS SDKs: events, screen views and an identity; nothing is sent until `setup` runs with a project key |
| `twinui-haptics` | `play(Haptic::Warning / Error / Alarm)`: iOS's notification feedback (and the long vibration for an alarm), Android's vibrator and reject haptic |
| `twinui-http` | `send`/`get` with a callback answer: the platform's client (HttpURLConnection, URLSession) by default, or ureq + rustls (`rust` feature); certificate pins from twinui.toml, held by both clients (`HttpError::Pinning`); see docs/spikes/networking.md |
| `twinui-notifications` | channels; alerts at a time (Android: timer + wake lock + an alarm, exact if the user allows it, persisted and re-armed after restarts; iOS: notification center, time-sensitive); an ongoing countdown (Android foreground service; iOS: none yet); a tapped alert pushed to `on_opened(|id| …)` on the UI thread, in front or from a cold start |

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
scripts/ui-diff base main settings contacts-list   # …in those states too
```

The reference side is captured once per commit (cached in ~/.cache/twinui-ui-diff). The
emulator is booted if none is running and stopped afterwards; if it goes away mid-run it's
booted again and the run resumes. Options: `AVD=` (the device; twinui-small, twinui-tablet and
twinui-fold are set up), `MODES=`, `DATASETS=` (examples/nijii-home/datasets: empty, typical,
extreme, special, put into the app by scripts/ui-diff-seed), `GPU=swiftshader_indirect` (the
tablet and fold), `OUT=`. States beyond Home are test IDs to tap (examples/nijii-home/ui-states).

## Layout

| Path | What |
|---|---|
| `crates/twinui-dsl` | parser, checker, lowering, Rust/Swift/Kotlin emitters; golden and error tests |
| `crates/twinui-macros` | the `screen!` proc macro |
| `crates/twinui` | runtime (Rust + `android/` + `ios/`) |
| `crates/twinui-cli` | the `twinui` command: project discovery, bindings, Gradle and XcodeGen projects |
| `crates/twinui-links`, `crates/twinui-notifications`, `crates/twinui-contacts`, `crates/twinui-photos`, `crates/twinui-posthog`, `crates/twinui-haptics`, `crates/twinui-http` | capabilities |
| `examples/notes` | the example app |
| `examples/gallery` | every element, attribute and keyword once (tests/coverage.rs holds it to the checker): building it compiles every construct the emitters write |
| `examples/nijii-home` | nijii's Home, Settings and Contacts on stand-in data: a small app with no outside dependency, which `scripts/ui-diff` compares across commits |
| `examples/biglist` | a benchmark: a List of 100 to 10,000 records as it changes (docs/spikes/lists.md) |
| `examples/feed` | the async and networking spikes: slow work off the UI thread, and posts from a public JSON API |
| `examples/navigation` | tabs with a stack each, typed route parameters, links and restored navigation, with Maestro flows |
| `examples/capabilities` | the address book, photos, haptics and analytics, one button each: the capabilities no other example installs, so verify compiles their adapters; flows/ drives the real ones |
| `crates/twinui-dsl/tests/big-app` | a test-only app the size and shape of a real one, never built: what the splitting and component-function tests cut up |

nijii (Back to Safety) on twinui is in its own private repository:
[JacobBanghart/BackToSafety-twinui](https://github.com/JacobBanghart/BackToSafety-twinui), branch
`twinui-app`, directory `twinui/`. Its README's "The twinui app" says how it builds, runs its 14
flows and moves to a new twinui commit.

## Status

As of 2026-11-06.

nijii (Back to Safety), the whole app, is ported: every screen a `screen!` on nijii's own Rust
core, with its analytics (PostHog). All 14 of nijii's own Maestro flows pass against it
unchanged, and so do its upgrade tests (over the KMP and rust-port apps, and from its fixture)
and drag-to-reorder gesture tests. It was examples/nijii here until 2026-11-07; now it's in its
own repository (above, [Layout](#layout)), on twinui f247720.
docs/comparisons/nijii/report.md has the visual diff against the hand-written app, the
release size and the line counts (about 4,400 lines of Rust against 11,285 of Kotlin and Swift).
iOS: every example builds and runs on the simulator (`twinui run ios`), and nijii's 14 Maestro
flows pass there, with taps, VoiceOver's activate and the rest in docs/comparisons/nijii/ios.md.
`twinui build ios --archive` makes a signed .ipa (docs/using-twinui.md, "iOS").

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

- **A real iPhone**: the .ipa `twinui build ios --archive` signs hasn't been installed on one, and
  `twinui run ios` runs on simulators only. iOS's edge swipe back is unproven on the simulator.
