# Spike: theming, and whose fault the attribute creep is

Branch `spike-dsl`, 2026-11-03. Decision D11 in `docs/decisions.md`. The owner's question:

> Attribute creep. I like that but is that due to android as a whole or is that just the way we
> have done things? I think theming is a good idea here but honestly I feel like we need a more
> in depth understanding of what that is, what it means.

Short answers, from a production app ported to twinui (it was a React Native app, then Kotlin
Multiplatform, then hand-written Compose and SwiftUI on a Rust core):

1. **It's ours, not Android's.** The same screens written by hand in Compose and in SwiftUI, and
   the original React Native app, write about as many styling values *per element* as twinui does
   (2.5 to 4.1 on every version measured). None of them takes its look from the platform: the
   hand-written Compose app uses no Material component but `Text`, and the SwiftUI app strips the
   system's button look off all 50 of its buttons. The app's look is its own, the RN app's, and every
   port was held to the RN app's pixels. What makes twinui's *totals* higher (359 styling values on
   Emergency against 245 in Compose and 225 in SwiftUI; 238 on Profile against 100 and 136) is two
   gaps in the language, not in the platform: a value can't depend on state, so branches get
   duplicated, and a component can't take children, so repeated chrome gets written out. Those
   two account for the whole gap. On top of that, twinui's fallbacks are the platform's colors
   (Material You's wallpaper colors on Android, system grays on iOS) rather than the app's, so "say
   nothing" never means "the app's card", and the app says everything.
2. **Theming is several layers**, and twinui has the bottom one (tokens, with dark mode) plus,
   with this spike, component defaults and named looks. It lacks semantic roles, content colors
   ("text on a primary fill is white"), subtree overrides, a link between the app's theme and the
   platform's (Material's color scheme, iOS's tint), and Dynamic Type for its own text styles on
   iOS. The last one is a bug, not a feature gap.
3. **Recommendation:** fix iOS text scaling first; then give theme.toml a palette and a set of
   *roles* that twinui's own defaults read and that feed MaterialTheme and the iOS tint; then
   content colors; then subtree schemes. Separately, and worth more lines than any theming layer:
   conditional values and components with children (D9/D10's lane). The owner has to pick the
   platform-look stance first (section 4), because it decides what "default" means.

Counts in this note are regex counts over the source (method in the appendix); treat them as
±10%. Nothing in the repo was changed except this file. The two reference apps were only read
(the RN app from the app's history, the commit before it was removed).

## 1. Android's doing, or ours?

### The same screens, four ways

| Emergency screen | elements | styling values written | per element | where they live |
|---|---|---|---|---|
| twinui, before this spike (7ad2010) | 114 | 359 | 3.1 | on the element |
| twinui, with defaults and looks (HEAD) | 114 | 210 + 30 `look:` | 2.1 | element, theme.toml |
| Compose, by hand (`EmergencyScreen.kt`) | 70 | 245 | 3.5 | modifier chains, local helpers |
| SwiftUI, by hand (`EmergencyView.swift`) | 72 | 225 | 3.1 | modifiers, local helpers |
| React Native (`app/emergency.tsx`) | 74 | 305 (146 at the element, 159 in 60 StyleSheet entries) | 4.1 | StyleSheet + inline colors |

| Profile screen | elements | styling values | per element | component / helper uses |
|---|---|---|---|---|
| twinui, before | 86 | 238 | 2.8 | 26 (`ProfileField`, `HandChoice`, …) |
| twinui, HEAD | 86 | 210 | 2.4 | 26 |
| Compose, by hand | 40 | 100 | 2.5 | 19 `Field(…)` + `Section`, `Group`, `DateOfBirth` |
| SwiftUI, by hand | 48 | 136 | 2.8 | 22 `field(…)` + `section`, `group`, `input` |
| React Native | 59 | 223 (109 + 114 in 43 entries) | 3.8 | `renderInput` ×19, `renderSection` ×4 |

"Styling values" are background, border, radius, padding, size, spacing, alignment, text style,
color and the like; ids, actions, labels and keyboard types are left out. "Elements" are
Text/Row/Column/Card/Icon-level views, not helper calls.

Two things to read off these tables:

- **Per element, everyone writes the same amount.** 2.5 to 4.1 styling values per element in all
  four, by hand or generated, on Android, iOS or RN. Compose's modifier chain is no thinner than
  twinui's attribute list. Here is one of the leave dialog's buttons by hand
  (`EmergencyScreen.kt:720-725`):

  ```kotlin
  Box(
      Modifier.weight(1f).fillMaxHeight().heightIn(min = 48.udp).testTag("emergency-modal-leave-leave").clip(buttonShape)
          .background(colors.primary).clickable(onClick = onLeave)
          .padding(vertical = space.md.udp, horizontal = space.lg.udp),
      contentAlignment = Alignment.Center,
  ) { Text(t("modal.leave.leave"), style = buttonText, color = white) }
  ```

  and in twinui before the spike: `Card(action: leave, id: …, radius: radius_md, background:
  primary, border: primary, padding_x: lg, padding_y: md, spacing: 0, align: center)`. Same
  decisions, same count.
- **twinui has more elements.** 114 against 70 on Emergency, 86 against 40 on Profile. The extra
  elements are copies, and the copies come from two things the language can't say.

### Where twinui's extra values come from

**No conditional values.** Compose writes the timer card once, with
`.background(if (expired) Color(DesignTokens.Semantic.error) else Color(DesignTokens.Primary.c700))`
(`EmergencyScreen.kt:411`; SwiftUI the same at `EmergencyView.swift:289`). twinui can't put an
`if` in a value, so the card is written twice (`emergency.rs` at 7ad2010, lines 429-448). Same for
the Call button (outlined until time's up) and the checklist step (checked, urgent, plain: three
copies where Compose has one `Row` with `if`s in four values, `EmergencyScreen.kt:557-571`).

**Components can't take children.** Compose's `Section(key, title, icon, …) { content }`
(`ProfileScreen.kt:387-411`) and SwiftUI's `section(…) { … }` (`ProfileView.swift:315`) draw the
collapsible card and its header once; Profile then lists fields. RN did the same with
`renderSection(key, title, icon, content)` (`profile.tsx:471`). In twinui a component with
children is an error (`check.rs:2094`, "`{name} has no children`"), so Profile's four section
cards spell out their chrome four times, 26 styling values each. Emergency's four dialogs repeat
their Modal + Card + title + message chrome (15 values each) for the same reason; by hand it's
three local functions, `title()`, `message()`, `fullButton()` (`EmergencyScreen.kt:687-698`,
`EmergencyView.swift:460-462`).

| Duplicated because… | Emergency | Profile |
|---|---|---|
| no conditional values: timer card, Call button, 2 extra step variants | ≈93 | — |
| components take no children: dialog chrome ×3 extra, section chrome ×3 extra | ≈45 | ≈78 |
| twinui's total minus the duplicates | 359 − 138 ≈ **221** | 238 − 78 ≈ **160** |
| hand-written Compose / SwiftUI | 245 / 225 | 100 / 136 |

Take the copies out and twinui writes what a careful hand-written native app writes. The spike's
defaults and looks (210 on both screens) attack the per-element values; the copies are still
there.

### Why nobody, in any version, got the look from the platform

Android *does* offer the thing the app is missing. A bare Material 3 `Card { }` gets its shape,
color and elevation from `MaterialTheme` through `CardDefaults`, and a `Button(onClick) { Text(…) }`
gets its color, shape, padding, minimum height and text style from `ButtonDefaults` and the type
scale. An app that adopts Material writes very little. This one didn't, at any point:

- **The RN app had a design system, and its screens bypassed it.** Tokens: `constants/Colors.ts`,
  `Spacing.ts`, `Typography.ts`. Components: `AppCard`, `PrimaryButton`, `SecondaryButton`,
  `AppTextInput`, `ThemedText`. Uses across `app/`: ThemedText 242, AppTextInput 11, AppCard 5,
  ListItem 6, **PrimaryButton 0, SecondaryButton 0**. Instead, 724 StyleSheet entries, named per
  element (`modalTitle`, `modalButton`, `modalButtonOutline`, `emergency.tsx:1117-1149`) and
  composed in arrays with the colors written inline, because a StyleSheet is static and the
  theme isn't: `style={[styles.modalButton, styles.modalButtonRowItem, { backgroundColor:
  theme.primary }]}` (`emergency.tsx:466-470`). Profile's fields don't use `AppTextInput`; they
  use a local `renderInput` (`profile.tsx:431`) with nearly the same styles.
- **RN has no platform theme at all.** A `View` has no background or border, and `Text` is black
  in dark mode unless told (which is why `ThemedText` existed). In RN, writing everything is
  the only option. That's where the app's habit comes from.
- **The native ports reproduced RN to the pixel.** The hand-written apps are held to RN's goldens
  (`spec/goldens/`, `maestro/fidelity.py`), so it draws RN's look by hand: `Modifier.rnBorder`
  (a border that takes space, like RN's), `Float.udp` (Yoga's pixel rounding),
  `rnTextStyle` (RN's text metrics) in `ui/RnModifiers.kt` and `ui/AppTheme.kt`. Its whole use of
  Material 3 is `Text` (19 imports) and `LocalTextStyle`: no `MaterialTheme`, no `Card`, no
  `Button`, no `CardDefaults`. Its theme is its own `LocalAppColors` CompositionLocal
  (`AppTheme.kt:48`), and `AppCard` is used once (Settings). The SwiftUI app likewise: its colors
  are an `EnvironmentKey` (`Theme.swift:69-78`), and its only ButtonStyle is
  `PressableStyle`, whose body is `configuration.label` (`Components.swift:168`): a style that
  removes the system's look, applied 50 times.
- **twinui's port was held to the same pixels**, so it couldn't lean on Material either.

So the creep is the product of three choices: the app's custom look (born in RN, where there's no
alternative), pixel parity with RN in every port, and the app's habit of styling at the element even
when a wrapper exists. Android and iOS would have let a Material- or HIG-looking app write far
less. What twinui adds on top is the duplication above, and fallbacks that point at the platform's
theme rather than the app's:

| Card with no background / border | Android (`kotlin.rs:442-443`) | iOS (`swift.rs:310-311`) |
|---|---|---|
| fill | `MaterialTheme.colorScheme.surfaceContainerLow` | `Color(.secondarySystemBackground)` |
| border | `MaterialTheme.colorScheme.outlineVariant` | `Color(.separator)` |

and `TwinTheme` (`TwinRuntime.kt:156-185`) builds that Material color scheme from the wallpaper
on Android 12+ (`dynamicDarkColorScheme(context)`, line 171). An unstyled Card of the app's would be
tinted by the user's wallpaper on a Pixel and plain gray on an iPhone. theme.toml's colors never
reach `MaterialTheme`, so the app can't say "my surface is white, my primary is purple" once;
it has to say it on every element.

### What theme.toml has become

The tokens show the same habit. The app's theme.toml has 63 colors and 29 text styles. 32 of the
colors are used once (`tips_bg`, `tips_border`, `tips_title`, `tips_text`, `silver_*`, `risk_*`,
`direction_*`…), and 14 of the text styles are used once (`countdown`, `welcome_title`,
`badge`, …). Raw palette entries (`primary_50`, `primary_600`, `primary_700`) sit next to
roles (`text`, `card`, `border`) and next to per-element values, with nothing telling them apart.
It's a list of every value the RN StyleSheets used, which is what a faithful port produces, not a
theme in the sense below.

## 2. What theming means

A theming system is a stack of layers. Each answers a different question, and a platform can be
strong at one and absent at another.

| # | Layer | The question it answers |
|---|---|---|
| 1 | Raw tokens | What are the brand's values? (purple 900 is #3F2875; spacing step md is 12) |
| 2 | Semantic tokens (roles) | What is each value *for*? (surface, on-surface, primary, border, error) |
| 3 | Type scale | What kinds of text are there, and how do they scale? |
| 4 | Shapes | What corner families are there? |
| 5 | Component defaults | What does a Card or a Button look like when nobody says? |
| 6 | Variants | What other named looks does a component have? (outlined, tonal, destructive) |
| 7 | Content color | What color is text that sits on a given fill? |
| 8 | Local overrides | Can one subtree see a different theme? |
| 9 | Adaptation | Dark mode, dynamic (wallpaper) color, font scaling / Dynamic Type, contrast, RTL |
| 10 | Platform look | Material on Android and the HIG on iOS, or one look on both? |

### How Compose and SwiftUI do each layer

| Layer | Compose (Material 3) | SwiftUI |
|---|---|---|
| 1 Raw tokens | None built in; Kotlin constants (the hand-written app's generated `DesignTokens`) | Asset-catalog colors (with appearances), constants |
| 2 Roles | `ColorScheme`: ~36 roles (`primary`, `onPrimary`, `surface`, `surfaceContainerLow…Highest`, `outline`, `error`…) | System semantic colors: `.label`, `.secondaryLabel`, `.systemBackground`, `.secondarySystemBackground`, `.separator`, `.tint`; `ShapeStyle` levels `.primary/.secondary/.tertiary` |
| 3 Type scale | `Typography`: 15 roles (`displayLarge` … `labelSmall`); sizes in `sp` | `Font.TextStyle`: 11 (`.largeTitle` … `.caption2`); custom fonts `relativeTo:` a style; `@ScaledMetric` for numbers |
| 4 Shapes | `Shapes`: `extraSmall` … `extraLarge` | No scale; `RoundedRectangle(cornerRadius:style: .continuous)`, `.containerShape` |
| 5 Defaults | `CardDefaults`, `ButtonDefaults`, … functions reading `MaterialTheme`. No app-wide override per component: the idiom is your own wrapper composable | Style protocols (`ButtonStyle`, `ToggleStyle`, `LabelStyle`, `TextFieldStyle`, `GroupBoxStyle`) set in the environment: `.buttonStyle(.bordered)` on the root restyles every button below it |
| 6 Variants | Separate composables: `Button` / `FilledTonalButton` / `OutlinedButton` / `TextButton`; `Card` / `ElevatedCard` / `OutlinedCard` | Built-in styles (`.borderedProminent`, `.bordered`, `.borderless`, `.plain`), `.controlSize`, `.buttonBorderShape`, button `role:`; custom styles; `ViewModifier` + a `View` extension (`.cardStyle()`) |
| 7 Content color | `LocalContentColor`, set by `Surface(color = …)` to `contentColorFor(color)`: text on `primary` is `onPrimary` without saying so | `.foregroundStyle` on a container flows to its children; system controls pick legible label colors |
| 8 Local overrides | `CompositionLocalProvider(LocalX provides …)`, a nested `MaterialTheme(colorScheme = …) { }`, `ProvideTextStyle` | `.environment(\.key, …)`, `.tint`, `.font` and `.foregroundStyle` on a container, `.environment(\.colorScheme, .dark)` |
| 9 Dark mode | `isSystemInDarkTheme()`, `darkColorScheme()` | Dynamic colors resolve per trait; `\.colorScheme`; `.preferredColorScheme` |
| 9 Dynamic color | `dynamicLight/DarkColorScheme(context)`, Android 12+ (from the wallpaper) | None (the accent color is the app's) |
| 9 Font scaling | `sp` follows the system font scale (nonlinear on Android 14+) | Dynamic Type through text styles; `Font.system(size:)` does **not** scale |
| 9 RTL | `LocalLayoutDirection`; `start/end`; `Icons.AutoMirrored` | `\.layoutDirection`; `leading/trailing`; `.flipsForRightToLeftLayoutDirection` |
| 10 Platform look | Material 3 (Expressive) | HIG (iOS 26: Liquid Glass bars and controls) |

The useful asymmetry: SwiftUI's defaults are **environmental** (set a style on a container, every
descendant gets it), Compose's are **functional** (each component reads `XDefaults`, and the app
changes them by wrapping the component). twinui's `[defaults.Card]` is resolved by the checker at
compile time, which is Compose's model; that's fine for an app-wide default and can grow a
compile-time scope later (section 3).

### twinui, the spike, and the app, layer by layer

| Layer | twinui today (main) | spike-dsl prototype | the app needs it? |
|---|---|---|---|
| 1 Raw tokens | Yes: `[spacing]`, `[radius]`, `[colors]` (light/dark), `[text]` | — | Yes, has it (as a flat list) |
| 2 Roles | No. Colors are one namespace; twinui's own fallbacks use Material/UIKit roles, not the app's | No | **Yes**: the fix for "say it every time". ~12 roles cover 400+ of the app's color uses (`text` 84, `text_secondary` 67, `on_primary` 52, `primary` 45, `background` 27, `error` 26, `tint` 24…) |
| 3 Type scale | Yes on the app side (`[text]`); built-in `title/headline/body/caption` map to the platform's | `[defaults.Text] style = "body"` | Yes; and it needs the iOS scaling fix below |
| 4 Shapes | Radii are lengths (`[radius]`); no shape family | — | Barely: 5 radii, all RN's. Low value |
| 5 Defaults | `[field]` for TextField only; elsewhere platform fallbacks | `[defaults.Element]`, any element | Yes (148 Cards, 218 Texts) |
| 6 Variants | Button `style: prominent/plain/destructive` | `[look.name]`, `look:`; D4 decided `look: [a, b]` | Yes for repeated chrome (dialogs, tap targets, badges); 86 of 148 Card looks are one-offs, so looks won't cover the long tail |
| 7 Content color | No | No | **Yes**: 52 `color: on_primary` and the `on_primary_75/90/25` family are all "text on a fill" |
| 8 Local overrides | No: Compose colors are global getters calling `isSystemInDarkTheme()` (`theme.rs`, `emit_kotlin`); iOS colors are static dynamic UIColors | No | A little: the timer card, the Silver Alert and tips cards are "inverse" areas. Content color covers most of it |
| 9 Dark mode | Yes, and the app's own light/dark/system choice (`twinui::appearance`, `TwinAppearance.swift`, `TwinTheme`) | — | Yes, has it |
| 9 Dynamic color | On for everything the app doesn't color (`TwinRuntime.kt:171`) | — | **No**, and it leaks: anything the app forgets to color is wallpaper-tinted on Android 12+ |
| 9 Font scaling | Android: yes (`sp`). iOS: built-in styles yes; **theme.toml styles no** (`Font.system(size:)`, `theme.rs:266`), and their `line` heights aren't applied on iOS at all | — | **Yes**: the hand-written apps have large-text goldens and scales RN-style (`rnFontMultiplier`, `RNText.swift:28`) |
| 9 RTL | Mostly: `leading`/`start`, AutoMirrored icons | — | Not yet (English and Spanish) |
| 10 Platform look | Built-in Button/Toggle/TextField are native; Card is custom | — | the app chose "identical" by porting RN; it uses none of twinui's native controls (Button 0 uses; its switch is a component made of Cards) |

## 3. Recommended model

### The stance first

The model depends on one owner decision (question 1 below). Three options:

| | Identical on both | Native on each | Brand surfaces, native controls |
|---|---|---|---|
| What it means | One look, drawn by twinui (the app today) | Material on Android, HIG on iOS, the brand only in colors and type | Cards, lists, type and colors are the app's on both; buttons, switches, fields, dialogs, pickers, sheets and bars are the platform's, in the brand's colors |
| Theme drives | twinui's elements only | `MaterialTheme` + iOS tint/fonts | Both |
| Cost to the app | Every control drawn and kept up by the app | Least; the app looks "right" on each OS | Moderate |
| Cost to twinui | Low (it already draws Cards) | Must map roles → Material scheme and iOS styles | Both of those |
| the app | What it has | A redesign | A redesign of controls only |

**Recommendation: brand surfaces, native controls** as twinui's default, with "identical" still
possible through Card and looks (which is what the app keeps doing until it chooses otherwise). It's
how most good cross-platform apps look, it lets twinui's native Button/Toggle/TextField carry the
brand instead of the wallpaper, and it keeps accessibility and platform behaviour (Dynamic Type,
switch haptics, pickers) for free. It also suits twinui's premise: the platform renders, so use the
platform where users expect it.

### The layers, in order

1. **Text scales on iOS (a fix, about a day).** theme.toml's styles become
   `Font.system(size: N, weight:)` scaled through `UIFontMetrics(forTextStyle:)` (or `@ScaledMetric`),
   relative to a text style chosen by size, and `line` is applied (`.lineSpacing` plus padding, as
   the hand-written app's `RNText` does). Android already scales. Without this, every twinui screen on iOS
   ignores the user's text size.
2. **A palette and roles (about a week).** theme.toml splits raw values from roles; roles can name
   the palette; twinui knows a fixed core set of roles, and the app can add its own.
   - twinui's own fallbacks read the roles (a Card is `surface` with a `border` edge, a Text is
     `text` in `body`), and fall back to the platform's roles only when the app has no theme.
   - The roles feed the platform: `MaterialTheme(colorScheme = …, typography = …, shapes = …)`
     on Android, `.tint(primary)` and the fonts on iOS, so twinui's native controls wear the brand.
   - Wallpaper color becomes opt-in (`[platform] dynamic_color = true`), and is off when the
     theme sets `primary`.
3. **Defaults and looks read roles (done in the spike).** `[defaults.Card]` and `[look.x]` stay as
   prototyped (with D4's `look: [a, b]`); with layer 2, most `[defaults]` lines become unnecessary
   because twinui's built-in defaults are the roles. `[field]` becomes `[defaults.TextField]`.
4. **Content color (a few days).** Each fill role can name its `on` color. A Card, Stack or Modal
   with a fill sets the default text, icon and progress color for everything inside it, as
   Material's `Surface` sets `LocalContentColor` and SwiftUI's `.foregroundStyle` flows down.
   Alpha variants are written where used (`color: on@75%`), not as new tokens.
5. **Not theming, but the biggest win measured here: conditional values and components with
   children** (D10 and D9). `background: if expired { error } else { primary_700 }` and
   `component Section(title, icon) { … children … }` remove ≈138 of Emergency's 359 values and
   ≈78 of Profile's 238, more than defaults and looks did.
6. **Subtree schemes (later, if needed).** `[scheme.inverse]` remaps roles; `Card(scheme: inverse)`
   applies it to a subtree. On Compose a `CompositionLocalProvider` of the app's `Tokens` (which
   means Tokens stop being global getters); on iOS `.environment`. Defaults and looks can get the
   same subtree scope at compile time in the checker. The app needs this only for its few "inverse"
   cards, which content color mostly covers.
7. **Later, when an app needs them:** high-contrast color variants (`{ light, dark, contrast }`,
   Android's contrast levels, iOS's Increase Contrast), RTL checks, a shape family.

### What theme.toml would look like

```toml
# Raw values: the brand. Nothing in a view names these directly unless it wants a raw value.
[palette]
purple  = { 50 = "#F3F0F9", 100 = "#E1D9F0", 300 = "#B8A6DA", 600 = "#8A6EBF", 700 = "#785AB0", 800 = "#5C4193", 900 = "#3F2875" }
neutral = { 50 = "#FAFAFA", 200 = "#E5E5E5", 400 = "#A3A3A3", 600 = "#525252", 800 = "#262626", 900 = "#171717" }
red     = { 500 = "#EF4444" }
green   = { 500 = "#22C55E" }
white   = "#FFFFFF"

# Roles: what values are for. twinui's elements read the core set when the view says nothing;
# Material's color scheme and iOS's tint are made from them. `on` is the content color on a fill.
[colors]
background     = { light = "white",       dark = "#0A0A0A" }
surface        = { light = "white",       dark = "neutral.900", on = "text" }   # Card's default fill
border         = { light = "neutral.200", dark = "neutral.800" }                # Card's default edge
text           = { light = "neutral.900", dark = "neutral.50" }                 # Text's default
text_secondary = { light = "neutral.600", dark = "neutral.400" }
primary        = { light = "purple.900",  dark = "purple.300", on = "white" }
error          = { light = "red.500", on = "white" }
success        = { light = "green.500", on = "white" }
overlay        = { light = "#66000000",   dark = "#99000000" }
# The app's own roles, beyond twinui's core set:
timer          = { light = "purple.700", on = "white" }

[text]          # role names twinui knows: display, headline, title, body, label, caption, small
body    = { size = 16, line = 24 }                                 # Text's default
title   = { size = 20, line = 28, weight = "semibold" }
caption = { size = 13, line = 18, tracking = 0.1 }
overline = { size = 13, line = 18, weight = "semibold", tracking = 1, upper = true }   # app's own
countdown = { size = 60, line = 72, weight = "bold", tracking = 2 }

[look.timer]
radius = "radius_xl"
shadow = 4
padding = "xl"
spacing = "xs"
align = "center"

[platform]
dynamic_color = false      # Android 12+ wallpaper colors for what the theme doesn't set
```

### Before and after: the emergency timer card

Before this spike (`emergency.rs` at 7ad2010, lines 429-448), 20 lines and 50 styling values:

```rust
if expired {
    Card(radius: radius_xl, background: error, border: error, shadow: 4, padding: xl, spacing: xs,
         align: center) {
        Text(timer_label, style: caption, weight: semibold, tracking: 1, upper: true, color: on_primary_75,
             id: "emergency-timer-label")
        Text(timer, style: countdown, color: on_primary, id: "emergency-timer")
        Text(timer_hint, style: body, color: on_primary_90, align: center)
        Spacer(size: sm)
        Progress(progress, height: 6, radius: 3, color: on_primary, track: on_primary_25)
        Text(progress_text, style: caption, color: on_primary_90, align: center, id: "emergency-progress")
    }
} else {
    Card(radius: radius_xl, background: primary_700, border: primary_700, shadow: 4, padding: xl, spacing: xs,
         align: center) {
        // … the same six children again
    }
}
```

The spike (HEAD, lines 427-447) gets this to 36 values by moving the card's chrome into
`look: timer` and dropping `style: body`; the two copies remain. With roles, content color and a
conditional value, 8 lines and 14 values:

```rust
Card(look: timer, background: if expired { error } else { timer }) {      // both fills: on = white
    Text(timer_label, style: overline, color: on@75%, id: "emergency-timer-label")
    Text(timer, style: countdown, id: "emergency-timer")                    // white: the fill's `on`
    Text(timer_hint, color: on@90%, align: center)                          // body: Text's default
    Spacer(size: sm)
    Progress(progress, height: 6)                                           // on, on a 25% track
    Text(progress_text, style: caption, color: on@90%, align: center, id: "emergency-progress")
}
```

What changed and which layer did it: the card's chrome (look, layer 3), `border:` gone because a
Card that sets a fill gets no edge (layer 2; question 5), `on_primary*` gone or written as alpha of the fill's content color (layer 4),
the duplicate gone (conditional value, layer 5), `overline` a real type role instead of four
attributes (layer 2/3). This is the same shape as Compose's own version (`EmergencyScreen.kt:401-444`),
which writes the fill once with an `if` and its colors once per Text.

### Cost and migration

| Step | Size | Breaks the app? |
|---|---|---|
| 1 iOS text scaling and line heights | ~1 day | iOS output changes (it's a fix); Android unchanged |
| 2 palette + roles, fallbacks read roles, roles feed MaterialTheme / tint, dynamic color opt-in | ~1 week | No: the app's existing color names keep working as roles; a script can move raw colors into `[palette]` |
| 3 `[field]` → `[defaults.TextField]` | hours | No (alias) |
| 4 content color | a few days | Byte-identical where views already say `color:`; then a script can drop the redundant ones |
| 5 conditional values, children | D9/D10 | No (additive) |
| 6 subtree schemes | ~1 week (Tokens become a CompositionLocal / environment value) | No |

## 4. Questions for the owner

1. **Platform look.** Should a twinui app look identical on both platforms (the app today), native
   on each, or brand surfaces with native controls (recommended)? And is the app going to keep its
   RN look, or is it free to adopt native controls?
2. **Pixel parity with RN.** Is it still a goal for the app's twinui port? It forces the per-element
   values (and RN's border-takes-space 1pt everywhere). Dropping it unlocks most of this.
3. **Roles.** Should twinui define a fixed core set of color and type roles (that its defaults read
   and that map to Material and iOS), or leave every name to the app?
4. **Wallpaper color.** Off by default when the theme sets colors (recommended), or on?
5. **Fills and borders.** A twinui Card always draws a border (`border_width` defaults to 1,
   `check.rs:1429`), so 64 of the app's Cards set the border to their own fill color to hide it.
   With roles, should a Card that sets a fill get no border by default (those 64 lose `border:`,
   no visual change), or should a Card always have an edge unless it says `border: none`?
6. **Raw values in views.** May a view name palette values (`purple.700`) directly, or only roles,
   with raw values allowed only in theme.toml? (Only-roles is stricter and makes re-theming
   real; the app would need ~30 more roles or looks for its one-off colors.)
7. **Subtree overrides.** Wanted now (`scheme:` on a container), or wait until an app needs more
   than content color?
8. **Dynamic Type limits.** Scale everything without a cap (the platforms' default), or cap
   theme styles at some size, as some apps do for large display numbers like the countdown?

## Appendix: how the counts were made

Regex counts over the source, comments and string contents removed (scripts kept outside the
repo, at /tmp/theming-count; re-runnable from this description).

- **twinui:** the `view { }` block of the app's Emergency and Profile screens at 7ad2010 and
  HEAD. Elements: the 19 element names followed by `(` or `{`. Styling: every `name:` except
  `id, action, shown, on_dismiss, on_change, on_submit, label, placeholder, decorative,
  capitalize, keyboard, scrolled, dismiss_outside, look`, the view's hooks and components'
  behavioural parameters (`words, tag, tap, value, hint, chosen, …`). Component parameters that
  pass a styling value (`height:`, `lines:`) count.
- **Compose:** `EmergencyScreen.kt` lines 263-383 and 400-748, `ProfileScreen.kt` 209-341 and
  350-476. Elements: `Text, Row, Column, Box, FlowRow, Icon, BasicTextField, RnTextField`.
  Styling: the modifiers `padding, background, clip, rnBorder, border, shadow, size, sizeIn,
  height, heightIn, width, widthIn, fillMax*, alpha, weight, negativeTopMargin, offset`, the
  arguments `style, color, textAlign, *Arrangement, *Alignment, maxLines, overflow, textStyle,
  cursorBrush`, `.style(fontWeight/letterSpacing…)` and `.copy(…)` overrides, and 2 per `Icon`
  (size, color).
- **SwiftUI:** `EmergencyView.swift` 81-112 and 257-537, `ProfileView.swift` 179-404 and 409-447.
  Elements: `RNText, VStack, HStack, ZStack, SFIcon, Circle, Capsule, Rectangle, RNTextInput,
  GeometryReader, Spacer, Button`. Styling: the modifiers `padding, background, overlay, frame,
  rnShadow, opacity, strikethrough, fixedSize, foregroundStyle, font, tracking,
  multilineTextAlignment, clipShape, ignoresSafeArea, contentShape`, the arguments `spacing,
  alignment, color, align, lines, lineWidth, cornerRadius`, each text spec and its overrides, and
  2 per `SFIcon`.
- **React Native:** `app/emergency.tsx` (JSX 395-836, StyleSheet 839-1161) and `app/profile.tsx`
  (431-900, 902-1113) from the app's history. At the element: `styles.x` references, inline
  style properties, and `size`/`color`/`placeholderTextColor` props. In the sheet: properties per
  entry (a `...Typography.x` spread counts as one).
- **Duplicates:** the styling values in the second copy of the timer card (25), the outlined Call
  button (10), the checked and urgent step variants (21 + 37), three of the four dialogs' Modal +
  Card chrome (3 × 9) and title + message (3 × 6), and three of Profile's four section headers
  (3 × 26).
- **theme.toml uses:** each color's uses in `src/` as `color|background|border|scrim|track|fill:
  name`, plus its uses inside theme.toml, at HEAD.
