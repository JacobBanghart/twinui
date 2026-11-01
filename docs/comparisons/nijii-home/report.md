# nijii Home: hand-written vs generated (first pass, 2026-11-01)

**Before:** nijii's light-mode `home` golden (`spec/goldens/android/light/home.png` on
rust-port). It's the reference nijii's fidelity gate holds the hand-written app to, so it stands
in for the hand-written screen in this pass.

**After:** `examples/nijii-home` built by twinui, with the same data as nijii's `home` capture
state (Margaret Smith, one contact, no health notes). Captured on the API 36 emulator.

![golden vs twinui](golden-vs-twinui.png)

**Pixels changed** (status and navigation bars excluded): **2.7%**. The first run was 12.7%;
10.7% after the generator fixes below, 2.7% after the vertical rhythm was matched. What's left is
text (letter spacing, glyph widths) and the pencil badge.

### Element bounds (dp, from uiautomator vs the golden's `layout.json`)

| id | golden top / height | twinui top / height |
|---|---|---|
| home-profile | 72.0 / 56.0 | 72.0 / 56.0 |
| home-start-emergency | 152.0 / 76.2 | 152.0 / 76.2 |
| home-contacts, home-places | 244.2 / 132.2 | 244.2 / 133.0 |
| home-readout | 392.4 / 60.2 | 393.1 / 61.0 |
| home-settings | 469.7 / 56.0 | 470.1 / 56.0 |

The remaining 0.8 dp (2 px) is pixel rounding of the 18 sp caption line (47.25 px).

## Against the hand-written Compose app (the fair comparison)

The golden above is the React Native app. nijii's hand-written Compose app (`kmp/androidApp`,
nijii-app `9fb6bff`) is the like-for-like reference: both sides are Compose. It was built with
`maestro/build-android.sh` and captured with `maestro/capture.sh` (state `home`, light), in the
same emulator session as twinui's build.

![hand-written Compose vs twinui](kmp-vs-twinui.png)

| Pair | Pixels changed |
|---|---|
| RN golden vs hand-written Compose | 1.7% |
| RN golden vs twinui | 2.7% |
| hand-written Compose vs twinui | 3.3% |

Element bounds, hand-written vs twinui (dp): all within 1.1 (profile and emergency button +0.4,
cards +0.4 top / +0.8 height, readout +1.1, settings +0.8).

The hand-written app is closer to the golden because it imitates RN on purpose
(`kmp/androidApp/.../ui/AppTheme.kt`, `RnModifiers.kt`): glyphs at unhinted advances
(`TextMotion.Animated`), font size and line height rounded up to whole pixels, borders that take
space and round to whole pixels (`rnBorder`, `.udp`), letter spacing on "CARING FOR", and a
pencil badge overlay. twinui generates Compose's defaults, so the remaining difference is almost
all text rendering, plus the two things twinui can't express yet (letter spacing, overlays).

## Light, dark and large text, against the hand-written app

`scripts/ui-diff nijii home` (now part of [devices/nijii-pixel7](devices/nijii-pixel7/report.md); one command: boots the
emulator, captures both apps in each mode, diffs pixels, test-ID bounds and the TalkBack tree).

| mode | pixels changed | worst bounds Δ (dp) |
|---|---|---|
| light | 3.2% | 1.9 |
| dark | 2.6% | 1.9 |
| large text (font scale 1.3) | 10.9% | 26.7 |

- **Light and dark**: acceptable. Every test ID within 1.9 dp; the pixels are text rendering
  the hand-written app tunes to RN.
- **Large text**: acceptable, and twinui is the native behaviour. Android 14+ grows large text
  non-linearly; Compose keeps a line height in proportion to its font (the headline's 32 line
  becomes 35.4 under its 24 → 26.6 font). The hand-written app copies RN, which sends each line
  height through the curve on its own (the headline's line stays 32, tighter than its font
  grew), so its cards are shorter and everything below moves up. Writing the line height as a
  share of the font (`em`) gives the same result as sp: Compose already keeps it proportional.
- **TalkBack**: acceptable; twinui reads better. The hand-written app's icons are icon-font
  glyphs exposed as text (`\ue7fd`, `\ue5cc`, …), unlabelled; twinui's are vector icons with a
  label ("Profile") or hidden. Its emergency button replaces its children with one description
  ("Start Emergency Search, 15-minute guided timer with checklist"); twinui's Card merges its
  children for TalkBack, which reads the same, but the uiautomator tree still lists the two
  texts, so a Maestro flow matching the combined string wouldn't find it.

## Three screens × four datasets × three modes

`scripts/ui-diff nijii home settings contacts-list`: all 36 pairs for the Pixel 7 in
[devices/nijii-pixel7](devices/nijii-pixel7/report.md), and the same on three more devices
below. The datasets (examples/nijii-home/datasets) go into the
hand-written app's database and twinui's files dir: **empty** (a one-letter name, nothing
else), **typical**, **extreme** (120-char name, 60 contacts, 2,000-char notes, 90-char
unbroken words) and **special** (emoji and ZWJ sequences, RTL Arabic, CJK, Greek, combining
marks, full-width, zero-width, newlines, HTML/SQL-looking text, padded spaces).

| screen | light / dark: worst bounds Δ | pixels changed | large text |
|---|---|---|---|
| Home | 1.9 dp | 2.3–8.6% | 26.7 dp, line heights (below) |
| Settings | 1.2 dp, but for the two listed below | 4.1–5.4% | 47.6 dp, line heights |
| Contacts | ~1–4 dp per row, but for the two listed below | 2.7–9.6% | line heights |

Neither app breaks on any dataset: no overflow, no clipped text, no crash. Both truncate long
names and notes with "…" at the same places, keep padded spaces, show the SQL- and HTML-looking
text literally, cap multi-line notes at two lines, and lay out RTL, CJK and emoji the same.

What's left, all classified:

- **Line heights under large text** (acceptable; twinui is Compose's own behaviour): see the
  modes section above. It grows with the content, so the longer screens drift further.
- **Touch targets** (acceptable): twinui keeps Android's 48 dp minimum for small tappable
  things (the back chevron, the 44 dp call and edit circles), so their test-ID bounds are 48 dp;
  nijii turns the minimum off to copy RN. Nothing visible moves.
- **Contacts' name test ID** (acceptable): nijii's fills the row, twinui's is the text's own
  width, so a Maestro tap on it lands at a different x (still on the card).
- **Taller fallback fonts** (acceptable): rows in Arabic or with emoji grow by ~1–3 dp
  differently, so later rows drift by that.
- **Device ID row** (not a difference): at the bottom edge of the screen, cut off differently.
- **Settings in dark mode says "light"** (twinui can't express it): Rust doesn't see the
  system's dark mode.
- **The paintbrush** is Material extended's Brush now; alerts, the theme choice, dialing,
  the contact form, import and reordering are gaps in the example (marked "gap:").

## Device sizes

The full matrix (3 screens × 4 datasets × 3 modes) on four devices, API 36:
`AVD=<name> scripts/ui-diff nijii home settings contacts-list`. Worst bounds Δ of any test ID
not in the accepted list (examples/nijii-home/ui-states/accepted: touch targets, the name ID's
width), and the most pixels changed, over light and dark:

| device | screen | Home | Settings | Contacts | report |
|---|---|---|---|---|---|
| Pixel 7 (nijii-pixel7) | 1080×2400, 2.625× | 1.9 dp / 8.6% | 1.2 dp* / 5.4% | 2.3 dp / 9.6% | [report](devices/nijii-pixel7/report.md) |
| small phone (twinui-small) | 720×1280, 2× | 1.0 dp / 3.5% | 1.0 dp / 5.3% | 1.0 dp / 3.7% | [report](devices/twinui-small/report.md) |
| Pixel Tablet (twinui-tablet) | 2560×1600, 2× | 1.0 dp / 7.1% | 1.0 dp / 3.5% | 1.0 dp / 3.6% | [report](devices/twinui-tablet/report.md) |
| Pixel Fold, open (twinui-fold) | 2208×1840, 2.625× | 1.9 dp / 8.2% | 1.2 dp / 4.6% | 2.3 dp** / 9.0% | [report](devices/twinui-fold/report.md) |

\* but the Device ID value at the bottom edge, cut off by the screen in both: its text is
4.6 dp wider in twinui (glyph widths). \*\* and a 0.8 dp sliver of the sixth contact's name at
the bottom edge that only twinui shows (rows in fallback fonts drift a little).

At 2× density both apps put every edge on the same pixel, so the small phone and the tablet are
within 1 dp; at 2.625× the hand-written app's whole-pixel rounding (`.udp`) shows. Large text
differs on every device by the line-height policy above, more on the longer screens. The tablet
and fold get no layout of their own in either app (one column across the width); neither is
adapted to large screens yet.

Running it found and fixed:

- **Edge to edge** (a twinui change): the generated activity padded every screen by all the
  system bars, so scrolling content stopped 24 dp above the navigation bar. Now the host pads
  the top and sides, a Scroll or List pads its content's end above the bar (so it scrolls on
  under it, as Android recommends and as SwiftUI does), and a screen that doesn't scroll pads
  its bottom. This is what put the Device ID row at the same place in both.
- **The empty Contacts state** spaced its circle, title and buttons by the column's spacing
  instead of nijii's 20/12/20.
- **The harness**: the fold has two displays, so `screencap` wrote a warning into the PNG
  (screenshots now go through a file and are checked); a state is now all three files or none,
  and a rerun resumes from the states already captured; every adb call has a time limit; when
  an emulator goes away mid-run it's booted again and the run carries on (the tablet and fold
  do that now and then); `GPU=swiftshader_indirect` for them, whose display context breaks
  under `-gpu guest` when the font scale changes; `adb root` is retried.

## Differences

| Difference | Kind | What it takes |
|---|---|---|
| Theme text styles named like built-ins (`headline`, `body`, `caption`) rendered as Material's | **generator bug, fixed** | theme.toml styles now take precedence |
| A rigid Card's contents filled the row (the 911 Script pill squeezed "Emergency Info" to one letter per line) | **generator bug, fixed** | children of a rigid Card, and rows inside it, keep their natural size |
| Emergency button and pill are wider than tall | **twinui couldn't express it, now can** | Card `padding_x` / `padding_y` |
| Vertical rhythm: nijii's header starts lower; its button and cards are taller, so everything below sits lower | **fixed** | the example now uses nijii's gaps (`Spacer(size:)`) and fixed circles (`Card(size:)`) |
| Text line heights: one line measured only its glyphs, not the theme's line height | **generator bug, fixed** | theme text styles keep the whole line box (`LineHeightStyle.Trim.None`), as iOS does |
| Borders: RN's border takes layout space, Compose's is drawn inside | acceptable (tuning) | bordered cards in the example pad 17 (lg + 1) |
| Pencil badge over the profile circle | **twinui couldn't express it, now can** | `Stack(align: bottom_end)`, Card `border_width:` |
| Letter spacing on "CARING FOR" | **twinui couldn't express it, now can** | Text `tracking:` |
| Profile photo (a file path) | twinui can't express it | Image from a file path |
| Emergency button's sweep fill while a search runs (not in this state) | twinui can't express it | a partial-width fill bound to a value |
| Per-second countdown (not in this state) | twinui can't express it | a timer hook (`every_second:`) |

## Not covered yet

- The hand-written rust-port app itself, run through ui-capture for its accessibility tree
  (this pass compares pixels against the golden only).
- Dark and large-text modes, and the `home-emergency-active` state.

## Build size

Release builds, R8-shrunk, per ABI (arm64-v8a); what a phone downloads from an AAB is close to
this. Measured 2026-11-01.

| | hand-written (kmp, every screen) | twinui (examples/nijii-home: 3 screens) |
|---|---|---|
| dex | 1.59 MB (2.64 MB raw) | 0.89 MB (1.48 MB raw) |
| native | 1.29 MB: bundled SQLite 1.28 | 0.95 MB: the app's Rust 0.76, JNA 0.18 |
| resources + assets | 1.90 MB: images ~0.9, an icon font 0.17, translations | 0.09 MB |
| **total** | **~4.8 MB** | **~2.0 MB** |

The two aren't the same app, so the totals don't compare. The hand-written app's bulk is its own
content (SQLite, images, translations), which a full twinui port would carry too: its Rust core
would bundle SQLite (rusqlite's is about the same size).

What twinui itself adds over a hand-written Compose app:

- **JNA**: 0.18 MB native + 0.10 MB dex. UniFFI's Kotlin bindings call Rust through JNA; there's
  no JNI backend upstream yet. The largest fixed cost.
- **Bindings**: 0.09 MB dex (0.07 for the app's three models, 0.03 for twinui's runtime).
- **The Rust library**: 0.76 MB with the workspace's current release profile (`-O3`, thin LTO,
  stripped), including Rust's std, UniFFI's scaffolding and serde_json (the example's dataset
  reader). Size-oriented settings shrink it:

  | profile | libnijii_home.so |
  |---|---|
  | `-O3`, thin LTO (now) | 759 KB |
  | fat LTO, 1 codegen unit | 704 KB (−7%) |
  | + `opt-level = "s"` | 626 KB (−18%) |
  | + `opt-level = "z"` | 592 KB (−22%) |

  For UI glue `"s"` costs nothing noticeable; an app with heavy Rust logic might keep `-O3`.

What could be shed: the size profile above (−130 KB per ABI, an app's choice in its workspace
Cargo.toml; twinui could suggest it in a generated template); JNA, only by a JNI backend for
UniFFI (a big piece of work upstream); Material's extended icons are already only added when a
screen uses one and R8 keeps just the icons used. Compose itself is the same in both.
