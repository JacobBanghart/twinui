# twinui plan

The state of record for closing the gaps in README.md's Status. Work top to bottom; tick an item
only when its "done when" holds and is committed. The scheduled auto-resume job reads this file.

The production app ported in items 10–21 moved to its own repository on 2026-11-07: those items
are history, summarised here for what twinui gained.

## Rules for every run (including unattended ones)

- The scheduled auto-resume job is retired (2026-11-02): the app port is done (PR #1). Don't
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
  Notes: the Mac is `jacob@10.1.0.17`, a laptop that sleeps (see the Mac memories for the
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

- [x] **10. Styling, for a real app's screens.**
  What a production app's Home screen, sketched in the DSL, needed and the DSL lacked: design
  tokens (colors, spacing, type scale) from a file in the app crate; Card (background, border,
  radius, shadow) and Pressable (a tappable container read as one element with a combined
  label); test IDs (Compose testTag / accessibilityIdentifier, so the app's Maestro flows find
  elements); text options (weight, letter spacing, uppercase, max lines); Icon by name;
  `component!` for reusable pieces; `if`/`for` inside views.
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
  Part 5, done 2026-11-01: the app's Home as a real screen! with its design tokens and stand-in
  data, rendered on the emulator with every Maestro test ID. Building it found a bug, fixed: a
  method used twice (a component in both branches of an `if`) was reported as a name collision.
  Added Card `rigid: true` (natural size in a Row). Gaps then: a per-second tick, a partial-width
  sweep fill, a background behind Text (an emoji circle), a photo and its badge, navigation
  targets, and no screen background token.

- [x] **11–15. A real app's screens, generated vs hand-written.**
  The Home, Settings and Contacts of a production app (Kotlin Multiplatform, with a hand-written
  Compose UI) as twinui screens, compared with the hand-written app on the same data, in light,
  dark and large text, on a phone, a small phone, a tablet and a foldable. The screens and the
  reports are in that app's repository now; what twinui gained and learned stays here.
  - Generator bugs found and fixed: theme text styles shadowed by built-ins of the same name;
    rigid Cards' contents filling the row; a component parameter sharing a theme token's name
    silently replaced `style: title` (now an error); edge to edge (scroll content runs on under
    the navigation bar).
  - Added for it: Card padding_x/padding_y and `border_width:`, Text `tracking:` (and in theme
    text styles), `Stack(align:)` (now Box), `Divider`, Row/Text `align: center`, theme text
    `font_padding` (TextView's includeFontPadding, which natural-height RN-style text uses),
    `id:` bound to a String (per-row IDs), `if item.field` on a row record's bool, Material's
    extended icons only when a screen uses one.
  - The harness: `scripts/ui-diff base <ref> [states]` (README "Visual diffs"), the reference
    cached per commit; states by tapping test IDs (`<example>/ui-states`), scrolling to an ID
    below the fold; datasets from empty to unreasonable (`<example>/datasets`, seeded by
    scripts/ui-diff-seed: a one-letter name; typical; 120-char names, 60 rows, 2,000-char notes,
    90-char unbroken words; emoji and ZWJ sequences, RTL, CJK, combining marks, full-width,
    zero-width, newlines, HTML/SQL-looking text, padded spaces), which found a rule and a
    tracking only the data showed. Seeding creates the app's dirs as the app and labels files
    with the app's own SELinux context (restorecon picked stale categories after a reinstall).
    A state is retried once; a dead emulator is booted again and the run resumes.
  - Results: Home within 1.1 dp light, then within 1.9 dp on every dataset; Settings within
    1.2 dp; neither app broke on any data. Pixels light 3.2% / dark 2.6% / large text 10.9%:
    large text differs because the hand-written app copies RN's per-value non-linear line
    heights, while Compose keeps them proportional (em gives the same as sp). Accepted: twinui
    keeps Android's 48 dp minimum touch target; an emoji's fallback font makes its line taller in
    Compose (~4 dp).
  - Device sizes: AVDs twinui-small (small_phone, 720×1280, RAM 2 GB), twinui-tablet
    (pixel_tablet), twinui-fold (pixel_fold, open), all API 36 google_apis, and a Pixel 7;
    light/dark within ~1–2 dp everywhere (1 dp at 2× density). Tablet and fold need
    GPU=swiftshader_indirect; they still drop out now and then, which ui-diff rides out.
  - Build size per ABI: twinui's 3-screen example ~2.0 MB (Rust 0.76, JNA 0.18 native + 0.10
    dex, bindings 0.09 dex), the hand-written app ~4.8 MB (mostly SQLite and images).
    Sheddable: opt-level "s" + fat LTO + 1 codegen unit cuts the Rust library 18% (an app's
    workspace choice); JNA only with a JNI backend for UniFFI.
  - A scheduled run killed the emulator under an interactive session: interactive sessions
    disable the scheduled task while they work and re-enable it at the end.

- [x] **16–21. A production app ported whole.**
  The owner's goal (2026-11-01): port all of a production app (a Rust core with 6.2k lines of
  hand-written Kotlin and 5.3k of Swift on it) to twinui, with the same test IDs, on its core as
  a path dependency, no Kotlin or Swift in the app crate, and run its own Maestro flows against
  it unchanged. Done 2026-11-02; the app has been in its own repository since 2026-11-07. What
  twinui gained, in the order the screens needed it:
  - Foundation: `twinui::platform` (data_dir, locale, language, dark_mode; set at startup and on
    configuration changes), shared components in `src/components.rs` (`twinui::components!`),
    translations in views (`t("ns:key")` through `twinui::i18n::translate`), twinui.toml
    `start` (an app start hook).
  - Onboarding: first-run routing (`twinui::navigation::reset`), `_` datasets that run only when
    DATASETS names them, a TextField drawn the app's way (`style`, `color`, `placeholder_color`,
    `background`, `border`, `radius`, `height`, `padding_x`, `capitalize`), TextField
    `keyboard`, `on_change` (reformat as typed; Compose then keeps its own selection so the
    cursor follows Rust's text), `lines`, Card `enabled:`, `dimmed:`, `width`/`height`, Scroll
    `padding_x`/`padding_y`, Text `italic`, Divider `thickness`; state files can type. Bugs
    found: a field called `name` broke the Kotlin store (fixed with `this.`); state files read
    on fd 3 (adb shell swallowed the rest of the file).
  - Contacts: `twinui::dialog`, `for item, index in items`, `Flow`, Stack `fill`, Card
    `min_width`, twinui-contacts. Gap then: drag to reorder.
  - A timed screen: `view(on_leave:, every_second:, on_back:)`, `Modal(shown:, on_dismiss:)`,
    `Progress`, `twinui_links::sms_to`, incoming links (`links = [...]`,
    `twinui::platform::on_link`, used for a debug-only clock test seam),
    `twinui::platform::{utc_offset_minutes, debuggable}` (the Rust library is always built
    optimized, so a test seam keys on the app being debuggable), test IDs inside Modal dialogs.
    Found by the flows: alerts while away must be scheduled at real now + (fire_at − the core's
    now) when the core's clock is frozen.
  - The other screens (profile, places, settings): `twinui::clipboard::copy`, more extended icons,
    twinui-photos and the `Photo` element, capabilities' Info.plist usage strings
    (`ios-info`); a scroll at the bottom of the screen takes imePadding outside and the
    navigation bar inside, so a focused field isn't left under the keyboard; a screen whose root
    ends in an `if` with scrolls (or a Modal last) counts as ending in a scroll (Compose reports
    bounds unclipped by the scroll, so Maestro's taps missed); Icons bound to data; an app
    library holding its core's code loads it through the bindings
    (`uniffi.component.<name>.libraryOverride`), so cargo-ndk's copy of the dependency's cdylib
    no longer ships (−2.3 MB per ABI).
  - Emulators: TCMALLOC_AGGRESSIVE_DECOMMIT, or host lavapipe rendering reaches 12 GB within
    minutes; a fresh emulator per flow.
  - Result, measured on a production app port (twinui vs the Kotlin Multiplatform original):
    all 14 of its Maestro flows pass unchanged; ui-diff, 90 pairs (6 screens × 4 datasets × 3
    modes, and onboarding's 6 on a first launch): 1.3–13.9% pixels in light and dark, up to 25%
    in large text (line heights grow more with the font scale in twinui). 4,123 lines of Rust
    against 11,285 of Kotlin and Swift; the arm64 download 5.21 MB against 5.48 MB with the
    same release profile (6.64 MB with the workspace's thin LTO). Analytics was a documented gap
    then. A fresh-eyes review found 10 issues; the real ones were fixed (db6df6a).

## Questions for the owner

(none yet)
