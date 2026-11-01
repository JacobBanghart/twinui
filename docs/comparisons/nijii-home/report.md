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

## Differences

| Difference | Kind | What it takes |
|---|---|---|
| Theme text styles named like built-ins (`headline`, `body`, `caption`) rendered as Material's | **generator bug, fixed** | theme.toml styles now take precedence |
| A rigid Card's contents filled the row (the 911 Script pill squeezed "Emergency Info" to one letter per line) | **generator bug, fixed** | children of a rigid Card, and rows inside it, keep their natural size |
| Emergency button and pill are wider than tall | **twinui couldn't express it, now can** | Card `padding_x` / `padding_y` |
| Vertical rhythm: nijii's header starts lower; its button and cards are taller, so everything below sits lower | **fixed** | the example now uses nijii's gaps (`Spacer(size:)`) and fixed circles (`Card(size:)`) |
| Text line heights: one line measured only its glyphs, not the theme's line height | **generator bug, fixed** | theme text styles keep the whole line box (`LineHeightStyle.Trim.None`), as iOS does |
| Borders: RN's border takes layout space, Compose's is drawn inside | acceptable (tuning) | bordered cards in the example pad 17 (lg + 1) |
| Pencil badge over the profile circle | twinui can't express it | overlays (a child pinned to a corner) |
| Letter spacing on "CARING FOR" | twinui can't express it | `tracking:` on Text and in theme text styles |
| Profile photo (a file path) | twinui can't express it | Image from a file path |
| Emergency button's sweep fill while a search runs (not in this state) | twinui can't express it | a partial-width fill bound to a value |
| Per-second countdown (not in this state) | twinui can't express it | a timer hook (`every_second:`) |

## Not covered yet

- The hand-written rust-port app itself, run through ui-capture for its accessibility tree
  (this pass compares pixels against the golden only).
- Dark and large-text modes, and the `home-emergency-active` state.
