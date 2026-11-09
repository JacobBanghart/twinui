# Spike: lifecycle hooks, a native escape hatch, and composable size

2026-11-03, branch `spike-lifecycle`. Three pains found porting a production app (from Kotlin
Multiplatform) to twinui, each verified, prototyped and measured here. iOS could not be compiled (no Mac): the
Swift was reviewed by reading only, and everything said about iOS below is from reading the
code and Apple's documented behaviour, not from a run.

| Pain | Prototype | Commit |
|---|---|---|
| 1. Lifecycle hooks meant different things on each platform | `on_enter`/`on_exit`, `on_start`/`on_stop`, `on_resume`/`on_pause`, `every_second` between start and stop; runtime `TwinScreenLifecycle` (Kotlin) and `.twinLifecycle` (Swift); the app and Notes migrated | 5be5b76 |
| 2. No escape hatch | `Native("Name", param: value, …)`: the app's own @Composable and View; Notes' focus slider | 253c01e |
| 3. Each screen one giant composable | pieces of 40+ lines become private composables / SwiftUI Views | 1f0d852 |

---

## 1. Lifecycle hooks

### The problem, verified

What `view(on_appear:, on_leave:, every_second:)` emitted (kotlin.rs and swift.rs at 17d693c):

| Hook | Android | iOS |
|---|---|---|
| `on_appear` | `LifecycleResumeEffect`: on composition and **every ON_RESUME** | `.onAppear` + `.onChange(of: scenePhase)` to `.active` |
| `on_leave` | `LifecycleStartEffect`'s `onStopOrDispose`: ON_STOP, or leaving composition | `.onDisappear` + scenePhase `.background` |
| `every_second` | `repeatOnLifecycle(STARTED)`: only while started and composed | `Timer.publish(…).autoconnect()` + `.onReceive`: **always**, for as long as the view exists |

Two facts about the hosts make these differ more than they look:

- Android's `TwinNavHost` is an `AnimatedContent` over the top of the Rust stack, with no
  per-destination `LifecycleOwner`: only the top screen is composed, and the lifecycle is the
  activity's. A pushed screen disposes the one under it.
- iOS's `TwinNavRoot` is a `NavigationStack`: a covered screen stays alive. Its
  `@Environment(\.scenePhase)` still changes and its timer still fires.

So "on_appear" was ON_RESUME on Android (every link opened, the notification shade on some
versions, every permission dialog, a heads-up tap) and onAppear-or-active on iOS, including on
screens nobody can see. The app's hand-written Compose and SwiftUI version means something else almost
everywhere: every screen loads in `LaunchedEffect(Unit)` / `.task` (once per visit: RN's
`useFocusEffect`), and Emergency alone watches visibility, with `ON_START`/`ON_STOP` on
Android and an explicit `visible` guard on iOS.

Every use, against the reference:

| Screen (the app's port) | twinui hook | the hand-written app does | Mismatch |
|---|---|---|---|
| Home | `on_appear: appeared`, `every_second: tick` | `LaunchedEffect(Unit)` (HomeScreen.kt:90), `.task` (HomeView.swift:49); asks for notifications on `LaunchedEffect(route)` = home (App.kt:194) | Reloaded and asked again on every resume; the permission dialog closing **resumes Home**, so `ask_for_notifications` needed an `ASKING` guard against asking twice. iOS: ran on the covered Home at every foregrounding; ticked while covered (harmless; the hand-written iOS app does too) |
| Emergency | `on_appear`, `on_leave`, `every_second`, `on_back` | load in `LaunchedEffect(Unit)`; `ON_START` → `away.shown` + catch-up, `ON_STOP` → `away.left` (EmergencyScreen.kt:181-210); iOS `visible` + scenePhase guard (EmergencyView.swift:51-61, 144) | Android: the countdown re-read on every resume swallowed the 5-minute and time-up marks (fixed in 982179e with a `stopped` flag, a workaround for the hook). **iOS, still latent** (by reading; not run): with Readout pushed over Emergency, the covered Emergency's timer kept ticking, so each mark both vibrated in-app (`countdown_alert`, delivery in_app) and arrived as the notification `on_leave` had scheduled; and any return to the foreground while on Readout ran `appeared` on the covered screen: `away().shown()` cancelled the scheduled notifications and cleared `away_from`, so nothing alerted while on Readout and the catch-up on coming back was lost. Android rotation: `left` then `appeared` (schedule, then cancel) |
| Profile | `on_appear: appeared` | `LaunchedEffect(Unit)` | A resume (back from the photo picker and cropper, from the home screen) reloaded the form and dropped the edits; worked around by a `loaded` flag that each of three ways off the screen had to clear by hand (a fourth way would show stale data next visit) |
| Contacts, Places, Readout, Settings, Welcome | `on_appear: appeared` | `LaunchedEffect(Unit)` / `.task` | Reloaded on every resume (the contact picker, the dialer, a link): redundant store reads, harmless today |
| Readout | `every_second: tick` (clears "Copied" after 1.8 s) | `LaunchedEffect(copied) { delay(1800) }` | none that matters |
| Notes (examples/notes) | `on_appear: appeared` (polls `take_opened()` for a tapped reminder) | — | It does want every resume: a reminder tapped while Notes is in front only pauses and resumes the activity. On iOS a banner tapped in the foreground changes no scene phase, so it's missed there (before and after this spike) |
| The app's Home example (3 screens) | `on_appear` | `useFocusEffect` | as Contacts |

Also: on iOS, at launch `.onAppear` and a scenePhase change to `.active` can both call
`on_appear` (unverified; it depends on the phase the view first sees).

### Impact

One of these silently disabled the app's in-app countdown alerts (vibration and analytics) on
Android until 982179e, and the same screen still double-alerted and lost its catch-up on iOS.
Three workarounds (`stopped`, `loaded`, `ASKING`) lived in app code to undo the hook's
meaning, each one a trap for the next screen. Any `on_appear` with a side effect (analytics,
a permission ask, starting something) fired far more often than its author would guess, and
differently per platform.

### Options

1. **Keep one pair and redefine it** (`on_appear` = ON_START / scene out of background).
   Smallest change, fixes Emergency, but loading screens (all the others) would still reload on
   every return from the background, and the name still doesn't say which.
2. **Explicit pairs with the platform's own names** (chosen): `on_enter`/`on_exit` (the
   navigation stack), `on_start`/`on_stop` (visible: on top and the app in the foreground),
   `on_resume`/`on_pause` (interactive). Familiar to Android developers; each maps to a
   documented state on both platforms; old names become errors that say what replaced them.
3. **Lifecycle owned by Rust**: `twinui::navigation` already knows when a route reaches the
   top; the platforms would report only foreground/background, and Rust would call the hooks.
   Most testable (tests could push, pop and background without a device) and identical by
   construction, but: actions call `navigation::back()` from inside `Model::update`, so the
   hook would re-enter the same model's mutex (it needs a deferred queue), and models are
   created lazily, so Rust needs a registry before the first navigation. Worth doing later;
   the API of option 2 survives it.

### Recommendation and what's prototyped (5be5b76)

| Hook | Runs when | Android | iOS |
|---|---|---|---|
| `on_enter` / `on_exit` | the screen comes to / leaves the top of the navigation stack (pushed, uncovered by a pop, first screen / popped, covered). Not the app's foreground, not rotation | composed while `stack.last == route` | `TwinNavigation.stack.last == route` |
| `on_start` / `on_stop` | entered **and** the app in the foreground | activity ON_START / ON_STOP | scene not `.background` / `.background` |
| `on_resume` / `on_pause` | started and interactive (the shade, a dialog, a link pause) | ON_RESUME / ON_PAUSE | `.active` / `.inactive` |
| `every_second` | each second between on_start and on_stop, the first at the start | coroutine keyed on the phase | `.task(id:)` keyed on the phase |

Guarantees: per screen the hooks come in order and in pairs (enter, start, resume … pause,
stop, exit): the runtime keeps each route's phase and moves it a step at a time. On Android a
configuration change (rotation, dark mode) calls nothing: down-moves are skipped while
`isChangingConfigurations`, and the phase lives in a process-wide map, as the state lives in
Rust (a new process starts from nothing, and `on_enter` runs again, which is right: Rust's
state is new too). iOS derives "on top" from the Rust stack, not from onAppear/onDisappear,
so a full-screen cover (UIImagePickerController's camera) doesn't exit the screen; onAppear
and onDisappear only prompt a re-check.

- Runtime: `crates/twinui/android/kotlin/dev/twinui/runtime/TwinLifecycle.kt` (147 lines),
  `crates/twinui/ios/TwinLifecycle.swift` (108). Generated code is one call per screen
  (`TwinScreenLifecycle(route = "Emergency", onEnter = …, onStart = …)` / `.twinLifecycle(…)`).
- DSL: `check::Hooks`; `on_appear`/`on_leave` are errors naming their replacements; README has
  the table.
- The app: every screen `on_enter` (as its mount effect). Emergency is `on_enter: entered`
  (load), `on_start: shown` (re-read the countdown, catch up), `on_stop: left`; the `stopped`
  and `ended` fields go. Profile's `loaded` flag and its three resets go. Home's `ASKING` guard
  goes. Notes is `on_resume` (its polling needs every resume). The Home example `on_enter`.
- Tests: `a_mark_passed_while_paused_alerts_once` (replaces `a_resume_keeps_the_marks_for_the_tick`:
  a link calls no hook; the tick alerts once; stop/start doesn't alert in-app), a DSL error test
  and an emit test for the runtime call. Kotlin compiles (`twinui build android` of the
  app). **All 14 of the app's Maestro flows pass** on the emulator (5584) with the
  final build (lifecycle, split and Native together): the four emergency-* flows, profile and
  profile-photo (picker round trips keep the form without the `loaded` flag), contacts and
  contacts-import, alerts-and-calls, destinations, onboarding, readout, settings,
  settings-dev-mode. In emergency-countdown the in-app `countdown_alert`s (warning, expired;
  delivery in_app) fire across the clock links' pause/resume, without the `stopped`
  workaround; emergency-catchup's come as catch_up.

### Migration impact

Mechanical for apps: `on_appear` → `on_enter` for loading (what the app meant everywhere but
Emergency), `on_start`/`on_stop` for what must stop while unseen, `on_resume` only for polling.
The checker refuses the old names with that advice, so nothing changes meaning silently.
Behaviour changes: screens no longer reload on resume or on return from the background (as the
hand-written app); a screen whose data can change while backgrounded (none in the app; a
notification-driven inbox would) should load in `on_start` instead.

### Cost

About 260 lines of runtime (Kotlin and Swift), 90 in the DSL, and fewer lines in the app than
before (the three workarounds). Done in a few hours; the iOS half needs a Mac session to
confirm (below).

### Open questions

- **iOS, unrun**: does `.onChange(of: target)` fire on a view being popped before it's removed
  (the `.onDisappear` re-check covers it if not); the scene phase a view sees at launch; which
  presentations (fullScreenCover, UIKit `.fullScreen`) fire onDisappear (harmless now, as only
  the stack moves the phase).
- **Across screens, order isn't promised**: Android dispatches the leaving screen's disposal and
  the arriving one's effects in one frame; iOS runs two `.onChange` in an unspecified order.
  The app doesn't depend on it.
- **Inherent platform differences that remain**: Android's photo picker, contact picker and
  dialer are other activities (the screen stops); on iOS they're in-process sheets (it stays
  started). iOS's app switcher only deactivates (pause) until you leave; Android's stops.
  Multi-window/PiP: started but not resumed, on both.
- **Polling for events on resume** (Notes' `take_opened`) is the wrong shape: a pushed event
  (`twinui_notifications::on_opened(callback)`) would work in the foreground on iOS too.
  *Done (C5): `on_opened` is in, Notes uses it and no longer has `on_resume`; see
  docs/spikes/async.md, "Pushed events".*
- **The same route twice on the stack** shares one phase (and one model, as today).
- Option 3 (Rust-owned lifecycle) for device-free lifecycle tests.

---

## 2. A native escape hatch

### The problem

When an element can't do something, the only fix today is a new DSL attribute in twinui. This
round alone: `Modal(dismiss_outside:)`, `Card(border_style: dashed)`, `Card(progress:,
progress_color:)`, `Scroll(scrolled:)`, plus a haptics capability and `format_date`. Each is
right for the app and each grows every app's language; there is no way for an app to draw one
thing its own way and move on.

### Options

1. **Keep adding attributes** (status quo): consistent and checked, but every gap waits on
   twinui, and the language grows with each app's corner cases.
2. **Native views from the app crate** (prototyped): the app writes a @Composable and a SwiftUI
   View for the one thing, in its crate's `android/` and `ios/` (the layout capability crates
   already use), and the screen places it with typed state and actions.
3. **Native views from a view crate**: the same, shipped in a reusable crate with
   `[package.metadata.twinui]` (a chart library). Natural next step of 2; needs its views'
   signatures declared somewhere twinui can read.
4. **Raw code in the DSL** (`kotlin!{…}`/`swift!{…}` strings): unchecked, untoolable, and the
   screen file stops being Rust. Rejected.

### What's prototyped (253c01e)

```rust
Native("FocusSlider", minutes: bind(focus_minutes), longest: 30, label: "Focus length",
       id: "notes-focus-length")
```

| Argument | Compose gets | SwiftUI gets |
|---|---|---|
| a field, `&self` method, row item or `item.field` (any type a view binds: String, `Option<String>`, bool, i32, f64, `Vec<String>`, `Vec<Record>`) | `name: T` (`store.x`), passed again on change | `let name: T` |
| `bind(field)` | `name: T` and `onNameChange: (T) -> Unit` (the field's setter) | `@Binding var name: T` |
| an action (or `action(index)` in a row) | `name: () -> Unit` | `let name: () -> Void` |
| `"text"` / `30` | `String` / `Double` | `String` / `Double` |
| (always) | `modifier: Modifier` (its place: fill width in a column, weight in a row, `testTag` for `id:`) | `.accessibilityIdentifier` for `id:` |

- **Where the code lives**: the app crate's `android/kotlin/` (package = the app's id, so the
  generated screens call it unqualified) and `ios/`. The CLI copies them into the generated
  projects (`app/src/main/kotlin/native/`, `Sources/Native/`), beside the generated code and
  compiled with it.
- **Found early**: before building anything, the CLI checks each `Native("Name")` has a
  `fun Name` (Android) / `struct Name` (iOS) in those directories; if not, it prints the exact
  signature the screen calls, from the arguments' types:

  ```
  twinui: Native("FocusSlider") in Notes: nothing in …/examples/notes/android/kotlin declares
  `fun FocusSlider`; Notes calls

  @Composable
  fun FocusSlider(minutes: Double, onMinutesChange: (Double) -> Unit, longest: Double, label: String, modifier: Modifier = Modifier) { … }
  ```
- **Checked in Rust** like any element: the name, each argument resolved to state, `bind` to a
  field (which gets a setter), actions to `&mut self` methods; bad ones are compile errors at
  their span (`native_views_take_a_name_and_state_actions_or_literals`).
- **Example**: Notes' focus length (`examples/notes/android/kotlin/FocusSlider.kt`,
  `examples/notes/ios/FocusSlider.swift`): a Material `Slider` / SwiftUI `Slider` bound to
  `focus_minutes: f64`, which `focus()` reads. `twinui build android --app examples/notes`
  compiles it, and on the emulator it shows ("Focus length: 1 min" over a SeekBar, test ID
  `notes-focus-length`, TalkBack label "Focus length"); the model test sets the field through
  its setter and checks the countdown's length. Notes' golden shows the emitted calls. Dragging
  it on a device wasn't tried.

### What this does to "the app holds only Rust"

It becomes "holds only Rust unless it opts out, one view at a time". The state and logic stay
in Rust (a native view only reads state and calls actions or setters, so the model tests still
cover what it does), but the view itself is written twice, isn't covered by Rust tests or the
UI diff's reference, and its signature is checked only by Gradle/Xcode (the CLI's presence
check and stub soften that). That is the same bargain capabilities already make for platform
APIs; Native extends it to pixels. Each Native in an app is also a signal: two apps writing the
same one is the case for an element (option 1) or a view crate (option 3).

### Cost

About 110 lines in the DSL (checker and both emitters, with the stubs), 30 in the CLI, docs.
The example's native code is 30 lines of Kotlin and 20 of Swift.

### Open questions

- **Swift's argument order**: a memberwise init takes its labels in declaration order, so the
  View must declare its properties in the order the screen passes them (said in the stub and
  README). An explicit `init` in the View or a generated protocol could lift that.
- **Dependencies**: a native view needing a library (a chart package) has nowhere to declare
  it yet; a `[native]` section in twinui.toml (`android-dependencies`, `ios-packages`, as
  capabilities have) is the obvious shape. Resources (`android/res`) aren't copied (the app
  module's res is generated).
- **Callbacks with values** beyond `bind` (a chart's tapped point): actions with arguments
  (`fn pick(&mut self, x: f64)`) would need typed callbacks.
- **Children**: a native container around twinui elements isn't supported (it would need the
  generated content passed as a slot lambda / `@ViewBuilder`).
- **Compile-time checking of the native side**: the proc macro can't see Kotlin/Swift, so the
  check is the CLI's, not rustc's.

---

## 3. Giant generated composables

### The problem, verified

Compose's `Column`, `Row` and `Box` are inline functions, so a screen emitted as one
@Composable is one JVM method holding every layout in it. dexdump of the app's debug APK
(`twinui build android --abis x86_64`, before the split), in 16-bit code
units:

| Screen | Biggest method before | After the split | App code before → after |
|---|---|---|---|
| Profile | **40,355** (`ProfileScreen`) | 5,783 | 54,123 → 56,067 |
| Readout | **24,017** | 5,950 | 24,771 → 26,184 |
| Places | **20,984** | 7,575 | 40,310 → 41,406 |
| Contacts | **20,732** | 7,126 | 39,190 → 40,877 |
| Emergency | **20,193** | 6,498 | 31,818 → 32,952 |
| Settings | **18,986** | 4,090 | 19,223 → 20,055 |
| Welcome | 13,772 | 5,105 | 13,904 → 14,503 |
| Home | 12,727 | 2,710 | 12,947 → 13,601 |
| Appearance | 10,418 | 3,009 | 13,055 → 13,541 |
| Contact | 8,915 | 3,009 | 10,512 → 10,879 |
| Photo | 8,250 | 3,486 | 8,337 → 8,584 |
| Complete | 6,970 | 4,227 | 6,997 → 7,214 |
| Name | 6,062 | 3,009 | 7,106 → 7,345 |

ART refuses to compile any method of 16,383 code units or more (`UINT16_MAX / 4`,
`Compiler::IsPathologicalCase`, which logs "Method exceeds compiler instruction limit"), JIT
or AOT: it runs in the interpreter for the life of the app. Six of the app's thirteen screens
were past it (the logcat line seen was Emergency's: 20,177 then, 20,193 with the lifecycle
call). And a non-inline composable function is Compose's unit of recomposition: with the whole
screen in one, Emergency's per-second `timer` re-ran all 20,193 code units of it, interpreted,
every second, and Home's countdown re-ran all of Home.

### Options

1. **Split by size** (prototyped): any element or `if` branch whose emitted code is 40 lines
   or more becomes a private composable / View. Simple, needs no new information, tunable.
2. **Split at components**: keep component boundaries from the checker (they're expanded
   inline today) and emit each component once as a function with parameters. Smaller output
   when a component is used many times, but parameters need types and bindings in Kotlin and
   Swift: a bigger change; and size still needs handling for big inline trees.
3. **Split every Modal and branch** regardless of size: more, tinier functions (more call and
   group overhead), and doesn't catch big plain columns.
4. **Leave it to the platform**: no Compose or R8 setting un-inlines `Column`; not an option.

### What's prototyped (1f0d852)

- `kotlin.rs`: `piece()` emits an element (or an `if` branch) into a scratch buffer; at 40
  lines or more it becomes `private fun ColumnScope.EmergencyPart2(store: EmergencyStore)` (an
  extension of the enclosing layout's scope, so `Modifier.weight` still works), called in
  place. Pieces nest (big children go first). Not split: the root (it uses the screen's
  `modifier`) and anything inside a `for` or a List row (the row's names would need passing).
  Each piece's comment names the first test ID in it (`/** EmergencyScreen's piece with
  `emergency-timer-label`. */`).
- `swift.rs`: the same rule makes `private struct EmergencyPart2: View { var store:
  EmergencyStore; var body: some View { … } }`. A View of its own (not a computed property)
  because with `@Observable` a re-render follows what each body read: the same restart-scope
  win as Compose, and the type checker gets smaller expressions.
- **Equivalence, tested**: `split_screens_are_the_whole_screens_cut_up` emits every one of the
  app's screens whole and split, puts each piece back at its call, and gets the whole screen
  byte-for-byte (Compose and SwiftUI): same UI, same test IDs. The app splits into 90
  composables. Kotlin compiles.
- **The warning, on the emulator**: emergency-countdown with the unsplit build logged
  `Method exceeds compiler instruction limit: 20193 in void
  <app id>.EmergencyScreenKt.EmergencyScreen(…)` five times; with the split build,
  none, in it or any of the other 13 flows (whole logcat searched). All 14 flows pass with the
  split build, so the test IDs they find are all still there.
- **Recomposition** (static, from the generated code and the dex): Emergency's per-second
  `store.timer` is now read only in `EmergencyPart2` (2,405 code units, JIT-compilable), not
  in all 20,193 of `EmergencyScreen`: about an eighth of the code re-runs each second, and
  compiled. Home's countdown re-runs `HomePart2`/`HomePart3` (1,896) instead of `HomeScreen`
  (12,727). The Compose compiler's report (`composeCompiler { reportsDestination }` on the
  generated project) has all 90 pieces restartable and skippable: with strong skipping (Kotlin
  2.0.20+; the generated build uses 2.4.20) `store` is compared by instance, so a piece that
  didn't read the change is skipped when its parent re-runs.

### Migration impact

None for apps: generated code only, the same UI and IDs. The Notes golden changed only in
imports (no piece of Notes reaches 40 lines).

### Cost

About 130 lines in the emitters plus the test. Output grows 3.9% in code units (282,293 →
293,208 for the app's screens), from the functions' own group and parameter handling.

### Open questions

- **The threshold** (40 lines) is a guess that clears the limit with room (largest method now
  7,575 code units); measuring frame time or recomposition counts on a device would tune it.
- **Rows are never split**: a big row body (Contacts' reorderable rows, Places' cards) stays
  inline in its piece. Passing the row's item and index as parameters would lift that.
- **Swift type-check time** is unmeasured (no Mac); `-Xfrontend
  -warn-long-expression-type-checking` on the old and new output would show it.
- **On-device recomposition counts** (Layout Inspector or a recomposition counter) would put a
  number on the restart-scope win beyond the static proxy above.

### Since: long runs, and ART's real limit (2026-11-07)

- **ART's limit is 10,000, not 16,383.** Android 16's ART (API 36 image, ART module 360527520)
  skips any method of more than 10,000 code units for every compiler filter but `everything`
  (`HGraphBuilder::SkipCompilation`, `CompilerOptions::kDefaultHugeMethodThreshold`, dex2oat's
  `--huge-method-max`, which nothing on the image sets), and the JIT, whose filter is `speed`,
  does the same. It says nothing: only from 16,383 does `Compiler::IsPathologicalCase` log
  "Method exceeds compiler instruction limit". Seen on the emulator: the gallery's release
  GalleryScreen (15,888 code units after R8) has no compiled code after `cmd package compile -m
  speed -f` (oatdump), and no line in logcat.
- **The 40-line rule missed long runs.** The gallery's Scroll holds some 200 elements, none of
  them 40 lines, so none moved: GalleryScreen was 32,337 code units in the debug build (logged
  five times while scrolling) and 15,888 in the release one. Notes' List header (some 20) was
  4,938, under it.
- **Cut by weight, from the tree.** `Node::weight` estimates a node's own dex code units (a Column,
  Row or Box 300, an inline layout; a Text 60 and 12 an attribute; each modifier 16–64), fitted to
  dexdump of the gallery's debug build with every element a composable of its own (347 of them).
  Kotlin's emitter adds up what's written into each composable after the 40-line pieces moved,
  leaving out the lambdas Compose compiles apart (a Dialog's content, a lazy list's items, a
  FlowRow's content, a slot). A list that weighs more than `PART_BUDGET` (6,000) is cut into runs
  of consecutive elements of at most that, each a private composable (an extension of the list's
  scope, passed the rows' locals, and in a component's function its parameters and slots). An
  `if`'s branches share the budget, so nothing weighs more than the budget and an element's own
  weight. On each example's and the app's biggest composable dexdump counts 0.85–1.15 of the
  estimate (GalleryScreen: 32,337 for 36,978).
- **Effect.** The gallery's Scroll is seven runs (GalleryPart13–19). Its screen is 506 code
  units in release (1,122 debug) and its runs 537–3,268 (979–5,344 debug), all compiled (oatdump);
  the biggest method in any example's release dex is 4,300 (the gallery's `twinIcon`). No other
  example's code changes. The app's Contacts, Places and Profile are cut (their biggest
  composables, 6,898, 7,976 and a slot's 5,496, weigh past the budget), though none of the app's
  was over 10,000; its biggest is now 5,429.
- **SwiftUI** is unchanged: Swift is compiled ahead of time to native code, with no interpreter to
  fall back to and no per-function limit, and a result builder's statements are type-checked one
  at a time. Its 40-line Views stay; type-check time is still unmeasured (no Mac).
- **Scrolling and launch** barely move on the emulator (a Pixel 7 AVD, API 36, guest GPU, on a box
  shared with other work), release builds before and after. `twinui bench --scroll` (launch, then
  four flings; 10 iterations each), JIT only, one boot: frame p50 30.2 → 30.6 ms, p90 156 → 178,
  jank 31.3 → 31.9%, no difference (every 95% CI spans 0). With the Baseline Profile (the
  gallery's holds only its libraries' rules): p50 31.8 → 19.5 ms (CI +2.0 to +16.3), jank 32.0 →
  29.7%, p90 and p99 no difference; but the after run was on a freshly booted emulator (the first
  was stopped from outside), so that one is confounded. Cold launch under `speed` (`am start -W`,
  15 and 10 launches): median 1,257 → 1,283 ms, within the noise. Why so little: flinging a
  Scroll doesn't recompose GalleryScreen; its code runs at launch and on a state change, once, so
  whether it's compiled hardly shows, and these frames are the software renderer's. It shows on a
  screen that recomposes often, as Emergency's per-second timer did above.
