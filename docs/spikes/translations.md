# Spike: translations

The DSL spike (`dsl-ergonomics.md` §3) found that translations didn't compress: `t()` takes no
arguments, so a word with a value in it needs a Rust getter. This spike looks at the whole of
translation: how it works in twinui and nijii now, how the reference apps do it, the three ways
twinui could go, and what each costs. Measured where that was cheap: nijii's catalog converted to
Fluent and checked message by message, and the arm64 size of each candidate crate.

Evidence: `docs/spikes/translations/` (`json2ftl.py`, the converted `ftl/`, and `measure/`: the
size crate, `measure.sh`, and `tests/parity.rs`).

## 1. How it works today

### twinui

- **One function, no arguments.** `t("ns:key")` parses only a string literal
  (`crates/twinui-dsl/src/ast.rs:62-63`, `:259-267`). It becomes `TextSource::Translated(key)`
  (`check.rs:186`) and is emitted as a native call, `translate("…")` (`kotlin.rs:340`) or
  `translate(key: "…")` (`swift.rs:225`).
- **It's resolved at runtime, in Rust, on every render.** The generated Compose and SwiftUI code
  calls the UniFFI export `twinui::i18n::translate` (`crates/twinui/src/i18n.rs:24-33`). That calls
  the app's closure, a `Fn(&str) -> String` installed once with `set_translator` (`:13`, `:17-21`).
  With no translator, the key shows as itself.
- **Nothing is checked at compile time.** The macro never sees a catalog, so a key typo shows the
  key on screen. All 260 keys nijii's views use resolve today (`translations/keys.py`), but nothing keeps
  it that way.
- **twinui has no catalog, plurals, fallback or locale policy of its own.** All of that is the
  app's.
- **Locale.** The runtime passes the platform locale at start, and again when it changes:
  - Android: `Locale.getDefault()` (`TwinRuntime.kt:48`), refreshed from
    `onConfigurationChanged` (`:54`, `:123-124`).
  - iOS: `Locale.current` (`TwinPlatform.swift:11`), refreshed on
    `currentLocaleDidChangeNotification` (`:15`, `:46`).
  - Rust reads it with `twinui::platform::locale()` and `language()` (`platform.rs:76-85`).
- **Dates.** `format_date` is the platform's ICU or DateFormatter with `Locale.getDefault()`
  (`TwinRuntime.kt:130`), so dates follow the phone's locale and not the app's choice.
- **Nothing tells the OS which languages the app has.** The generated manifest has no
  `android:localeConfig` and no `android:supportsRtl` (`twinui-cli/src/android.rs:329-334`). The
  generated `project.yml` has no `CFBundleLocalizations` and no `.lproj`
  (`twinui-cli/src/ios.rs:171-175`). The iOS permission prompts come from twinui.toml in English
  only.

### The nijii port (`examples/nijii`)

- **Catalog.** It's nijii's i18next JSON, compiled in: `build.rs` reads
  `../../../nijii-rust/i18n/locales/<locale>/<ns>.json` and `lib.rs:26` includes it. The lookup is
  nijii-core's `Translations` (`lib.rs:54`), so nijii-core's rules apply:
  - nested keys by dots;
  - English fallback, also for empty strings;
  - `{{var}}` filled by a hand-written interpolator (`nijii-rust/core/src/i18n.rs:14-40`);
  - plurals by `count`: `_one` for exactly 1, `_other` otherwise. That's English and Spanish
    only, hard-coded (`:163-176`);
  - a key found nowhere gives its `defaultValue`, else the key itself (`:155-160`).
- **Language.**
  - The developer setting if there is one, else the phone's language (`lib.rs:190-196`).
  - The setting is kept in the store and in a `RwLock` in `Nijii` (`lib.rs:33-34`, `:199-204`).
  - Settings' developer tools switch it (`settings.rs:107-110`, view `:190-201`).
  - The views go through `set_translator(|key| tr(ns, key))` (`lib.rs:88-91`).
- **Divergence from the reference app.** A phone set to Spanish gets Spanish in a release build.
  The reference apps and the RN app show English until Spanish has had a native review: they keep
  a shipped-languages list of `["en"]` and allow Spanish only in debug (see §2). The port has no
  such list.
- **Changing the language while the app runs** only works because of how the views happen to
  refresh; nothing tells them the language changed.
  - After an action, the screen re-reads every getter and sends the ones that changed
    (`rust.rs:262-292`), so translated getters do update.
  - Static `t()` text in a view is re-run only when Compose or SwiftUI happen to re-render that
    part:
    - Android: a recomposition scope that read changed state.
    - iOS: a store property that `body` reads. Home refreshes within a second only because of its
      `every_second` tick.
  - The notification channel's name is set once, at start, in the language of the moment
    (`lib.rs:83-87`).
  - Alerts that are already scheduled keep the words they were scheduled with (`lib.rs:166-181`).
  - This is by inspection; no device was run.

**Counts in nijii's `src`** (`translations/keys.py`, `translations/getters.py`, and grep):

| what | count |
|---|---|
| catalog keys, per locale (en = es, key for key) | 527, in 9 namespaces; 2 plural keys (4 suffixed entries) |
| distinct placeholders | 17; `{{emergencyNumber}}` 11×, `{{value}}` 15× |
| `t("…")` in views | 268 uses, 260 distinct keys, 0 missing from the catalog |
| `tr`/`trv` calls in Rust | 136 (119 `tr`, 21 `trv`, less 4 in the helpers themselves), 77 literal keys |
| … inside `&self` getters | ≈47, in **33 getters (140 lines)** |
| … as dialog arguments (`twinui::dialog::alert/confirm(&tr(…)…)`) | 44 |
| … the rest (record labels, errors, notifications, analytics' call dialog) | ≈45 |
| keys built at runtime (`&format!("roles.{r}")` …) | 8 sites (roles, categories, risk levels, vehicle check, alerts) |
| `translator("ns")` handed to nijii-core (readout script, SMS, steps, direction, mobility) | 9 call sites |
| `json!(tr("common", "emergencyNumber"))` nested inside another lookup | 13 |
| English literals where a key belongs (`"OK"` in `settings.rs:77,88,100`) | 3 |

**The 33 translating getters, by what would remove them:**

- **Only an argument** (with `emergencyNumber` as a default argument): `wearing_hint`,
  `call_words`, `silver_body`. 3 getters, 9 lines.
- **An argument that's a list's length:** `contacts.count`, `destinations.count`. 2 getters,
  4 lines; they need `count: contacts.len()`, an expression.
- **An argument plus a `_zero` form in the catalog:** `home.contacts_subtitle`. 1 getter, 6 lines;
  it merges `contactsNone` and `contactsSaved`.
- **A choice between keys on a bool:** `heading` ×2, `form_title` ×2, `save_words` ×2,
  `info_title`, `info_message`, `continue_words`, `delete_words`, `timer_label`, `timer_hint`,
  `button_title`, `button_subtitle`. 14 getters. This is the view-expressions lane: `if` in the
  view can already do it, at more view lines.
- **Logic that stays:** `title`, `tips`, `direction`, `script`, `has_missing`, `missing`,
  `goes_by`, `dob`, `vehicle_note`, `version`, `empty_body`, `detail_category`, `progress_text`.
  13 getters. Some of these compose translated words in Rust; `button_label` joins title and
  subtitle for accessibility.

## 2. The reference implementations (read only)

- **nijii-rust, `rust-port`: hand-written Compose and SwiftUI on the Rust core.**
  - **Catalog.** The same `i18n/locales/{en,es}/*.json`. Gradle copies it into assets
    (`android/buildSrc/.../SyncSharedAssets.kt:13-36`, `android/app/build.gradle.kts:6-9`) and
    XcodeGen into the bundle (`ios/project.yml:29`).
  - **Loading.** Both apps read the files at start into the core's `Translations::from_json`
    (`CoreStartup.kt:39-44`, `App.swift:82-95`).
  - **Lookup.** It's nijii-core's (`Translate.kt`, `Translate.swift`), with `t(key)` or
    `t(key, vars)`.
  - **Language.** It's state in the root:
    - Android: `var language by mutableStateOf("en")` (`App.kt:119`), with a translator per
      namespace built from it on each recomposition (`:150-155`).
    - iOS: `@Published var language` (`App.swift:19`).
    - So a change re-renders every screen properly (`App.kt:250-253`, `App.swift:72-75`).
  - **Which language.** It starts as `"en"`. A saved `"es"` counts only in debug builds or once
    `"es"` is in `SHIPPED_LANGUAGES = ["en"]` (`App.kt:111-112`, `:137-140`; `App.swift:10-11`,
    `:43-44`). The phone's locale isn't consulted at all.
  - **Picker.** In developer settings only (`SettingsView.swift:65-78`).
  - **Platform resources.** No `strings.xml` or `.xcstrings`, no locale config, no
    `CFBundleLocalizations`.
- **The RN app** (`nijii-app` before `2f4dc9d`, "Remove the React Native app";
  `git show 2f4dc9d^:i18n/index.ts`):
  - i18next with `react-i18next`, one namespace per screen, `fallbackLng: 'en'`,
    `returnEmptyString: false`, JSON v4 plurals.
  - The phone's language through `expo-localization`, if it's in `SHIPPED_LANGUAGES = ['en']`.
  - Spanish from developer settings in `__DEV__` only.
  - `nijii-app` main (the KMP app) still has the JSON, but **it has drifted** from nijii-rust's:
    - new keys: `emergency.loadFailed.*`, `contacts.phoneInvalid`, `onboarding.phoneInvalid`,
      `emergency.ongoing.*`, `alerts.*.channel`, `notificationsOff`;
    - "Last seen" reworded to "Search started".
  - The port builds against nijii-rust's copy.
- **What ships.** English. Spanish is complete (527 of 527 keys) and selectable in debug only,
  waiting for a native speaker's review.
- **What translators edit.** The JSON files by hand. There's no translation management tool and
  no xliff export.
- **Missing-key tooling.** `spec/check.py:106-148` (`check_locales`, run by `mise run check`)
  checks that every locale has English's keys, no empty strings, and the same `{{placeholders}}`.
  - Nothing checks that a key used in Kotlin, Swift or Rust exists.
  - `spec/features.json:618-625` says `app.i18n` is "Gated by i18n/locales.test.ts". That test
    left with the RN app, so the note is stale.
  - The core's vectors (`core/tests/vectors.rs:19-30`) load every locale for the en/es
    readout, mobility and emergency vectors.

## 3. The options

- **(a) Rust-side catalogs.** A catalog crate (Fluent, ICU MessageFormat) or nijii's own format.
  Rust formats the words and they cross the boundary as `String`, as today.
- **(b) Generated platform resources.** One source becomes `strings.xml` (with `<plurals>`) and
  `Localizable.xcstrings`, and the generated views use `stringResource` and
  `String(localized:)`. Rust-side words go through a foreign trait (as `DatePlatform` does) into
  `getQuantityString` and `String(localized:)`.
- **(c) Hybrid.** Rust formats every word from one catalog, as in (a). The CLI also generates the
  small part the OS itself needs: the locale list, the RTL flag, and the localized app name and
  permission prompts.

### What was measured

**Fluent can say everything nijii says.** `json2ftl.py` converts nijii's catalog: `a.b.c` becomes
`a-b-c`, `{{x}}` becomes `{ $x }`, and `_one`/`_other` become a `$count` selector. `tests/parity.rs`
formats **every message in en and es, 1,101 cases** with each placeholder filled and `count` at
0, 1, 2 and 5, through both the current interpolator and fluent-bundle. They read the same, once
two things were handled. Both are traps for any conversion:

1. **Fluent drops a line's trailing blanks.** `emergency.smsWearing` is `"Wearing: {{wearing}}. "`
   and is glued in front of the SMS's next sentence. Converted naively, the SMS would read
   "…blue jacket.Please help". The converter now writes `{" "}`.
2. **Fluent wraps every placeable in U+2068 … U+2069** (bidi isolation) by default. Then
   `2/11 steps complete` isn't the text on screen, and nijii's Maestro `text:` selectors stop
   matching (`fluent_isolates_placeables_by_default`). `set_use_isolating(false)` fixes it, at
   the cost of bidi safety for an LTR name inside RTL text.

Also, `FluentBundle` isn't `Sync`; twinui's translator must be `Send + Sync`, so it has to be
`fluent_bundle::concurrent::FluentBundle`.

**Size.** These are arm64 Android `cdylib`s, built with `opt-level=z`, fat LTO, 1 codegen unit,
stripped, `panic=abort` (`measure/measure.sh`). Each exports a function that formats from caller
input, so nothing folds away. The catalog variants embed nijii's en + es catalog: 57 KB of JSON,
or 56 KB as FTL.

| candidate | .so | added | of which code (less the catalog text) |
|---|---:|---:|---:|
| baseline (std, `format!`) | 308,880 | — | — |
| i18next JSON via serde_json (nijii today) | 419,656 | +108 KB | ≈51 KB, and nijii pays it anyway: serde_json is in nijii-core |
| fluent-bundle 0.16 (+ FTL) | 576,568 | +261 KB | ≈205 KB |
| JSON and Fluent together (nijii if only twinui moved) | 670,832 | +354 KB | +245 KB over JSON |
| `intl_pluralrules` 7 (CLDR plurals, Fluent's) | 353,064 | +43 KB | all locales |
| `icu_plurals` 2.4 (ICU4X, compiled data) | 377,080 | +67 KB | all locales |
| `icu_decimal` 2.4 (locale-aware numbers in Rust) | 384,800 | +76 KB | |
| `formatjs_icu_messageformat` 0.3 (ICU MessageFormat 1) | 3,027,248 | **+2,655 KB** | pulls all of ICU4X's data |

For scale, nijii's `libnijii.so` (thin LTO, stripped) is 4,579,880 bytes. Fluent is +5% of it,
JSON with CLDR plurals +1%, and ICU MessageFormat +58%, which rules it out. `mf2` 3.0 (Unicode
MessageFormat 2) exists on crates.io but is young and built around Leptos; it wasn't measured.

### Comparison

| | (a) Rust catalogs | (b) platform resources | (c) hybrid |
|---|---|---|---|
| **Arguments, plurals (CLDR)** | Fluent: selectors with CLDR rules built in. i18next JSON v4: `_zero/_one/_two/_few/_many/_other` with `intl_pluralrules` (+43 KB); nijii-core's engine today only knows en/es | `<plurals>` with `getQuantityString`; xcstrings plural variations. Positional (`%1$s`, `%1$@`), so names map to positions in the generator | as (a) |
| **Gender, select** | Fluent: any variable. JSON: i18next's `context` suffix (`key_male`) | Android: none (separate keys). xcstrings: device and plural variations only | as (a) |
| **Terms** (`emergencyNumber` inside 11 messages) | Fluent `-term`; JSON: nesting `$t(…)` or a default argument | none; the generator would inline them | as (a) |
| **RTL layout** | the OS decides direction only from **declared** localizations. With no `ar.lproj` an iOS app runs in its development region, LTR, even with Arabic words from Rust; Android needs `supportsRtl` for Views and dialogs. **Not solved by (a) alone** | free | the generated metadata gives it. The DSL already speaks start/end/leading (`top_start`, `.leading`, `Alignment.Start`), so layouts mirror; wgpu canvases don't |
| **Per-app language** (Android 13 `LocaleManager`, iOS Settings › App › Language) | invisible: the OS offers only languages the app declares (`localeConfig`; `.lproj` or `CFBundleLocalizations`) | native | declared from the catalog's shipped list. Read back: Android `Locale.getDefault()`; iOS `Bundle.main.preferredLocalizations` (needs the `.lproj`) |
| **Language changes while running** | twinui must signal it: re-snapshot the screens and re-render the static `t()` | Android recreates the activity; iOS per-app changes relaunch; an in-app picker needs `LocaleManager` (13+) or a restart | the signal from (a). An in-app picker calls `LocaleManager` on 13+ and otherwise overrides in Rust |
| **Numbers, dates** | `format_date` is already the platform's. Fluent's `NUMBER()` doesn't group by locale; locale numbers in Rust are +76 KB (ICU4X), or a `format_number` platform hook (0 KB) | native | platform hooks, given the effective language: today `format_date` ignores the in-app choice |
| **Binary size** | +43 KB (JSON v4) to +245 KB (Fluent), measured above | ≈0 in Rust; string resources in resources.arsc and per `.lproj` | as (a), plus a few KB of resources |
| **Translator workflow** | one catalog per locale. i18next JSON v4 and Fluent are both import formats in Crowdin, Lokalise and Weblate | Android Studio and Xcode editors; xliff export | as (a) |
| **Missing keys at compile time** | the macro reads the catalog (it already reads `theme.toml` next to `Cargo.toml` and tracks it with `include_str!`, `rust.rs:216`): key, argument names, `count` for plurals | Android Lint `MissingTranslation`, xcstrings states. Key typos in views surface only at native compile time; Rust-side keys aren't checked at all | as (a) |
| **Words from Rust logic** (44 dialog arguments, notifications, nijii-core's SMS, readout script and steps) | native: they're Rust strings now | a synchronous FFI round trip per word; host `cargo test` sees keys, not words; nijii-core still needs its JSON, so **two sources** | native |
| **Maestro text matching** (62 `text:` selectors in 23 of nijii's 43 flows; 327 by id) | unchanged if the source strings are byte-identical: JSON as is, or Fluent with isolation off and blanks kept (proved above) | the generator must escape `'`, `@`, `?` and `%` and keep them identical | as (a) |

## 4. Recommendation: (c), the hybrid

Rust formats every word from **one catalog**, checked at compile time. The CLI generates only what
the OS needs to know. The Rust-only premise holds, and so do host tests, nijii-core and the 44
dialog strings. Per-app language and RTL work because the OS is told the languages.

**The format: i18next JSON v4, nijii's**, with the engine in twinui. It's nijii-core's `i18n.rs`
generalized: CLDR plural suffixes through `intl_pluralrules` (+43 KB), `_zero`, `context` for
select, and default arguments. nijii shares its catalog with nijii-core and two hand-written apps,
so Fluent would mean a second engine in nijii (+245 KB) or moving all three.

Fluent is the better language for translators, and the conversion is proved lossless, so it
stays the upgrade if the owner wants it (question 1). nijii keeps installing nijii-core's
translator; twinui's engine is the default for other apps.

### The syntax

```rust
// twinui.toml
[i18n]
catalog = "../../../nijii-rust/i18n/locales"   # <locale>/<namespace>.json, i18next JSON v4
source = "en"
shipped = ["en"]          # others in debug builds only (nijii's SHIPPED_LANGUAGES)

// a view: arguments are names in scope (fields, getters, a List row's `contact.name`) or literals
Text(t("emergency:timer.stepsProgress", checked: checked, total: step_count))
Text(t("home:quickActions.contacts", count: contacts))
Text(t("emergency:actions.call911"))                  // emergencyNumber: a default argument

// Rust: the same checks, a String back
twinui::dialog::alert(&t!("common:error"), &t!("contacts:errors.saveFailed"), &t!("common:ok"));
let message = t!("contacts:deleteModal.message", name = contact.name);
twinui::i18n::format(&format!("roles.{role}"), &[])     // runtime keys: unchecked, 8 sites in nijii

// once, at start
twinui::i18n::default_arg("emergencyNumber", || t!("common:emergencyNumber"));
twinui::i18n::set_language(Some("es"));   // the in-app picker; LocaleManager on Android 13+
```

### What the compiler checks

These run in the macro, with errors in check.rs's style:

- The key exists in the source locale. Otherwise: "no `home:caringFr`; did you mean
  `home:caringFor`?"
- The argument names match the message's placeholders.
- A plural key gets `count`.
- The same checks apply to `t!`.

`twinui check` then does what spec/check.py does for nijii: every shipped locale has the source's
keys, no empty strings, and the same placeholders.

### How it's built

- **Arguments as generated getters.** A `t()` with arguments becomes a hidden Rust getter, as
  `role == "family"` already does. The existing snapshot diff then updates it, with no change to
  the FFI or to native code.
- **A language revision.** A language change re-snapshots every live screen and re-keys the
  native root, so static `t()` text re-renders.
- **Platform hooks follow the effective language:** `format_date` now, `format_number` later.
- **Generated platform files:**
  - Android: `res/xml/locales_config.xml`, `android:localeConfig`, `android:supportsRtl="true"`,
    and `values-<l>/strings.xml` for the app name;
  - iOS: `CFBundleLocalizations` and `<l>.lproj/InfoPlist.strings`, for the display name and the
    permission prompts.

### What it removes from nijii

- **≈40 lines of plumbing in lib.rs:**
  - the `tr` and `trv` helpers (`lib.rs:211-219`);
  - `language`, `set_language` and `current_language` (`lib.rs:190-209`);
  - `Nijii.language` (`lib.rs:33-34`);
  - the `set_translator` closure (`lib.rs:88-91`).
- **The 13 nested `json!(tr("common", "emergencyNumber"))`**, replaced by a default argument.
- **6 of the 33 translating getters, ≈19 lines:** 3 by arguments alone, 2 with a list length,
  1 with a `_zero` form. The other 14 that choose between keys are the view-expressions question,
  and 13 are logic.
- **Shorter Rust-side lookups.** 21 `trv(ns, key, &[("count", json!(n))])` become
  `t!("ns:key", count = n)`.
- **337 literal keys checked at compile time** that are unchecked today: 260 in views, 77 in Rust.
- **Two fixes along the way:** the shipped-languages gate (Spanish in release), and the 3 `"OK"`
  literals.

Net: ≈60-70 lines removed. The bigger gain is that a key typo, a misspelled argument or a missing
`count` stops being a runtime surprise.

### Cost: about 8 days

| part | days |
|---|---|
| `t()` arguments in `screen!` (ast, check, generated getter) and `t!` | 2 |
| catalog checks in the macro (keys, arguments, plurals, suggestions) and locale parity in `twinui check` | 1.5 |
| runtime: engine (CLDR plurals, `_zero`, context, defaults, `Send + Sync`), `language`/`set_language` (LocaleManager on 13+, shipped list), language revision on both runtimes, `format_date` in the effective language | 2.5 |
| generated platform metadata (locale config, RTL, `.lproj` and InfoPlist.strings) | 1 |
| nijii migration and its Maestro flows on both platforms (on the owner's devices) | 1 |

For comparison:

- **Fluent instead:** +0.5 day, since the converter exists.
- **(b):** ≈7 days for a worse result: two sources, Rust words through FFI, and host tests without
  words.

## Open questions for the owner

1. **Format.** Keep i18next JSON v4 (nijii's, shared with nijii-core and both hand-written apps,
   +43 KB for CLDR plurals)? Or move to Fluent (+245 KB in nijii unless nijii-core moves too;
   richer grammar; proved lossless on nijii's catalog)?
2. **Which catalog is nijii's source?** nijii-app main (KMP) has drifted from nijii-rust's: new
   `loadFailed`, `phoneInvalid` and `ongoing.*` keys, and "Search started" wording. The port
   reads nijii-rust's from `../../../`. Should twinui's nijii keep its own copy?
3. **The shipped gate.** The port shows Spanish to Spanish phones in release, and the reference
   apps don't. Apply `shipped = ["en"]` now?
4. **The in-app picker on Android 13+.** Go through `LocaleManager`, so the OS Settings shows the
   choice and dates follow it? Or keep it a Rust-only override, as the reference apps do?
5. **Arguments: names only, or expressions** (`count: contacts.len()`)? This is the DSL spike's
   question 5.
6. **`emergencyNumber`.** A default argument in code, or nesting (`$t(common:emergencyNumber)`)
   in the shared catalog? Nesting changes files that nijii-core's engine reads, and that engine
   doesn't nest.
7. **Catalog edits for plurals.** May the shared catalog change for `_zero` forms (merging
   `contactsNone` and `contactsSaved`)?
8. **The iOS permission prompts and the app name.** Move them from twinui.toml into the catalog,
   so InfoPlist.strings localizes them?

## Files

- `docs/spikes/translations/json2ftl.py`: i18next JSON to Fluent (ids, placeholders, plurals,
  escaping, the trailing-blank fix).
- `docs/spikes/translations/ftl/{en,es}/*.ftl`: nijii's catalog, converted.
- `docs/spikes/translations/measure/`: the size crate (a feature per candidate), `measure.sh`
  (arm64, `opt-level=z`, fat LTO), and `tests/parity.rs` (1,101 messages the same; isolation
  marks by default).
  - Run on the host: `cargo test --manifest-path docs/spikes/translations/measure/Cargo.toml
    --features json,fluent --release`.
  - It reads nijii's catalog from `../../../../../nijii-rust/i18n/locales`.
