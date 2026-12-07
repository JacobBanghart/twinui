# How to add a capability

A capability is what the phone does beyond the screen: notifications, the address book, haptics,
HTTP. This page shows how one is built, using the seven twinui has, and what a new one has to do
to count as finished. The specs for the missing ones are in [capabilities/](capabilities/); the
order we'd build them in is in [README.md](README.md).

Read these first: the "Capabilities" section of [docs/how-it-works.md](../how-it-works.md), [docs/opinions.md](../opinions.md) (the rules
twinui enforces on purpose), [docs/versioning.md](../versioning.md) (what's public and what counts
as breaking), and the "Capabilities" section of [docs/using-twinui.md](../using-twinui.md), which
is what an app's author sees.

## What a capability is

An ordinary Rust crate with a Kotlin adapter and a Swift adapter. Nothing in twinui lists the
capabilities: the CLI finds every crate in the app's dependency tree that has a
`[package.metadata.twinui]` section (`crates/twinui-cli/src/project.rs`, `Project::load`) and
puts its native side into the generated projects. An app installs one by adding it to its
`Cargo.toml`. That's the whole install. A capability that's only in `[dev-dependencies]` (for its
types in a test fake) stays out of the app.

```
app's Rust ──► twinui_haptics::play(Haptic::Warning)          the Rust API (src/lib.rs)
                    │  PLATFORM: RwLock<Option<Arc<dyn HapticsPlatform>>>
                    ▼
               HapticsPlatform::play                          a UniFFI foreign trait
                    │  (Kotlin and Swift implement it; UniFFI calls them on the same thread)
          ┌─────────┴──────────┐
   TwinHaptics.kt          TwinHaptics.swift                   the adapters (android/, ios/)
   Vibrator, view haptics  UINotificationFeedbackGenerator
```

At launch the generated entry point installs every capability, after the runtime and before the
app's `start` (twinui.toml) and any screen:

- Android: `TwinApplication.onCreate` loads the library, then calls each `android-install` with
  the `Application` (`crates/twinui-cli/src/android.rs`, where `TwinApplication.kt` is written).
- iOS: `TwinApp.init` calls `TwinPlatform.start`, then each `ios-install`
  (`crates/twinui-cli/src/ios.rs`, `app_swift`).

The adapter's `install` hands Rust an object that implements the platform trait. When an answer
or an event comes back from the platform, the adapter calls an exported Rust function
(`contacts_picked`, `links_open_finished`, `notification_opened`).

## The file layout

```
crates/twinui-<name>/
  Cargo.toml                      [package.metadata.twinui]: how the native side goes into the app
  src/lib.rs                      the Rust API, the platform trait, the fake-driven unit tests
  android/
    AndroidManifest.xml           permissions, services, receivers, providers, <queries>
    kotlin/dev/twinui/<name>/     Twin<Name>.kt with `object Twin<Name> { fun install(application) }`
    res/                          optional: drawables, xml (a FileProvider's paths, say)
    proguard-rules.pro            optional: R8 rules for classes only native code reaches
    network-security.xml          optional, only with a feature that sets `network-security`
  ios/
    Twin<Name>.swift              `Twin<Name>.install()`, and the adapter
docs/reference/twinui-<name>.md   the reference page (none of the seven has one yet; new ones do)
examples/<app>/                   an example screen that uses it, its model tests and flows/
```

What the CLI does with each (all in `crates/twinui-cli/src/`):

| File or key | Android | iOS |
|---|---|---|
| `android/kotlin/`, `android/res/` | copied into a Gradle module of its own, `:twinui-<name>` (`android.rs`, the loop over `project.capabilities`) | — |
| `android/AndroidManifest.xml` | that module's manifest; Gradle's manifest merger puts its permissions, services and receivers into the app's | — |
| `android/proguard-rules.pro` | the module's `consumerProguardFiles`, kept by the app's R8 | — |
| `ios/*.swift` | — | copied to `Sources/twinui-<name>/`, compiled into the app's one Swift module (`ios.rs`, `generate`) |
| `name` | its section in the app's twinui.toml | the same |
| `android-namespace` | the module's namespace (default `dev.twinui.<crate_name>`) | — |
| `android-install` | `<that>(this)` in `TwinApplication.onCreate` | — |
| `android-dependencies`, `android-repositories` | `implementation(…)` in the module, Maven repositories in settings.gradle.kts | — |
| `android-placeholders` | `manifestPlaceholders[k] = <twinui.toml [name] value>` in the app's build.gradle.kts; a missing value is an error naming the key (`project.rs`, `Project::setting`) | — |
| `android-resources` | `string/<name>` and `bool/<name>` values from twinui.toml, written into the app's `res/values/twin_capabilities.xml`, which override the module's resources of those names (for `res/xml` a placeholder can't reach: an accessibility service's package list and description) | — |
| `android-drawables` | drawable → an optional key in the capability's twinui.toml section naming a file in the app crate (`.xml` vector, `.png`, `.webp`): written as the app's `res/drawable/<name>.xml` (a bitmap behind a `<bitmap>` of that name), which overrides the module's; absent leaves the module's. twinui-notifications' small icon (`[notifications] small-icon`) | — |
| `android-resources-if` | switches: an optional `true`/`false` key in the capability's twinui.toml section → `string/<name>` and `bool/<name>` resources written with raw values (`@null`, `true`) when it's true; absent or false writes nothing. twinui-accessibility's `dynamic` drops its XML's package filter this way | — |
| `android-compose` | the module gets Compose (only the runtime uses it today) | — |
| `android-cxx-shared` | `cargo ndk --link-libcxx-shared`: the NDK's `libc++_shared.so` ships beside the app's library (native C++ inside, twinui-whisper's whisper.cpp) | — |
| `android-features.<feature>` | dependencies, repositories, network-security and `permissions` (`<uses-permission>` in the app's own manifest) only when the app turns that Cargo feature on (twinui-http's `platform-verifier`, twinui-contacts' `address-book`). A permission only some of a capability's API needs goes here, not in its module's manifest, which every app would merge | — |
| `ios-install` | — | `<that>()` in `TwinApp.init` |
| `ios-frameworks` | — | `-framework` linker flags |
| `ios-entitlements` | — | each key as `<true/>` in `<App>.entitlements` |
| `ios-info` | — | `INFOPLIST_KEY_<key>` build settings from twinui.toml, and `InfoPlist.strings` per language when the value is `{ t = "ns:key" }` |
| `ios-packages` | — | XcodeGen `packages`, linked to the app |
| `ios-features.<feature>` | — | `info`: `ios-info` keys only when the app turns that Cargo feature on (twinui-contacts' `address-book` needs `contacts-reason`) |

`CapabilityMeta` is `deny_unknown_fields`, so a misspelled key is an error when the app generates.

## A worked example: twinui-haptics, file by file

The smallest capability: one function, no answer, no permission prompt, no setting.

### `crates/twinui-haptics/Cargo.toml`

```toml
[package]
name = "twinui-haptics"
description = "The phone's haptics from Rust: a warning tap, an error, an alarm buzz"
edition.workspace = true
version.workspace = true          # every crate has the workspace's one version (docs/versioning.md)
license.workspace = true

[dependencies]
log = "0.4"
uniffi.workspace = true           # exactly the workspace's UniFFI: one library, one set of bindings

[package.metadata.twinui]
name = "haptics"                                        # its section in twinui.toml (it has none)
android-namespace = "dev.twinui.haptics"
android-install = "dev.twinui.haptics.TwinHaptics.install"
ios-install = "TwinHaptics.install"
# kSystemSoundID_Vibrate, the alarm's long buzz.
ios-frameworks = ["AudioToolbox"]
```

Every key says why in a comment when it isn't obvious. That's the house style, and it's how a
reviewer checks a dependency or a framework is needed. A crate that calls `twinui::task::on_main`
also depends on `twinui.workspace = true` (twinui-links, twinui-notifications).

### `crates/twinui-haptics/src/lib.rs`

1. `//!` docs first: what it does on each platform, and a usage example. This is the reference
   until the page under docs/reference/ exists.
2. `uniffi::setup_scaffolding!();`: the crate is a UniFFI component of its own. Its Kotlin
   bindings are `uniffi.twinui_haptics.*`; its Swift bindings join the app's one module.
3. The types that cross to the platform: `#[derive(uniffi::Enum)] pub enum Haptic { Warning,
   Error, Alarm }`, each variant documented with what it is on *both* platforms. That doc comment
   is the "one meaning" contract.
4. The platform trait:

   ```rust
   #[uniffi::export(with_foreign)]
   pub trait HapticsPlatform: Send + Sync {
       fn play(&self, haptic: Haptic);
   }
   ```

5. The installed platform, a process-wide slot, and the function that fills it:

   ```rust
   static PLATFORM: RwLock<Option<Arc<dyn HapticsPlatform>>> = RwLock::new(None);

   #[uniffi::export]
   pub fn install_haptics_platform(platform: Arc<dyn HapticsPlatform>) { … }
   ```

   Locks are taken with `unwrap_or_else(PoisonError::into_inner)` everywhere: a panic elsewhere
   mustn't take the capability down with it.
6. The public API, plain Rust (not exported: the app's Rust calls it, not Kotlin or Swift):

   ```rust
   pub fn play(haptic: Haptic) {
       match PLATFORM.read()….clone() {
           Some(platform) => platform.play(haptic),
           None => log::warn!("twinui-haptics: no platform installed; not playing {haptic:?}"),
       }
   }
   ```

   With no platform installed (a host test that didn't install a fake), it logs and does nothing.
   A function with an answer answers instead: twinui-contacts answers `Pick::Failed`, twinui-links
   `false`.
7. A unit test with a recording fake (`Recorder`), which is also the template for an app's fake.

### `crates/twinui-haptics/android/AndroidManifest.xml`

```xml
<manifest xmlns:android="http://schemas.android.com/apk/res/android">
    <!-- The vibrator, for the warning and the alarm (the error is the view's own haptic). -->
    <uses-permission android:name="android.permission.VIBRATE" />
</manifest>
```

Only what the capability needs, each with a comment saying what for. VIBRATE is a normal
permission (granted at install, no prompt). One that's "dangerous" (contacts, location) also
needs a runtime request, which the app starts (Rule 2).

### `crates/twinui-haptics/android/kotlin/dev/twinui/haptics/TwinHaptics.kt`

```kotlin
object TwinHaptics {
    fun install(application: Application) {
        installHapticsPlatform(Adapter(application))
    }

    private class Adapter(private val application: Application) : HapticsPlatform {
        private val main = Handler(Looper.getMainLooper())
        override fun play(haptic: Haptic) {
            val vibrator = application.getSystemService(Vibrator::class.java)
            when (haptic) {
                Haptic.WARNING -> vibrator?.vibrate(…)            // any thread
                Haptic.ALARM -> vibrator?.vibrate(…)
                Haptic.ERROR -> main.post {                       // a View: the main thread
                    val view = TwinRuntime.activity?.window?.decorView ?: return@post
                    view.performHapticFeedback(…)
                }
            }
        }
    }
}
```

- `object Twin<Name>` with `fun install(application: Application)`: the signature
  `android-install` names.
- The bindings' names are UniFFI's Kotlin spelling: `installHapticsPlatform`,
  `Haptic.WARNING`.
- `play` runs on whatever thread called `twinui_haptics::play` (usually the UI thread, inside an
  action). What touches a View goes through the main Looper; the vibrator doesn't need to.
- `TwinRuntime.activity` is the activity in front, from the native runtime's promised surface
  (docs/versioning.md, "The native runtime a capability builds on"). An adapter may use only what
  that row lists: `crates/twinui/tests/native_runtime.rs` fails otherwise.
- API-level differences are handled here (`Build.VERSION.SDK_INT >= 29`), never in Rust.

### `crates/twinui-haptics/ios/TwinHaptics.swift`

```swift
enum TwinHaptics {
    static func install() {
        installHapticsPlatform(platform: Adapter())
    }

    private final class Adapter: HapticsPlatform, @unchecked Sendable {
        func play(haptic: Haptic) {
            DispatchQueue.main.async { … UINotificationFeedbackGenerator()… }
        }
    }
}
```

- `Twin<Name>.install()`: what `ios-install` names. Every capability's Swift shares the app's
  module, so top-level names are prefixed `Twin` and helpers are `private` or nested.
- UIKit only on the main queue.
- `@unchecked Sendable`: UniFFI's Swift wants the implementation Sendable. Guard shared state
  with a lock yourself (`NSLock` in TwinNotifications.swift and TwinPostHog.swift).

### How an app uses it

```toml
# the app's Cargo.toml
twinui-haptics = { git = "https://github.com/JacobBanghart/twinui", tag = "v0.2.0" }
```

```rust
fn time_up(&mut self) {
    twinui_haptics::play(twinui_haptics::Haptic::Alarm);
}
```

and its tests install a fake the same way the crate's own test does:

```rust
twinui_haptics::install_haptics_platform(Arc::new(Recorder::default()));
```

## The patterns beyond haptics

Most capabilities need more than a call that returns nothing. Each pattern below already exists in
a crate; copy that crate's shape.

| Pattern | Where it is | Notes |
|---|---|---|
| **A request with an answer** | twinui-links (`open`, an id per call in `OPENING`), twinui-http (`HttpAnswer`, an object per call) | Use one of these for anything that can be in flight twice. The answer runs through `twinui::task::on_main` (links). |
| **System UI that answers** (a picker, a sheet) | twinui-contacts, twinui-photos, twinui-links' `compose_text` | Android: `TwinResult` (below). iOS: find the top view controller and `present`; the delegate answers. |
| **An activity result or a permission prompt (Android)** | `TwinResult` in `crates/twinui/android/kotlin/dev/twinui/runtime/TwinResult.kt`; used by contacts, photos, notifications | Create one per contract in `install`, before any activity exists. The answer survives the activity being recreated (the camera app rotated); it doesn't survive process death. The callback runs after the app's start. |
| **A pushed event** (it happens to the app, not in answer to a call) | twinui-notifications' `on_opened` and `notification_opened` | Delivered on the UI thread through `on_main`. Events that arrive before the app sets a handler (a cold start) wait for one, under the same lock (`Opened::waiting`). Set handlers in twinui.toml's `start`. |
| **A synchronous query** | `enabled()`, `exact_alarms()` in twinui-notifications | It must return at once. iOS caches the value its async API gives (`authorized` in TwinNotifications.swift) and refreshes it on `didBecomeActiveNotification`. |
| **A setting from twinui.toml** | `android-placeholders` (notifications' `ongoing-reason`), `ios-info` (photos' `camera-reason`, `library-reason`) | Required: the CLI fails naming the key when the app hasn't given it. |
| **Work that outlives the screen** | twinui-notifications' `Alerts.kt`, `OngoingService.kt`, the receivers | Persist in the adapter (SharedPreferences), re-arm on `BOOT_COMPLETED`/`MY_PACKAGE_REPLACED`, and run receivers' work through `TwinStart.afterStart` with `goAsync()`. |
| **An SDK** | twinui-posthog (`com.posthog:posthog-android`, `ios-packages` PostHog) | Wrap it; don't expose its types. Set it up on the main thread; calls made before setup finishes wait behind it (`afterSetup`). |
| **Something only the app turns on** | twinui-http's `rust` and `platform-verifier` features, `android-features` | A Cargo feature, and native pieces only with it. |
| **Data the platform keeps reading back** | twinui-http's pins (`[[http.pins]]` → network security config and `NSPinnedDomains`) | Platform config written by the CLI (`crates/twinui-cli/src/pins.rs`) and checked when it generates. That needs CLI code; see "What the CLI can't express yet". |

## API conventions for new capabilities

The specs in [capabilities/](capabilities/) follow these, so the crates read alike.

- **Names.** Crate `twinui-<name>`, metadata `name = "<name>"`, Kotlin
  `dev.twinui.<name>.Twin<Name>`, Swift `Twin<Name>`. The trait is `<Name>Platform`, installed by
  `install_<name>_platform`. Functions the adapter calls back are `<name>_<event>` (`share_finished`)
  so they can't clash across crates.
- **Type names carry the capability's word.** iOS compiles every crate's bindings into one module,
  so two crates exporting one name is a CLI error (`crates/twinui-cli/src/ios.rs`, "two crates
  export the same type name"). That includes the app's own records and its core's types. Taken
  already: `Alert`, `Appearance`, `Backend`, `Channel`, `Config`, `DateRequest`, `Day`,
  `DialogButton`, `DialogRequest`, `Haptic`, `Header`, `HttpAnswer`, `HttpError`, `Importance`,
  `Ongoing`, `Photo`, `Pick`, `PinScope`, `PinSet`, `Request`, `Response`, `Source`,
  `TextResult`. Write `LocationFix`, `StoreProduct`, `MapMarker`, not `Location`, `Product`,
  `Marker`, which an app is likely to have.
- **No Swift keywords as `with_foreign` method names** (`open`, `default`, `init`, `self`,
  `protocol`…): UniFFI writes them quoted into the C header, which clang rejects. The CLI rejects
  them when it generates either platform (M4; `ios.rs`, `swift_keywords`). twinui-links' method
  is `open_url` for this reason.
- **An answer** is a closure: `answer: impl FnOnce(Result<T, <Name>Error>) + Send + 'static`. It
  runs once, on the UI thread, outside any action, and never before the call returns
  (`twinui::task::on_main`). So it may call `…Model::shared().update(…)`. An answer is never
  dropped silently: no platform installed, a second request while the first's system UI is up, an
  adapter that loses the request: each answers with an error.
- **One system UI at a time.** A request that shows system UI (a picker, a composer, a permission
  prompt) and keeps one answer slot has at most one in flight. A second call while it's up (a
  double tap, two screens asking) shows nothing and is answered at once, still through `on_main`,
  with `Err(Busy)`; the one that's up keeps its answer. Never the other way round: the person is
  answering the UI that's showing, which belongs to the first call. The crates that predate
  `<Name>Error` answer the second call with what "nothing happened" is in their types:
  `Pick::Cancelled` (twinui-contacts), `Photo::Cancelled` (twinui-photos),
  `TextResult::Cancelled` (twinui-links' `compose_text`), and whether notifications are allowed
  now (twinui-notifications' `request_permission`, which is what it answers when nothing was
  asked). Their tests, `a_second_…`, are the ones to copy.

  So the adapter must answer every request it was given, exactly once, however the UI ends: a
  sheet swiped away (`presentationControllerDidDismiss` on iOS), a `present` that UIKit refused, an
  activity that wouldn't start. One lost answer leaves the slot taken, and every later call is
  answered busy until the process ends.
- **An error** is a `uniffi::Enum` named `<Name>Error` with `impl Display` (as `HttpError`). These
  variant names mean the same in every crate; add the capability's own beside them:
  - `Denied`: the user (or a policy, parental controls, MDM) refused the permission.
  - `Cancelled`: the user backed out of the system UI.
  - `Unavailable`: this phone can't. No hardware, no Google Play services, an OS too old, the
    simulator, or no platform installed. Not something the user can fix in the app.
  - `Busy`: one is already showing.
  - `Failed { message: String }`: anything else, with the platform's words for the log.
- **A pushed event** is `on_<event>(handler: impl Fn(T) + Send + Sync + 'static)`, one handler
  (a second call replaces it), set in `start`. Events wait for a handler, then come on the UI
  thread, as `twinui_notifications::on_opened`.
- **A stream** (location updates) returns a handle: dropping it, or calling `stop()`, stops the
  stream, as dropping a `twinui::task::Task` cancels its work. A screen keeps it in a field.
- **A permission** is two calls: `permission() -> <Name>Permission` (synchronous, never prompts)
  and `request_permission(answer)`. The answer is the state after the prompt. When nothing was
  asked (already answered), it's the current state, still through `on_main`.
- **Records** are `uniffi::Record`s with public fields, a constructor or `Default` for the common
  case (`Request::get`, `Channel::new`, `Config::default`). Times are `i64` ms since the Unix epoch
  (`Alert::at_ms`); durations are `u32`/`u64` ms with the unit in the name (`timeout_ms`).
- **Synchronous or not.** A call is synchronous only if it's bounded and fast on both platforms
  (a Keychain read, a cached flag). Anything that waits on the user, the network or a system
  service answers through a closure.

## The rules

Each is what a reviewer checks. Where a rule comes from an accepted decision, the ID is given
(docs/decisions.md).

### 1. One meaning on both platforms, or an explicit platform-only API

A function does the same thing for the user on Android and iOS, and its doc comment says what that
is on each (`Haptic::Warning`: "iOS's warning feedback; Android's double click"). Where the
platforms really differ, the API says so in its type, never by silently doing nothing:

- An `Option` for "there's no such thing here": `exact_alarms() -> Option<bool>` is `None` on iOS.
- A `bool` or `Err(Unavailable)` for "this platform can't": `show_ongoing` returns false on iOS.
- An outcome only one platform can report gets its own variant: `TextResult::HandedOff` (Android's
  messages app doesn't say whether it sent).

Differences in *how* (URL spellings, API levels) are the adapter's business: twinui-links keeps
canonical URLs in Rust and lets each adapter translate (`sms:…?body=` vs `&body=`). This is
docs/opinions.md's "An attribute means the same on both platforms, or it's an error", applied
to the Rust API.

### 2. Permissions: asked by the app's action, never on install or launch

- Nothing prompts in `install`, at launch or as a side effect of an unrelated call. The prompt
  comes from a call the app makes when the user does something that needs it.
  `twinui_notifications::request_permission` is its own call; twinui-contacts asks inside `pick`
  because the user just tapped "pick a contact".
- The app explains first, in its own words, when the system's prompt doesn't
  (`open_exact_alarm_settings`'s doc: "Say why first: the system's page doesn't").
- The answer is typed (`Denied`, a `<Name>Permission` enum), so the app can show its own way
  forward. After a denial, the call that needs the permission answers `Err(Denied)` at once rather
  than prompting again. Android stops showing the prompt after two denials anyway.
- A settings page the user may never come back from (exact alarms, background location on
  Android 11+) is a call that returns whether it opened, not an answer: read the state again in
  the view's `on_resume`.
- On Android, ask through a `TwinResult` with `ActivityResultContracts.RequestPermission` or
  `RequestMultiplePermissions` (twinui-notifications, twinui-contacts).
- Never declare a permission the capability doesn't use. Every extra one is a question in Play's
  review and a line in the app's privacy declarations.

### 3. Errors are typed

Every way a request can end that the app might act on is a variant (the conventions above). A 404
is a response, not an error (`twinui_http::Response`), and a cancel is not a crash. Platform
exceptions are caught in the adapter and mapped, never thrown across UniFFI: as we read UniFFI, a
Kotlin exception out of a foreign trait method whose Rust signature has no `Result` reaches Rust
as an unexpected-callback error, which panics. Put `runCatching` around the risky part, as
`TwinContacts.read` does. The message in `Failed { message }` is for the log and bug reports, not
for showing to the user.

### 4. Threading: what runs where

- **The Rust API** is called from anywhere: usually an action, on the UI thread, while that
  screen's state is locked.
- **A platform trait method** runs on the caller's thread: UniFFI calls Kotlin and Swift
  synchronously. So the adapter returns at once, and hops threads itself:
  - UI work on the main thread: `Handler(Looper.getMainLooper()).post` on Android, or
    `TwinStart.post` when it needs the app's start to have finished; `DispatchQueue.main.async` on
    iOS.
  - Slow work off it: a pool (`Executors.newFixedThreadPool` in TwinHttp.kt), a coroutine, or the
    platform's own asynchronous API (URLSession, Play services' `Task`).
- **Calls back into Rust** (`<name>_finished`, `<name>_event`) may come from any thread. Rust
  routes the app's closure through `twinui::task::on_main`. Don't hold an adapter lock while
  calling into Rust.
- **The app's closures** run on the UI thread, outside any action, never before the call that
  started them returns. A closure that ran synchronously inside the action that asked would panic
  on `update()` (A4). twinui-links' `answers_wait_for_the_action_to_end` test is the one to copy.
  Where an answer belongs on another thread, say which and why in the doc (twinui-http answers on
  a background thread; a background job runs on a worker thread).
- **iOS:** UIKit and anything presenting only on the main thread. Prefer completion-handler forms
  of system APIs that UIKit must finish on main. The `async` forms return on another thread when
  the class isn't on the main actor, and UIKit then crashes ("Call must be made on main thread").
  That was d8d1ce2's notification-tap crash, explained in TwinNotifications.swift.
- **Android:** an activity result's callback runs on the main thread after the app's start
  (`TwinResult`, through `TwinStart.afterStart`).

### 5. Never block the main thread

No adapter waits on the main thread for another thread, the network, the disk past a small
read, or the user. No `runBlocking`, no `DispatchSemaphore.wait`, no `Future.get` there. A
synchronous trait method returns cached state. A capability whose platform call is slow on first
use (generating a Keystore key) warms up off the main thread, or documents the cost so the app
calls it from `start` or `twinui::task::blocking`.

### 6. Backgrounding and process death

- **Rust state dies with the process.** A closure waiting for an answer is gone when Android kills
  the app behind the camera, and `TwinResult` delivers nothing. Anything the app must hear after
  a process death comes as a pushed event or is persisted by the adapter. twinui-notifications
  persists alerts in SharedPreferences (`Alerts.kt`, `StoredAlert`) and re-arms them.
- **A cold start by the system** (a receiver, a service, a worker, a push) runs
  `Application.onCreate` first, so Rust is loaded and every capability installed before your
  receiver's `onReceive`. The app's `start` may still be running (`start-in-background`): run the
  receiver's work through `TwinStart.afterStart`, with `goAsync()` to keep the broadcast open
  (`Alerts.kt`, `BroadcastReceiver.afterStart`).
- **iOS** starts the app's process for background work through the same `TwinApp.init`, so
  installs run then too. (We believe this holds for background launches. Check it on a device
  when your capability depends on it.) What iOS keeps itself (scheduled notifications) needs no
  re-arming.
- **Say what survives.** Each function's doc comment says what happens when the app goes to the
  background, the process is killed, the phone restarts or the app is updated. Each spec's
  "Lifecycle" section is the list to answer.
- **Background limits are the platform's**, and the API doesn't promise more than the stricter
  one. If one platform gives less, say so in the type or the doc (`show_ongoing` returns false
  on iOS).

### 7. Privacy strings and store declarations

- Every iOS usage description (`NS…UsageDescription`) comes from twinui.toml through `ios-info`,
  required, and may be a translation key (`{ t = "ns:key" }`, D13h). Never ship a default string:
  App Review rejects vague ones, and iOS kills an app that asks without one.
- Android permissions that Play reviews (background location, exact alarms, foreground service
  types, `QUERY_ALL_PACKAGES`) need a reason. Where Android wants it in the manifest, it comes from
  twinui.toml through `android-placeholders` (`[notifications] ongoing-reason`). Where Play wants it
  in the Console, the reference page says so.
- The reference page lists what the capability collects or sends off the phone, for the app's App
  Store privacy labels and Play's Data safety form.
- What a capability stores stays on the phone (docs/opinions.md, "What an app keeps stays on the
  phone"): no cloud backup or sync unless the app opts in.

### 8. Versioning

The capability's Rust API, its `…Platform` trait and its `[package.metadata.twinui]` are public
(docs/versioning.md, "Capabilities"). So:

- A new capability, function or optional twinui.toml key: **Added**.
- Removing or changing a function or type, a new trait method without a default (every app's fake
  must add it: 2d25ce4 added `open_exact_alarm_settings` and the CHANGELOG lists it under
  **Breaking** for that reason), or a new required setting, permission or entitlement: **Breaking**.
- `scripts/semver-check` runs cargo-semver-checks on every crate under `crates/` against the last
  tag. A new crate is skipped until it's in a tag.
- An adapter that uses something new from `dev.twinui.runtime`, or a new name of the iOS
  runtime's Swift (`crates/twinui/ios/`), extends a promise. Add it to docs/versioning.md's
  native-runtime row in the same change, or `native_runtime.rs` fails.
- A bump of the capability's SDK (`android-dependencies`, `ios-packages`) goes under
  **Platforms** if the app doesn't see it, **Breaking** if it must change something.

### 9. What the checker and the CLI enforce, and what they must enforce for you

Already, for every capability:

- `[package.metadata.twinui]` has only known keys (`deny_unknown_fields`).
- A setting named by `android-placeholders` or `ios-info` must be in twinui.toml, or generation
  fails naming the key.
- No `with_foreign` method named with a Swift keyword (M4); no type name exported twice.
- Adapters use only the promised native runtime (`crates/twinui/tests/native_runtime.rs`).
- A twinui.toml section's keys are checked only where the CLI has code for them
  (`[[http.pins]]`). docs/opinions.md says "a key `[http]` doesn't have is an error".

What a new capability should add when it has config that can be wrong: a check in the CLI with an
error that names the key and says what's expected (`pins.rs` is the model: base64 SHA-256, at
least two pins, an expiry warning). A setting that's malformed fails the build, never the phone.

## What the CLI can't express yet

Some specs need the CLI to grow first. Each gap is referenced from the specs by its ID. Each is a
small change to `crates/twinui-cli` with tests beside the existing ones, and it should land as its
own commit before the capability that needs it.

| ID | Gap | Today | Needed by |
|---|---|---|---|
| **G1** | **Info.plist keys that aren't usage strings.** `ios-info` writes only `INFOPLIST_KEY_<key>` build settings with a string from twinui.toml, and as we understand Xcode's generated Info.plist, those work only for keys Xcode knows (the usage descriptions are among them). Arrays and dictionaries (`UIBackgroundModes`, `BGTaskSchedulerPermittedIdentifiers`, `NSLocationTemporaryUsageDescriptionDictionary`, `CFBundleURLTypes` entries, `LSApplicationQueriesSchemes`) can't be expressed. | `ios.rs` writes a partial Info.plist for the app's own keys (`CFBundleURLTypes` for `links`, `NSPinnedDomains`) | background work, remote push, location (background), sign-in (Google on iOS) |
| **G2** | **Entitlements with values.** `ios-entitlements` writes each key as `<true/>`. | `ios.rs`, the `entitlements` block | remote push (`aps-environment` = `development`/`production`), sign-in (`com.apple.developer.applesignin` = `["Default"]`), any associated domains |
| **G3** | **The iOS application delegate.** The generated `TwinApp` has no `UIApplicationDelegate`, so nothing receives `application(_:didRegisterForRemoteNotificationsWithDeviceToken:)` or `didReceiveRemoteNotification:fetchCompletionHandler:`. | `ios.rs`, `app_swift` | remote push |
| **G4** | **Views a capability ships.** `Native("Name", …)` finds views only in the *app's* `android/kotlin/` and `ios/` (`project.rs`, `check_natives`), and the generated screen calls the name unqualified in the app's package. A capability's `@Composable` in `dev.twinui.<name>` isn't found or imported. | `Native` is the escape hatch for the app's own code (C2) | maps, web view |
| **G5** | **Native arguments with values back** (C3: "callbacks with values"). A Native takes values, `bind(field)`, string and number literals, and actions without arguments (a row's index bound in). | `check.rs`, `NativeArg` | maps and web view, unless they use the controller pattern (below) |
| **G6** | **Capability pins in `twinui doctor`.** doctor prints what the CLI pins (AGP, Kotlin, Compose BOM, JNA…; `doctor.rs`), not a capability's `android-dependencies` or `ios-packages`. And `ios-packages` takes `from = "3.56.0"`, which SwiftPM reads as "up to the next major", so an iOS SDK isn't pinned exactly. | `doctor.rs`; `SwiftPackage { from }` in `project.rs` | every capability with an SDK |
| **G7** | **A FragmentActivity.** The generated `MainActivity` is a `ComponentActivity`; androidx.biometric's `BiometricPrompt` wants a `FragmentActivity`. | `android.rs`, `MainActivity` | biometrics, if it uses androidx.biometric (its spec weighs this) |
| **G8** | **A StoreKit configuration in the scheme.** Xcode's StoreKit Testing needs a `.storekit` file set on the scheme's run action; the generated XcodeGen project has no way to say so. | `ios.rs`, the project YAML | in-app purchases (testing without App Store Connect) |

Recommended shapes, for whoever builds them:

- **G1:** a capability's `ios/Info.plist` fragment, merged into the partial Info.plist the way
  `android/AndroidManifest.xml` is merged by Gradle. Values written `$(twinui:<key>)` come from
  the capability's twinui.toml section, required, as `ios-info` does.
- **G2:** `ios-entitlements` also takes a table, `{ "aps-environment" = "development" }` or
  `{ "com.apple.developer.applesignin" = ["Default"] }`, with a twinui.toml setting allowed as a
  value. A release build may need a different value from a debug one, so fit the shape to the
  `[ios]` signing settings and `build ios --archive`.
- **G3:** a generated `TwinAppDelegate` (`@UIApplicationDelegateAdaptor`) that forwards the
  delegate calls to a list capabilities register with (`ios-delegate = "TwinPush.delegate"`).
- **G4:** `android-views = ["TwinMap"]` and `ios-views = ["TwinMap"]` in the metadata. The CLI
  checks a screen's `Native("TwinMap", …)` against those too, and imports the capability's
  package into the generated Kotlin. The module needs `android-compose = true`, which exists.
- **G5:** see C3. The controller pattern below avoids needing it.
- **G6:** doctor lists each capability's dependencies and packages, and `ios-packages` takes
  `exact = "…"` (XcodeGen's `exactVersion`).
- **G8:** twinui.toml `[store] storekit-config = "…"`, written into the scheme's run options
  (XcodeGen's scheme `storeKitConfiguration`, as far as we know: check its docs). It goes next to
  the scheme and signing settings `[ios]` already writes.

### Capabilities that are views: the controller pattern

A map or a web view is a view on the screen, not a call. twinui has no way for a capability to add
an element: elements live in twinui-dsl (`check.rs`, `lower.rs`, `kotlin.rs`, `swift.rs`), and a
map SDK in the core would weigh on every app. What's needed is G4, plus this pattern, which works
with today's `Native` arguments:

- The screen places the view by name with scalar arguments only:
  `Native("TwinMap", map: "home", height: 240, label: "Places near you")`.
- Everything else goes through the capability's Rust API, keyed by that name. The app calls
  `twinui_maps::set_markers("home", markers)` in an action and `twinui_maps::on_select("home",
  |id| …)` in `on_enter`.
- The capability's Rust tells the adapter (`MapsPlatform::markers_changed(map, markers)`). The
  adapter keeps observable state per name: a Compose `mutableStateMapOf`, an `@Observable` in
  Swift. The view the capability ships reads it. User input goes from the view to Rust through
  the capability's exported functions (`maps_selected(map, id)`), and then to the handler on the
  UI thread.
- Unit tests drive it with a fake platform, as with any capability: what the app set and what a
  tap does are plain Rust.

The cost is that the view's state lives in the capability, not in the screen's struct, so a
screen re-sends it in `on_enter`. G5 (C3) would let a later version bind it to the screen's
fields; until then the maps and web view specs use this pattern.

## Testing a capability

1. **The crate's unit tests** (`cargo test -p twinui-<name>`), with a fake platform:
   - Every public function through the fake: what reached the platform, and what came back.
   - The answers' thread and timing: the closure doesn't run before the call returns, and runs
     after `twinui::task::settle()` (which runs the UI thread's queue on the test's thread).
     twinui-links' `answers_wait_for_the_action_to_end` and twinui-notifications'
     `taps_come_on_the_ui_thread_and_wait_for_a_handler` are the ones to copy.
   - A fake that answers from another thread, after returning, as iOS does (twinui-links'
     `Recorder::open_url`).
   - No platform installed: it answers an error, doesn't hang.
   - The platform is a process-wide global, so tests that install one take a `static SERIAL:
     Mutex<()>` (twinui-links' tests, examples/notes/tests/model.rs).
2. **An example's model tests**, in `examples/<app>/tests/`: the screen's actions with a fake
   installed, asserting what the app asked the phone to do and what the screen shows after
   (examples/notes/tests/model.rs, `mod capabilities`).
3. **The build checks** (`scripts/verify`):
   - `rust`: `cargo test --workspace`.
   - `swift`: `scripts/swift-check-linux` parses every `crates/*/ios/*.swift`, syntax only. Code
     that imports UIKit is typechecked only by Xcode (`scripts/verify ios` on a Mac).
   - `android`: builds every example with Gradle. **The Kotlin adapter is compiled only if an
     example depends on the capability.** Without one, nothing compiles it.
   - `semver`: `scripts/semver-check`.
4. **A Maestro flow on both platforms**, in `examples/<app>/flows/<name>.yaml`, one file with
   `runFlow: when: platform:` blocks where the system UI differs (examples/notes/flows are the
   model; their header comments say why each platform step is there). Run it with
   `mise exec maestro@cli-2.11.0 -- maestro --device emulator-<port> test -e OUT=target/<app>
   examples/<app>/flows/<flow>.yaml` after `twinui run android --app examples/<app>`. A flow
   proves the real adapter: the prompt, the system UI, the answer reaching the screen, and a
   process death where it matters (`killApp`, as reminder-killed.yaml).
5. **What needs a real device or account**, each spec says, with how to test it without one: a
   fake for CI, the simulator's or emulator's own tools (`simctl push`, `adb emu geo fix`), a
   sandbox account.

## Definition of done

A capability is finished when all of these hold. Copy the list into the PR.

- [ ] `crates/twinui-<name>/` in the layout above; metadata keys each commented with why.
- [ ] The Rust API follows the conventions; every public item has a doc comment that says what it
      does on each platform and what survives backgrounding and process death.
- [ ] Unit tests with a platform fake: each function, answers on the UI thread and never before
      the call returns, no platform installed, errors.
- [ ] The Kotlin adapter and the Swift adapter, using only the promised native runtime.
- [ ] Permissions asked only by the app's action; usage strings and Play reasons from twinui.toml,
      required.
- [ ] Any CLI gap it needs (G1–G8) built first, with tests in `crates/twinui-cli`.
- [ ] An example in `examples/` that uses it (a screen, model tests with a fake), so
      `scripts/verify android` compiles the adapter. New capabilities go in the shared
      examples/capabilities rather than an app each: each app costs a Gradle build in every
      verify.
- [ ] A Maestro flow for that screen that passes on the Android emulator, and on the iOS
      simulator when a Mac is available (say so if it couldn't run there).
- [ ] `scripts/verify rust swift android semver` passes; `scripts/verify ios` too, on a Mac.
- [ ] `docs/reference/twinui-<name>.md`: what it does on each platform, the API, the twinui.toml
      keys, permissions and store declarations, what it collects, what survives what, and how to
      test an app that uses it.
- [ ] A row in the capability tables of README.md, docs/how-it-works.md and docs/using-twinui.md,
      and a CHANGELOG entry under **Added** (and **Breaking** for anything that changes an
      existing API).
- [ ] Its SDK versions pinned exactly and shown by `twinui doctor` (G6).
- [ ] The spec's acceptance criteria all checked, or the PR says which aren't and why.

## Known inconsistencies in today's crates

Don't copy these. Each is a candidate for a small fix of its own.

- **No `<Name>Error`.** twinui-contacts, twinui-photos and twinui-links' `compose_text` answer
  with an enum of outcomes (`Pick`, `Photo`, `TextResult`) that has no `Busy`, so a second call
  while one is showing answers `Cancelled` (see "One system UI at a time"); twinui-notifications'
  `request_permission` answers a `bool`. A `Busy` variant would break every app's `match` on
  them (Breaking, docs/versioning.md), so the fix that stopped dropping the first answer used what
  the types already had.
- **No reference pages.** None of the seven has a docs/reference page.
