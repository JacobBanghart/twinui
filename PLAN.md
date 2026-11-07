# twinui plan

The state of record for closing the gaps in README.md's Status. Work top to bottom; tick an item
only when its "done when" holds and is committed. The scheduled auto-resume job reads this file.

nijii moved to its own repository on 2026-11-07 (CHANGELOG.md, Maintainers): the items about it
are history. The examples/nijii paths and scripts/nijii-* commands they name are in git as of
f247720, and in JacobBanghart/BackToSafety-twinui (branch `twinui-app`, `twinui/`) from then on.

## Rules for every run (including unattended ones)

- The scheduled auto-resume job is retired (2026-11-02): the nijii port is done (PR #1). Don't
  re-enable it; interactive sessions no longer toggle it.
- Start with `claude-usage`; if it exits 2 (5-hour ≥ 90% or 7-day ≥ 85%), stop.
- If `git status` shows uncommitted changes, a run was cut off (usage limit): read the diff,
  finish or discard it, and only then go on.
- If the only unticked items need the Mac and it isn't reachable, reply in one line (usage,
  Mac unreachable) and stop: nothing else to do.
- Before starting an item, check whether the Mac is reachable
  (`ssh -o ConnectTimeout=5 -o BatchMode=yes jacob@10.1.0.17 true`). If it is, do item 0 first.
- One item at a time: build, test (`mise exec -- cargo test --workspace`), verify on the emulator
  where the item says so, update README.md's Status, tick the item here, commit (local only;
  never push).
- Goldens change only when the change is intended: `TWINUI_BLESS=1`, and say why in the commit.
- Devbox load: one emulator at most (`-gpu guest`, port 5580, low priority), and check
  MemAvailable before booting it. Always stop it at the end of the run
  (`adb -s emulator-5580 emu kill`). See the memory file devbox-parallel-load-budget.
- A real product decision (one with several reasonable answers that changes the app author's
  experience) goes under "Questions for the owner" below, not into code. Then move on to the
  next item.
- Record what you learn in the item's notes, so the next run doesn't redo it.

## Items

- [ ] **0. iOS builds and runs** (needs the Mac).
  `twinui build ios` on the Mac builds Notes for the simulator, and the app runs: screen,
  canvas, VoiceOver labels, reminder, links. Add `twinui run ios` (simctl boot, install,
  launch). Fix what the first compile finds in the generated Swift and the adapters.
  *Done when* Notes runs in the iOS simulator through `twinui run ios`, with a screenshot.
  Notes: the Mac is `jacob@10.1.0.17`, a laptop that sleeps (see nijii memories for the
  remote workflow: rsync the repo, `zsh -lic` for mise).

- [x] **1. Scrolling: Scroll container, and List headers.**
  `Scroll { … }` (ScrollView / Column.verticalScroll) for screens without a list. For screens
  with one, a `header { … }` block in List scrolls with the rows (SwiftUI List section /
  LazyColumn `item {}`), so nothing is cut off. The checker rejects a List inside a Scroll
  (Compose forbids nested lazy scrolling in the same direction). Notes moves everything above
  its list into the list's header.
  *Done when* Notes in landscape on the emulator scrolls to every element; goldens and error
  tests cover it.
  Done 2026-10-31: a header's elements get a Column parent (weights inside a lazy item have
  no bounded height; Spacer there does nothing). Scrolling the canvas out of view didn't
  detach it (Compose kept the header item composed); rotation detaches and re-attaches it. After rotation the focused field brings the
  keyboard back up (Compose keeps focus): expected, not a bug.

- [x] **2. Canvases render on demand.**
  `Canvas(animate: <bool binding>)`: Rust draws when `animate` is true, the uniforms or the size
  changed, or it's the first frame. `render` returns whether more frames are wanted. The
  native loop stops asking for frames when nothing animates (Compose frame loop suspended;
  CADisplayLink paused) and resumes when the store sees a change. Notes animates only while
  there are notes and it isn't paused.
  *Done when* the paused Notes app's CPU on the emulator is near idle (it was ~86% of a core),
  and unpausing resumes the orbits.
  Done 2026-10-31: app CPU over 5 s on the emulator: no notes ~0%, orbiting ~91% (software
  GPU), paused ~3% (incl. the tap and one redraw), unpaused ~84%. A frame the surface couldn't
  draw (reconfigured) keeps the loop going until it's drawn. iOS side (CADisplayLink paused,
  gate unpauses) is written but not compiled.

- [x] **3. Fine-grained change notification.**
  `changed(names: Vec<String>)`: the model compares each exported value (fields and getters)
  before and after an action, and names only those that changed. The stores re-read only those.
  *Done when* a Rust test shows typing a character reports only `draft`, and an add reports
  `draft`, `notes` and the getters that changed; goldens updated.
  Done 2026-10-31: a generated `<Name>Snapshot` of every shown value is taken before and after
  each action; the observer gets the names that differ (possibly none: canvas gates still open,
  since a canvas may read unshown state). `changes_name_only_what_changed` in
  examples/notes/tests/model.rs. Checked on the emulator: typing, add, pause.

- [x] **4. Tap-to-open, used.**
  Notes shows "Opened from reminder" when launched or resumed from its reminder. That needs an
  appear/foreground hook in the DSL (`view(on_appear: method)`) that runs when the screen shows
  and when the app comes back to the front.
  *Done when* tapping the reminder in the emulator's shade opens Notes showing it.
  Done 2026-10-31: `view(on_appear: action)`; Compose runs it in LifecycleResumeEffect (first
  composition and every resume; the app module depends on lifecycle-runtime-compose), SwiftUI
  on appear and when scenePhase becomes active (may run twice at launch: keep it idempotent).
  Verified from the background (onNewIntent). Not verified: a cold start from the tap.
  Open issue, not reproduced: once, a reminder scheduled after the first permission dialog was
  dismissed with Home (then a second dialog allowed) never showed; the alarm fired and the
  pending store was emptied, but nothing was posted or logged. A clean repro (revoke, schedule
  during the dialog, allow) posts on time. If it recurs, log in Alerts.post.

- [x] **5. More types.**
  `Option<String>` (Text shows nothing for None), numbers shown in Text (`i32`, `f64`, via
  `format`), and records: `#[twinui::record]` structs as List items (`Vec<Item>`, with
  `item.field` in rows), exported as UniFFI records.
  *Done when* Notes keeps each note as a record (text and created time) with the time shown in
  each row; goldens and error tests cover it.
  Done 2026-10-31: records are structs declared in the screen! after the state struct (the
  macro and the CLI both see them; no separate attribute). Their fields: String,
  Option<String>, bool, i32, f64. Missing Clone/PartialEq/Debug derives are added, plus
  uniffi::Record. Rows bind `note.text`. Text shows Option as "" when None, numbers via
  toString / String(). Layout rule added: in a row the first Text/TextField fills, the rest
  keep their natural width. Notes' time is UTC ("HH:MM UTC"): local time needs a time-zone
  source, a capability for later.

- [x] **6. Navigation.**
  Several screens, and a route table in `app!` or twinui.toml. Actions navigate
  (`twinui::navigate(Route::X)` / `back()`). SwiftUI NavigationStack, Compose NavHost, with the
  system back gesture and the predictive back. State per screen stays in Rust.
  *Done when* Notes has a note-detail screen opened from a row, back works by gesture and
  button on Android, and the route state survives rotation.
  Done 2026-10-31: the stack is in Rust (twinui::navigation: push/back/stack, exported to the
  hosts; twinui now uses UniFFI itself). Every screen is a route named after it
  (`Screen::ROUTE`). Models are process singletons (`Model::shared()`, which the stores use);
  `Model::shared().update(…)` changes another screen's state and panics with a message if
  called from that screen's own action (it would deadlock). `List(on_select: action)` makes
  rows tappable. Android: generated TwinNavHost (AnimatedContent + BackHandler). iOS:
  generated TwinNavRoot, a NavigationStack bound to the stack (swipe back pops it in Rust);
  not compiled. Predictive back's preview animation isn't wired (BackHandler, not
  PredictiveBackHandler). No route parameters: the opening screen fills in the next one's
  state.

- [x] **7. Release builds, signing, icons.** (Android; iOS archives wait for the Mac, item 0)
  `twinui build android --release`: R8 with the keep rules JNA and UniFFI need, signing from
  environment variables named in twinui.toml, an AAB too. An app icon from `assets/icon.png`:
  Android adaptive icon and iOS AppIcon set. The same for iOS archives, when the Mac is there.
  *Done when* a release APK of Notes installs and runs on the emulator, and its size is
  recorded in README.
  Done 2026-10-31 (Android): `--release` builds an R8-shrunk APK and an AAB; keep rules for JNA,
  uniffi.** and native methods are generated; the release APK runs (add, open, back) with no
  crash. Signing: TWINUI_KEYSTORE / TWINUI_KEYSTORE_PASSWORD / TWINUI_KEY_ALIAS /
  TWINUI_KEY_PASSWORD, else the debug key with a warning (fixed names; twinui.toml-named
  variables weren't needed yet). Icon: assets/icon.png → adaptive icon inset 16.7% on
  `icon-background` (twinui.toml), and an iOS AppIcon set (not built). Workspace release
  profile: thin LTO, stripped. Sizes (Notes, with the wgpu canvas): APK 14.2 MB for arm64 +
  x86_64, AAB 8.6 MB; libnotes.so 5.9 MB arm64; classes.dex 2.4 MB.

- [x] **8. Images.** (bundled assets; file-path and URL sources not done)
  `Image(source: …)`: a bundled asset (from the crate's `assets/`), a file path, or a URL, with
  the content mode and an accessibility label required (or `decorative`).
  *Done when* Notes shows its icon in the header with a label, on Android.
  Progress 2026-10-31 (run cut short at 89% usage): committed the DSL and CLI part:
  `Image(asset: "file.png", label: … | decorative: true, size, shape: square|rounded|circle)`,
  assets checked at compile time (exists, png/jpg/webp), bundled by the CLI as drawable
  `twin_asset_<stem>` / image set of the same name; Notes' header shows its icon. Tests and
  goldens pass. Checked on the emulator 2026-10-31 15:36: the header icon shows (rounded, 40 dp)
  and TalkBack reads "Notes icon"; the APK carries drawable twin_asset_icon. File-path and URL sources are not started (later, separate item
  if wanted).

- [x] **9. UI-to-UI comparison harness.**
  `scripts/ui-capture <apk> <dir>` drives a fixed scenario (launch; three notes, orbits paused;
  landscape) and saves a screenshot plus the accessibility tree per state;
  `scripts/ui-compare <before> <after> <out>` makes before | after | changed-pixels images, the
  share of pixels changed (status and nav bars excluded), and a TalkBack diff.
  Done 2026-10-31: first commit vs HEAD in docs/comparisons/notes-first-vs-head/: launch
  10.7%, three notes 12.3%, landscape 19.4% changed. Expected changes only (icon, button row,
  Latest line, row times, shorter canvas shifting everything below). Landscape confirms item 1:
  before, "Pause orbits" and the buttons weren't on screen at all. The baseline APK is
  /tmp/twinui-compare/baseline-6725dc9.apk (rebuild from 6725dc9 if gone).

- [x] **10. Styling, for nijii's screens.**
  What docs/sketches/nijii_home.rs needs and the DSL lacks: design tokens (colors, spacing,
  type scale) from a file in the app crate; Card (background, border, radius, shadow) and
  Pressable (a tappable container read as one element with a combined label); test IDs
  (Compose testTag / accessibilityIdentifier, so nijii's Maestro flows find elements); text
  options (weight, letter spacing, uppercase, max lines); Icon by name; `component!` for
  reusable pieces; `if`/`for` inside views.
  *Done when* the Home sketch compiles as a real screen! (adjusted to the syntax actually
  built) and renders on the emulator.
  Part 1, done 2026-10-31: `id:` on any element (Compose testTag, exposed as resource-id via
  testTagsAsResourceId in the generated activity; iOS accessibilityIdentifier); `Card(padding,
  spacing, radius, action:)`, bordered and rounded, and with an action tappable and read as one
  element; Text `weight:`, `upper: true`, `lines:`; `if cond { } else { }` on a bool field or
  `&self -> bool` method (with `!`). Checked on the emulator: resource ids, uppercase status,
  the "Newest note" card opening the note.
  Part 2, done 2026-11-01: design tokens in the app crate's theme.toml ([spacing], [radius],
  [colors] with light/dark, [text] size/line/weight). Lengths take a number or a
  spacing/radius token; Text `color:` and `style:` take tokens; Card `background:`,
  `border:`, `shadow:`. Every name is checked at compile time (the proc macro reads theme.toml
  like shaders; it and the screen's assets are include_str!/include_bytes!-tracked so cargo
  rebuilds on change). The CLI generates Tokens.kt / Tokens.swift. Checked on the emulator in
  light and dark mode.
  Part 3, done 2026-11-01: `Icon("sf.symbol.name", size, color, label | decorative)`, 30 SF
  Symbols names mapped to Material core icons (check.rs ICONS; the app depends on
  material-icons-core 1.7.8, outside the BOM); `for item in items { … }` over a Vec<String> or
  Vec of records, laid out by the parent (not lazy). Checked on the emulator: the card's
  chevron, NoteDetail's "Other notes".
  Part 4, done 2026-11-01: `component Name(param, …) { … }` inside a screen! (after the impl,
  before the view), expanded inline where used: each parameter is replaced by the argument
  (values, actions incl. `f(index)`, conditions, `for` lists, path items), so errors point at
  the call site; components may use components (not themselves); `id:` wraps the expansion.
  Screen-local only: sharing components across screens needs the macro to see other files
  (later, if wanted).
  Part 5, done 2026-11-01: examples/nijii-home is nijii's Home as a real screen! with nijii's
  tokens (theme.toml from spec/design-tokens.json) and a local sample() standing in for its
  store. It renders on the emulator (docs/comparisons/nijii-home/twinui-home.png) with every
  Maestro test ID (home-profile, home-start-emergency, home-contacts, home-places,
  home-readout, home-settings). Building it found a bug, fixed: a method used twice (a
  component in both branches of an `if`) was reported as a name collision. Added Card
  `rigid: true` (natural size in a Row). Known gaps, marked "gap:" in its src/lib.rs: a
  per-second tick, the emergency button's sweep fill, a background behind Text (emoji
  circle), the photo and its badge, navigation targets; also no screen background token (the
  screen shows Material's surface, nijii's is white).

- [x] **11. nijii Home: generated vs hand-written.**
  A scratch app crate on nijii's rust-port core (branch rust-port, `core/`) with the Home
  screen from item 10; the hand-written rust-port Android app built as is. Same data in both
  (seed a profile, two contacts, an active emergency), screenshots and accessibility trees
  through a Home scenario (ui-capture generalized: scenario per app), compared with
  ui-compare. Use nijii's emulator scripts and its load budget.
  *Done when* docs/comparisons/nijii-home/ has the report, with each difference listed as
  "twinui can't express it", "generator bug" or "acceptable", and what fixing each would take.
  Part 1, done 2026-11-01: the generated Home vs nijii's light `home` golden (the reference
  the hand-written app is gated against), same data. docs/comparisons/nijii-home/report.md:
  12.7% → 10.7% pixels changed after fixing two generator bugs it found (theme text styles
  shadowed by built-ins of the same name; rigid Cards' contents filling the row) and adding
  Card padding_x/padding_y. What's left is classified there: vertical spacing (tuning), and
  can't-express gaps (overlays/badge, letter spacing, Image from a file, a sweep fill, a
  per-second timer). Left for this item: build the hand-written rust-port Android app, put it
  through a Home scenario with ui-capture (onboard Margaret Smith + one contact, as nijii's
  maestro/states/home.yaml does) to diff its accessibility tree against the generated one;
  then tick.
  Done 2026-11-01 another way: the hand-written reference is nijii's Compose app (kmp/androidApp,
  the shipped one), not rust-port. scripts/ui-diff diffs its TalkBack tree on every run (items
  12–14): the differences are the hand-written app's icon-font glyphs exposed as text and its
  emergency button's single description; classified in the report.

- [x] **12. Validate nijii Home more widely, against the hand-written Compose app.**
  The reference is nijii's `kmp/androidApp` (built by nijii's `maestro/build-android.sh`,
  captured by its `maestro/capture.sh`), not the RN golden: both sides are Compose. Close the
  two gaps the light capture showed: letter spacing (Text `tracking:` and in theme text styles)
  and overlays (a `Stack(align:)`, for the profile's pencil badge). Then capture light, dark and
  large-text on both, and diff layout, pixels and the accessibility tree.
  *Done when* docs/comparisons/nijii-home/ has all three modes with each remaining difference
  classified.
  Notes: the emulator image has the RN-signed nijii installed; `adb uninstall
  com.backtosafety.app` first (the AVD is read-only, so it comes back next boot). The light
  run (2026-10-31): layout within 1.1 dp; pixels 3.3% (hand-written vs twinui), mostly text
  rendering the hand-written app tunes to RN (AppTheme.kt rnTextStyle, RnModifiers.kt).
  Done 2026-10-31: Text `tracking:`, `Stack(align:)` (ZStack / Box), Card `border_width:`; the
  badge and letter spacing are in. `scripts/ui-diff nijii|base <ref> [states]` is the one
  command for these comparisons (README "Visual diffs"); the reference is cached per commit.
  Light 3.2% / dark 2.6% / large text 10.9%, all classified in the report: large text differs
  because the hand-written app copies RN's per-value non-linear line heights, while Compose
  keeps them proportional (em gives the same as sp). A scheduled run killed the emulator under
  an interactive session: the task now skips while ~/github/twinui/.interactive is < 3 h old.

- [x] **13. More nijii screens, and data from empty to unreasonable.**
  Port nijii screens that need nothing twinui lacks (start with settings, contacts-list,
  readout) as screens in examples/nijii-home, and compare each with the hand-written app's
  capture of the same state (maestro/states/<state>.yaml) in all three modes.
  *Done when* each is in the report with differences classified, and generator bugs found are
  fixed.
  Every state is captured with each dataset in examples/nijii-home/datasets (empty: a one-letter
  name; typical; extreme: 120-char name, 60 contacts, 2,000-char notes, 90-char unbroken words;
  special: emoji and ZWJ sequences, RTL, CJK, combining marks, full-width, zero-width, newlines,
  HTML/SQL-looking text, padded spaces). scripts/ui-diff-seed writes them into the hand-written
  app's Room database (adb root; google_apis image) and into twinui's files dir.
  Part 1, done 2026-11-01: datasets, seeding, ui-diff states by tapping test IDs
  (examples/nijii-home/ui-states). Home with every dataset (light): all bounds within 1.9 dp
  after adding `Divider` (the info card's rule) and the info labels' tracking, which only the
  data showed. Both apps render every special case the same way (emoji, RTL, ellipsis).
  Part 2, done 2026-11-01: Settings (light, typical/special): every test ID within 1.2 dp,
  5.4% pixels. Added: Row/Text `align: center`, theme text `tracking` and `font_padding`
  (TextView's includeFontPadding, which RN and nijii's natural-height text use), an error when a
  component parameter shares a theme token's name (it silently replaced `style: title`; it
  also caught two latent ones in Home), `trash.fill`. Seeding fixes: create the app's dirs as
  the app, and label files with the app's own SELinux context (restorecon picked stale
  categories after a reinstall, so the app was denied its database and showed onboarding).
  ui-diff-capture scrolls to a test ID below the fold. Left as gaps: alerts (delete, copy),
  applying the theme choice, the system's dark mode in Rust, icons outside Material core
  (paintbrush). Acceptable: twinui keeps Android's 48 dp minimum touch target (nijii turns it
  off to copy RN), so the back button's bounds are 48×48; an emoji's fallback font makes its
  line taller in Compose (the theme options' labels sit ~4 dp lower).
  Part 3, done 2026-11-01: Contacts (rows, alert badges over the card edges via Stack, call/edit
  circles, Add/Import, the empty state). Added: `id:` bound to a String (per-row IDs),
  `if item.field` on a row record's bool, Material's extended icons only when a screen uses one.
  Done 2026-11-01: the full matrix (3 screens × 4 datasets × 3 modes) in
  docs/comparisons/nijii-home/matrix, classified in the report. Neither app breaks on any data.
  ui-diff-capture retries a state once (a busy emulator drops a dump now and then) and says
  which state failed. Readout isn't ported: it opens from an emergency in progress (the
  per-second timer is a gap); later, with the emergency screen.
  A scheduled run stopped the emulator under this interactive session (the 60-minute lock was
  fresh); interactive sessions now disable the scheduled task while they work and re-enable it
  at the end.

- [x] **14. Device sizes.**
  The same comparisons on a small phone, a tablet and a foldable (new AVDs; one emulator at a
  time), as well as the Pixel 7.
  *Done when* the report has each size, and twinui and the hand-written app agree on each.
  Done 2026-11-01: AVDs twinui-small (small_phone, 720×1280, RAM 2 GB), twinui-tablet
  (pixel_tablet), twinui-fold (pixel_fold, open), all API 36 google_apis; nijii-pixel7. The full
  matrix on each in docs/comparisons/nijii-home/devices/<avd>; light/dark within ~1–2 dp
  everywhere (1 dp at 2× density). Fixed on the way: edge to edge (scroll content runs on
  under the navigation bar), the empty Contacts spacing, and the harness (fold screenshots,
  all-or-nothing states, resume, retries after an emulator dies, adb time limits). Tablet and
  fold need GPU=swiftshader_indirect; they still drop out now and then, which ui-diff rides out.

- [x] **15. Build size.**
  twinui's nijii APK/AAB vs the hand-written app's release build, both R8-shrunk, broken down
  (native libs, dex, resources), and what twinui could shed.
  *Done when* the numbers and the breakdown are in the report.
  Done 2026-11-01: report.md "Build size". Per ABI: twinui's 3-screen example ~2.0 MB (Rust
  0.76, JNA 0.18 native + 0.10 dex, bindings 0.09 dex), the hand-written app ~4.8 MB (mostly
  SQLite and images). Sheddable: opt-level "s" + fat LTO + 1 codegen unit cuts the Rust library
  18% (an app's workspace choice); JNA only with a JNI backend for UniFFI.

- [x] **16. The whole nijii app in twinui: foundation.**
  The owner's goal (2026-11-01): port all of nijii's rust-port app (~/github/nijii-rust, a
  worktree of nijii-app's `rust-port` branch: `core/` is the Rust core, `android/` 6.2k lines of
  Kotlin and `ios/` 5.3k of Swift on it) to twinui: `examples/nijii`, app id
  com.backtosafety.app, the same test IDs, on `nijii-core` (a path dependency, called from
  Rust directly, no FFI of its own), with no Kotlin or Swift in the app crate. Then compare it
  with the rust-port Android app (same core, hand-written UI) and run nijii's own Maestro flows
  against it unchanged.
  Foundation: the platform facts an app needs from Rust (`twinui::platform`: the app's data
  dir, the locale, the system's dark mode); components shared by every screen in a crate (a
  `src/components.rs` the macro and CLI read, like theme.toml); translations in views
  (`t("ns:key")`, resolved by a function the app provides); the Store opened at nijii's path
  (files/SQLite/nijii.db, so ui-diff-seed works unchanged); Home, Settings and Contacts moved
  from examples/nijii-home onto the real store.
  *Done when* examples/nijii builds, opens nijii's database, and Home/Settings/Contacts match
  the hand-written app as nijii-home did, with ui-diff comparing against the rust-port app.
  Part 1, done 2026-11-01: `twinui::platform` (data_dir, locale, language, dark_mode; the
  runtime sets them at startup and on configuration changes, Android and iOS), shared
  components in a crate's `src/components.rs` (`twinui::components! { … }`; the macro and CLI
  read it like theme.toml; a screen's own component may not reuse a shared name), and
  translations: `t("ns:key")` wherever a view takes words (Text, Button titles and labels,
  TextField placeholders, Toggle titles, Icon/Image labels), shown through
  `twinui::i18n::translate`, whose translator the app installs. Next: examples/nijii on
  nijii-core (path dep ~/github/nijii-rust/core; note core/.cargo/config.toml trims SQLite only
  when cargo runs in core/), the store at data_dir/SQLite/nijii.db, nijii's translations.
  Done 2026-11-01: examples/nijii (app id com.backtosafety.app) on nijii-core: `start()` opens
  the store at data_dir/SQLite/nijii.db and installs nijii's translations (compiled in by
  build.rs from ../nijii-rust/i18n); Home, Settings and Contacts read the store and translate
  every word. twinui.toml `start` (an app start hook, Android and iOS). ui-diff takes
  EXAMPLE=examples/nijii and NIJII=~/github/nijii-rust (the rust-port app as the reference,
  seeded through the same database). First run (light, typical): Home 1.9 dp, Contacts 1.5 dp,
  Settings 1.2 dp but for the Device ID text at the screen edge. Also: ui-diff retries a boot
  that crashes (the emulator segfaulted once while starting).
  Run it: `EXAMPLE=examples/nijii NIJII=$HOME/github/nijii-rust scripts/ui-diff nijii home settings contacts-list`

- [x] **17. nijii onboarding** (welcome, name, photo, appearance, contact, complete): text input
  with the keyboard, choice chips, the photo picker (a capability), the first-run route.
  *Done when* nijii's onboarding states and maestro/flows/onboarding.yaml pass against it.
  Part 1, done 2026-11-01: first-run routing (`start()` resets the stack to Welcome until the
  store says onboarded; `twinui::navigation::reset`), Welcome (logo asset, features, theme
  choice saved to the store, Get Started completes the step), datasets/_fresh.json (a first
  launch; `_` datasets only run when DATASETS names them; the seeder can delete the profile
  and reset onboarding). Edge to edge refined: a scroll clears the navigation bar only when it's
  at the bottom of the screen; a footer under it makes the screen pad its bottom instead.
  Welcome vs rust-port (light): 3.3% pixels, Get Started at the same pixels, same TalkBack tree.
  Run: `EXAMPLE=examples/nijii NIJII=$HOME/github/nijii-rust DATASETS=_fresh scripts/ui-diff nijii onboarding-welcome`
  Next (part 2): Name: a styled TextField (nijii's AppInput: input background and border,
  radius, padding, 18/22 text, words capitalization, a test ID), OnboardingStepHeader (back
  plus step dots; read onboarding/*.kt and ui/Forms.kt), a disabled primary button until a
  name is typed, saving the name and completing the step, Get Started pushing Name.
  Part 2, done 2026-11-01: Name (StepHeader and Input shared components; saves the profile and
  completes the step). twinui gained: a TextField drawn the app's way (`style`, `color`,
  `placeholder_color`, `background`, `border`, `radius`, `height`, `padding_x`, `capitalize`:
  BasicTextField / plain SwiftUI TextField), Card `enabled:` (dimmed, not tappable), Card
  `width`/`height`, Scroll `padding_x`/`padding_y`; state files can type (`type <id> <text>`,
  then the keyboard goes away). Generator bug found: a field called `name` broke the Kotlin
  store (the change loop's variable shadowed it); fixed with `this.`. ui-diff retries only when
  the device went away (a build failure used to be retried three times).
  Name vs rust-port: every test ID at the same place (0.0 dp), 1.5% pixels.
  Next (part 3): Photo (a photo picker capability: twinui-photos?, or skip), Appearance (the
  profile's physical description; read onboarding/AppearanceScreen.kt), Contact (a first
  contact: inputs with the phone formatter from nijii-core), Complete; then flows/onboarding.yaml.
  Done 2026-11-01: Photo, Appearance, Contact, Complete. **nijii's own maestro/flows/
  onboarding.yaml passes against the twinui app unchanged** (theme, name, nickname, skip photo,
  height and weight formatted by nijii-core as typed, contact with a formatted phone, Home, and
  onboarding not shown again after a relaunch). Every onboarding state vs rust-port (light):
  all test IDs within 0.8 dp (the Skip buttons are 48 dp touch targets, accepted). twinui gained:
  TextField `keyboard`, `on_change` (reformat as typed; Compose then keeps its own selection so
  the cursor follows Rust's text to the end, which the phone number needed), `lines` (a text
  area), Text `italic`, Divider `thickness` (a row with a rule sizes to its content), Card
  `dimmed:` (looks disabled, still tappable). Harness: state files are read on fd 3 (adb shell
  swallowed the rest of the file, so every multi-step state captured the first screen; found
  because four states measured identically). Gaps: taking/choosing a photo (a picker
  capability), the photo circle's dashed border, the welcome scroll hint hiding on scroll,
  applying the theme app-wide, save-failure messages under Name.
  Run: `EXAMPLE=examples/nijii NIJII=$HOME/github/nijii-rust DATASETS=_fresh scripts/ui-diff nijii onboarding-welcome onboarding-name onboarding-photo onboarding-appearance onboarding-contact onboarding-complete`
  and with the twinui app installed: `cd ~/github/nijii-rust && maestro test maestro/flows/onboarding.yaml`.

- [x] **18. nijii contacts, complete**: the add/edit form, delete with a confirming alert (alerts:
  a twinui feature), reorder by dragging, import from the address book (a capability), call
  (twinui-links). *Done when* flows/contacts.yaml, contacts-import.yaml pass.
  Done 2026-11-01: **nijii's flows/contacts.yaml and contacts-import.yaml pass unchanged**
  against the twinui app. twinui gained `twinui::dialog` (the platform's AlertDialog /
  UIAlertController from Rust, answered through a closure that updates a model), `for item,
  index in items`, `Flow` (chips; FlowRow / a TwinFlow Layout on iOS), Stack `fill`, Card
  `min_width`, and the twinui-contacts capability (permission + system picker on Android,
  CNContactPickerViewController on iOS). Gap: drag to reorder (nijii checks it with
  maestro/gestures/reorder.sh, not a flow). The emulator deaths mid-run were nijii-watchdog
  stopping any emulator over 12 GB resident (host memory grows with screenshots): use a fresh
  emulator per flow: `scripts/flow-emulator` (boots, prepares, seeds the address book,
  installs examples/nijii), then `cd ~/github/nijii-rust && maestro test maestro/flows/<flow>.yaml`.

- [x] **19. nijii emergency**: the emergency screen and checklist, the per-second countdown (a
  timer hook), the sweep fill, the leave modal, expiry and outcomes, alerts while away
  (twinui-notifications, nijii-core's AlertScheduler), home's active state.
  *Done when* the emergency states and flows (countdown, resume, catchup, outcomes) pass.
  Part 1 (framework), done 2026-11-01: `view(on_leave:, every_second:)` (Compose
  LifecycleStartEffect / a STARTED-only 1 s loop; SwiftUI onDisappear / a Timer), `Modal(shown:,
  on_dismiss:) { … }` (a Dialog window / a dimmed overlay, for nijii's EmergencyModal),
  `Progress(value, height, radius, color, track)` (the timer card's steps bar; Home's sweep fill
  can use it too), `twinui_links::sms_to(&[numbers], body)` (alert the circle).
  Next (part 2), the screen, in examples/nijii/src/emergency.rs: read
  ~/github/nijii-rust/android/app/src/main/kotlin/com/backtosafety/app/emergency/EmergencyScreen.kt
  (lines 126-383 the state and handlers, 400-560 TimerCard/WearingCard/ActionButtons, then
  Checklist, TipsCard, EmergencyModal with its Modal enum). nijii-core has the logic:
  emergency::{build_initial_steps, seconds_remaining, countdown_alerts, format_countdown,
  build_alert_sms, direction_hint, ActiveEmergency}, emergency_away::EmergencyAway (needs an
  Arc<Store>: open a second Store on the same path, and a nijii_core::alerts::AlertScheduler
  implemented over twinui-notifications), store.{active_emergency, save_active_emergency,
  clear_active_emergency, create_incident, record_incident, emergency_contacts}. Test IDs:
  emergency-screen, emergency-timer(-label), emergency-progress, emergency-wearing-input/-dismiss,
  emergency-found, emergency-call-911, emergency-readout, emergency-alert-contacts,
  emergency-step-<id>, and the modal buttons' (read EmergencyModal). Header: ScreenHeader with
  a title icon (exclamationmark.triangle.fill, error) and back opening the LEAVE modal. Home:
  open_emergency pushes it; the active button shows format_countdown and the steps, its sweep
  fill a Progress. Gaps to note: vibration (a haptics capability), the clock test seam
  (backtosafety://debug/clock?…: the flows freeze time through it; implement as a deep link the
  twinui app handles via TwinRuntime.onIntent and nijii_core::clock, or the flows can't pass).
  Flows: emergency-countdown, emergency-resume, emergency-catchup, emergency-outcomes,
  alerts-and-calls; states emergency-start/-progress/-expired/-leave-modal, home-emergency-active.
  Done (2026-11-01, run): incoming links. twinui.toml `links = ["scheme"]` adds the intent
  filter / iOS onOpenURL, and `twinui::platform::on_link` gets them; examples/nijii turns on
  nijii-core's clock test seam in debug builds and hands it backtosafety://debug/clock links.
  Use nijii_core::clock::AppClock::now_ms() for every time in the emergency screen so the
  flows' frozen clock applies. Not yet proven on a device (nothing shows the clock until the
  emergency screen exists): the emergency flows prove it.
  Part 2, done 2026-11-01: the emergency screen (examples/nijii/src/emergency.rs) and Home's live
  countdown. **nijii's emergency-countdown, emergency-resume and alerts-and-calls flows pass
  unchanged.** twinui: view(on_back:) (the system back asks the screen), Card label (one
  description, as nijii's button; UI tests read it), Card opacity, Text strike,
  twinui::platform::{utc_offset_minutes, debuggable} (the Rust library is always built
  optimized, so a test seam keys on the app being debuggable, not cfg!(debug_assertions)),
  test IDs inside Modal dialogs (a dialog is its own window: testTagsAsResourceId again).
  Found by the flows: alerts while away must be scheduled at real now + (fire_at - core now),
  as nijii's scheduler does; scheduling the core's (frozen) times fired them at once and the
  heads-up covered the back button. Left: emergency-catchup and emergency-outcomes need Readout
  (item 20); vibration (gap).
  Done 2026-11-01: with Readout (item 20, part 1) in, **all five emergency flows pass**
  (countdown, resume, catchup, outcomes, alerts-and-calls). Gap: vibration.

- [x] **20. nijii readout, profile, places**: the 911 script, the profile form (dates, photo),
  destinations (list, form, categories, reorder). *Done when* their states and flows pass.
  Part 1, done 2026-11-01: Readout (examples/nijii/src/readout.rs): the script, missing
  details, identity, last seen, appearance chips, the vehicle note, medical, communication,
  devices and the MedicAlert hotline, contacts with calls, copy script / copy all, the Silver
  Alert note. **nijii's readout flow passes.** twinui gained `twinui::clipboard::copy`
  (ClipboardManager / UIPasteboard) and six more extended icons. examples/nijii uses chrono (as
  nijii-core) for local dates. Gaps: the photo (Image from a file path), locale date formats.
  Part 2, done 2026-11-01: Profile (examples/nijii/src/profile.rs: four sections, 23 fields,
  the dominant hand, mobility with Other, formatting as typed, the unsaved-changes guard).
  **nijii's profile flow passes** (it also checks the edits reach Readout and Emergency).
  Found by it: a scroll at the bottom of the screen padded its content for the keyboard
  instead of shrinking, so a focused field stayed under the keyboard; now the scroll takes
  imePadding (outside) and the navigation bar (inside). Gaps: the photo (profile-photo.yaml
  needs a photo picker capability), the calendar date picker.
  Part 3, done 2026-11-02: Places (examples/nijii/src/destinations.rs: the list, the form with
  category chips and risk levels, the detail sheet as a Modal). **destinations.yaml passes.**
  Found by it: Compose reports a node's bounds unclipped by its scroll, so a field cut off at
  the end of a scroll that stopped above the navigation bar looked on screen to Maestro and its
  tap missed; a screen whose root ends in an `if` with scrolls (or has a Modal last) now counts
  as ending in a scroll, which runs on under the bar. Icons can be bound to data.
  Settings: delete account (confirm, clear_all_data, back to Welcome), device ID copy, developer
  mode (7 quick taps, alert, language choice, schema). **settings.yaml and
  settings-dev-mode.yaml pass.**
  Photos: twinui-photos (Android: the photo picker or the cropper's camera, then the same square
  cropper nijii uses, com.vanniktech:android-image-cropper; iOS: UIImagePickerController with
  editing) and a `Photo` element (a file path or file:// URI bound to a String). Onboarding's
  photo step, Profile, Home and Readout show it. **profile-photo.yaml passes.** Capabilities can
  now ask for Info.plist usage strings (`ios-info`). Library then cropper is two activity round
  trips: Profile's on_appear runs between and after them, so it keeps the form while picking.
  The emulator: flow-emulator sets TCMALLOC_AGGRESSIVE_DECOMMIT, or host lavapipe rendering
  reaches nijii-watchdog's 12 GB within minutes. Release APK: the app's library holds nijii-core,
  so its bindings now load it (`uniffi.component.<name>.libraryOverride`) and cargo-ndk's copy of
  the dependency's cdylib no longer ships (−2.3 MB per ABI).
  Gaps: the calendar date picker, applying the theme choice app-wide, the dashed photo circle.

- [x] **21. nijii, all of it**: every state in all modes and datasets against the rust-port app
  (ui-diff), every Maestro flow, analytics through the core's sink (a PostHog capability or a
  documented gap), release size against rust-port's, and lines of code: the twinui app vs
  rust-port's Kotlin + Swift. *Done when* that's in docs/comparisons/nijii/report.md.
  Done 2026-11-02: docs/comparisons/nijii/report.md. **All 14 of nijii's Maestro flows pass
  unchanged** (scripts/nijii-flows, a fresh emulator each). ui-diff, 90 pairs (6 screens × 4
  datasets × 3 modes, and onboarding's 6 on a first launch): 1.3–13.9% pixels in light and
  dark, up to 25% in large text (line heights grow more with the font scale in twinui). The app
  is 4,123 lines of Rust against rust-port's 11,285 of Kotlin and Swift. The arm64 download is
  5.21 MB against 5.48 MB with the same release profile (6.64 MB with the workspace's thin LTO).
  Analytics is a documented gap (no PostHog capability). Notes: a ui-diff state replays taps on
  seeded data, so the contacts form (no contact in two datasets) and emergency (changes the
  data) are covered by flows instead; ui-diff's emulator needs TCMALLOC_AGGRESSIVE_DECOMMIT too.
  A fresh-eyes review of the branch found 10 issues; the real ones are fixed (db6df6a), the rest
  are gaps in the report.

## Questions for the owner

(none yet)
