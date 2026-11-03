# Spike: modifiers, Box, and whether to pipeline

Branch `spike-dsl`, 2026-11-03. Follows `dsl-ergonomics.md` (pain 2, option 4). The owner asked:

- "Card vs Box: is that our only level of abstraction, and what does the underlying Kotlin/Swift
  support, or are we trying to abstract?"
- "I wonder if we could use more functional patterns like pipelining to reduce bracketing,
  spacers etc."

Nothing in twinui or nijii was changed. The evidence is three nijii snippets rewritten in three
candidate syntaxes, a throwaway syn parser that parses all of them, and a tree-walking estimate
over nijii's views (all in `docs/spikes/modifiers-and-box/`).

| Question | Answer |
|---|---|
| Mirroring or abstracting? | Both, at different levels. The layout primitives, Text, Icon, TextField, Button and Toggle each map to one native construct. Everything nijii's look depends on is twinui's own: Card, Modal, Flow on iOS, the sizing rule (containers fill across, the first Text in a Row fills), and one fixed modifier order written in each platform's reading direction. It has to be: nijii draws its own look on both platforms, so it uses 0 native Buttons and 148 Cards. |
| Do the platforms agree on the primitives? | On the set, yes: stacks with a gap, a layered box, padding, background, border, clip, size, opacity, tap, test ID. On order they disagree in a way that matters. A modifier chain reads outside-in in Compose and inside-out in SwiftUI, so the same chain means opposite things. They also differ on shadow, flow layout, press feedback, minimum touch size, and Card (Material has one; SwiftUI has none). |
| Is Card vs Box the only lever? | No. The lever is a shared modifier set on every element. Card mixes three levels (a Column, a set of modifiers, a look) and should become a look. "Box" already exists as Stack: Compose calls that element `Box`. |
| Does pipelining reduce brackets and Spacers? | The syntax doesn't; the semantics do. A chain, attributes and a modifier block all remove the same lines (140 → 109/110/109 in the snippets), the same closing braces (36 → 24/25/24) and all 8 Spacers. They do it by flattening the wrappers. The chain costs the most: order has to be specified and reversed for one platform, looks become ordered lists, and corner radius is repeated on each layer. |
| Effect on nijii | Estimated −295 to −415 of 1,829 view lines, −105 of 496 closing-brace lines, −150 of 153 Spacers, about 105 fewer nested layout nodes in the generated code. |
| Recommendation | **B: attributes, as today, shared by every element and normalized to one box model** (margin, then size, background, border and clip, then padding, then content). Add `gap:`, `margin_*`, `frame:` and an explicit `fill`. Card becomes a look (keep `Card` as an alias), Stack becomes `Box` and may be childless. About 1.5 weeks, verified with ui-diff. |

## 1. What the platforms offer, and what twinui does with them

### The platforms

| | Jetpack Compose | SwiftUI |
|---|---|---|
| Children top to bottom / side by side | `Column(verticalArrangement, horizontalAlignment)`, `Row(horizontalArrangement, verticalAlignment)` | `VStack(alignment:spacing:)`, `HStack(alignment:spacing:)` |
| Gap between children | `Arrangement.spacedBy(n)` (also `spacedBy(n, Alignment.CenterHorizontally)`); default 0 | `spacing: n`; default `nil` = the platform's adaptive spacing |
| Layered | `Box(contentAlignment)` | `ZStack(alignment:)` |
| Wrapping rows | `FlowRow` | none (a custom `Layout`, iOS 16) |
| Flexible gap | `Spacer(Modifier.weight(1f))` | `Spacer()`, which keeps a system minimum length unless `minLength: 0` |
| Fixed gap | `Spacer(Modifier.height(n))` | `Spacer().frame(height:)` / `Color.clear.frame(height:)` |
| Decoration | the `Modifier` chain: `padding`, `background(color, shape)`, `border(w, color, shape)`, `clip(shape)`, `size`/`width`/`widthIn`, `alpha`, `shadow(elevation, shape)`, `clickable(role=)`, `semantics`, `testTag` | view modifiers: `.padding`, `.background(_, in: shape)`, `.overlay(shape.strokeBorder())` (`.border` is rectangles only), `.clipShape`, `.frame`, `.opacity`, `.shadow(color:radius:x:y:)`, `.contentShape` + `.onTapGesture` or `Button`, `.accessibility…` |
| Order | significant; **outside-in**: `Modifier.padding(16).background(red)` leaves the padding outside the red (a margin) | significant; **inside-out**: `.padding(16).background(.red)` puts the padding inside the red |
| A named bundle of modifiers | an extension `fun Modifier.card() = clip(…).background(…).border(…)` | `struct Card: ViewModifier` + `.modifier(Card())`, or an extension on `View` |
| Styles | no style objects for layout. Material components take `…Defaults` (`ButtonDefaults.buttonColors()`), and `MaterialTheme` / `CompositionLocal` cascade colors and text styles | `ButtonStyle`, `ToggleStyle`, `LabelStyle`, `GroupBoxStyle`… set in the environment, cascading to descendants (`.buttonStyle(.plain)` on a container) |
| A card | Material3 `Card` / `OutlinedCard` / `ElevatedCard`: a `Surface` holding a `Column` (its content is `ColumnScope`), with shape, colors, elevation, border, `onClick`; `Surface` alone | nothing; `GroupBox` is the nearest, with its own look |
| A button | Material3 `Button`: a `Surface` holding a `Row` with content padding, a minimum size and Material colors | `Button` + `.buttonStyle(.borderedProminent / .bordered / .plain / custom)` |

The order row matters most for the owner's pipelining question. Both platforms have an
order-sensitive chain, but **the same chain read left to right means opposite things on the
two**. Compose's first modifier is the outermost. SwiftUI's first modifier is the innermost,
and each one wraps the view built so far. The idiom for "padding inside a rounded fill" is
`clip().background().padding()` in Compose and `.padding().background()` in SwiftUI. A DSL that
kept "the platform's order" would have to choose one platform's reading direction and reverse
the chain for the other.

### What twinui emits for Card today

Card's 24 attributes are read in `check.rs:1422-1467` (defaults there: spacing 8, padding 16,
radius 12, border width 1; `size` or `width` force `rigid`, and `size` forces `center`). The
emitters build a Column out of primitives, without Material's Card or Surface:

| | Compose (`kotlin.rs:440-512`) | SwiftUI (`swift.rs:309-385`) |
|---|---|---|
| container | `Column(modifier = …, verticalArrangement = Arrangement.spacedBy(n) / Center, horizontalAlignment)` | `VStack(alignment: .leading/.center, spacing: n) { … }` |
| fill | `Modifier.fillMaxWidth()` (or `weight(1f)` in a Row) unless rigid (`base()`, `kotlin.rs:370`) | `.frame(maxWidth: .infinity, alignment:)` unless rigid (`swift.rs:335`) |
| order, outer → inner | size/width/height/widthIn (444-456), testTag (457), alpha (459-465), shadow (468), clip + background (470), progress sweep (472), border (478), clearAndSetSemantics + clickable (481-487), padding (490) | written inner → outer: padding (322), frame (327-334), background (350), overlay strokeBorder (355), shadow (358), opacity (360-370), contentShape + onTapGesture + accessibility (372-383), then `.accessibilityIdentifier` from Tagged (307) |

Both columns describe the same box: size is the outer box, the fill and border are clipped to
the radius, the whole box is the tap target, and the padding is inside. Each emitter writes it
in its own platform's reading direction. **twinui already normalizes modifier order**; it has
done so since Card existed. Column and Scroll's `background` + `padding` follow the same model
(`kotlin.rs:521-526`, `swift.rs:395-403`).

Why not Material's Card or Surface? A clickable `Surface` or `Card(onClick)` reserves Material's
48 dp minimum interactive size. That would change nijii's 40-point edit buttons and 44-point
circle actions. It also brings tonal elevation, Material content colors and a ripple, none of
which iOS has. The emitted Column is the only way to draw the same card on both platforms.

### Where twinui mirrors and where it invents

| twinui | Compose | SwiftUI | |
|---|---|---|---|
| Column / Row / Stack / Scroll / List | Column / Row / Box / verticalScroll Column / LazyColumn | VStack / HStack / ZStack / ScrollView / List | mirrors |
| `spacing:` | `Arrangement.spacedBy` | `spacing:` | mirrors (twinui always writes the number; SwiftUI's own default is adaptive) |
| Text, Icon, Image, Toggle, Divider | Text, Icon, Image, Switch, HorizontalDivider | Text, Image(systemName:), Image, Toggle, Rectangle | mirrors |
| Button | Material `Button` / `TextButton` (`kotlin.rs:787`) | `Button` + `.borderedProminent` / `.borderless` (`swift.rs:589`) | mirrors, and looks native: nijii uses it **0** times, notes 9 |
| Card | Column + modifier chain | VStack + modifiers | **invented** (Material's Card has the same shape, a Column with chrome, but isn't used) |
| Modal | `Dialog` with its own scrim and window settings | an overlay `ZStack` in the screen | invented |
| Flow | `FlowRow` | `TwinFlow` (runtime) | mirrors Compose, invented on iOS |
| `Spacer()` / `Spacer(size:)` | `Spacer(weight(1f))` / `Spacer(height)` | `Spacer()` / `Color.clear.frame` | mirrors (the flexible one differs: SwiftUI keeps a minimum length) |
| Containers fill across; the first Text in a Row fills; `rigid` opts out (`row_parents`, `kotlin.rs:49`, `swift.rs:21`) | `fillMaxWidth` / `weight(1f)` added | `.frame(maxWidth: .infinity)` added | **invented**; both platforms hug by default |
| `align` across / `justify` along | | | invented vocabulary (2879e91) |
| shadow: one number | `Modifier.shadow(n.dp)` (elevation) | `.shadow(color: .black.opacity(0.12), radius: n, y: n/2)` | invented mapping between two different shadow models |
| action | `clickable(role = Button)` (ripple, merged semantics) | `.onTapGesture` + `.accessibilityElement(.combine)` + `.isButton` (no pressed state) | invented, and not equal: Android shows press feedback and iOS doesn't |
| defaults, looks (theme.toml) | | | invented, inlined at check time (`check.rs:2003-2059`) |

So the answer to "are we trying to abstract?" is yes. An app with its own look (nijii) can only
be expressed one level above the native components, as primitives plus modifiers. An app that
wants the platform's look (notes) can use the mirrored controls. Card made sense as a first
step, but it is a bundle of the shared modifier set fixed to one element.

### Do the two platforms agree on what twinui would expose?

| Primitive | Agree? | What twinui has to decide |
|---|---|---|
| vertical/horizontal stack with gap, alignment | yes | defaults (twinui already writes them) |
| layered box with alignment | yes | — |
| padding, fixed size, min width, opacity, test ID, accessibility label | yes | order (see below) |
| background, border and clip with a corner radius | yes, spelled differently (`clip().background().border(shape)` vs `.background(in:)` + `.overlay(strokeBorder)`) | one `radius` for all three |
| tap | partly: Compose `clickable` gives a ripple; SwiftUI `onTapGesture` gives nothing, `Button(.plain)` gives a pressed state | whether to switch iOS to `Button { } label: { }.buttonStyle(.plain)` |
| margin (space outside the background) | neither has the word; both have it as padding placed outside the background | a word (`margin`) or ordered syntax |
| fill / hug | both hug by default; fill is `fillMaxWidth`/`weight` vs `.frame(maxWidth: .infinity)` | explicit `fill`, or today's implicit rule |
| shadow | no: elevation vs Gaussian blur | keep the one-number mapping |
| wrapping flow | no (Compose only) | runtime on iOS (done) |
| modifier order | **no: opposite reading directions** | normalize (today) or choose one and reverse |

## 2. Levels of abstraction

| Level | Compose | SwiftUI | twinui today | Missing |
|---|---|---|---|---|
| 1. Layout primitives | Column, Row, Box, FlowRow, LazyColumn, Spacer | VStack, HStack, ZStack, List, Spacer | Column, Row, Stack, Flow, Scroll, List, Spacer, Modal | a childless shape (today `Card { Spacer(size: 0) }`, 6 in nijii) |
| 2. Modifiers | `Modifier` chain on everything | view modifiers on everything | **no level of its own.** Only `id:` (Tagged, `check.rs:1346`/`1994`, threaded into each element's own chain at `kotlin.rs:383-387`) and `look:` apply to every element; Card's 24 attributes are the rest, on one element. Column/Scroll have `background`+`padding` | the shared set |
| 3. Looks / styles | `Modifier` extension functions, `…Defaults`, MaterialTheme | `ViewModifier`, `ButtonStyle` and friends, environment | theme.toml tokens, `[defaults.Element]`, `[look.name]`: unordered bags, merged into the node before checking (`check.rs:2003-2059`) | composable looks; looks named in the generated code (as `ViewModifier` / `Modifier.x()`) |
| 4. Native controls | Material Button, Switch, TextField, Card | Button, Toggle, TextField | Button, Toggle, TextField (drawn the app's way when it has a look) | — |
| 5. User components | `@Composable` functions, with content lambdas | `View` structs, with `@ViewBuilder` content | `component Name(params) { … }`: macro substitution. **No children**: `"{name} has no children"` (`check.rs:2093-2094`); a use takes `id:` only (`check.rs:2072`) | a content slot; modifiers on a use |
| 6. Screens | composable + ViewModel | View + ObservableObject | `screen!` (state, impl, view) | — |

Card sits across levels 1, 2 and 3 at once: a Column (1), with background, border, radius,
padding, size, shadow, opacity, action and label (2), and `[defaults.Card]` making nijii's chrome
the default (3). That is why it reached 24 attributes and why 77 of nijii's 148 Cards are
buttons. Nothing else can carry an action or a fill.

Card vs Box is not the lever. Each level should do its own job:

- **Level 1:** `Box` is Stack. Compose's name for twinui's Stack (`kotlin.rs:626-638` emits
  `Box(contentAlignment = …)`) is `Box`, and SwiftUI's is ZStack. A new "plain Box" next to
  Stack would give twinui two layered containers, and the one called Box would not be
  Compose's Box. Let Stack take zero children and the shared modifiers (a dot, a knob, a step
  marker), and consider renaming it `Box`.
- **Level 2:** the shared set (§5) on every element, components included.
- **Level 3:** Card becomes `[look.card]` (today's `[defaults.Card]`), usable on a Column *or a
  Row*. Most "button Cards" are `Card { Row { Icon Text } }`, which is a Row with a look. Keep
  `Card(…)` as an alias for `Column(look: card, …)` so 148 uses don't have to change at once.
- **Level 5:** Card can't become a user component today, because components take no children.
  A content slot (`component Panel(title) { Column(look: panel) { Text(title) content } }`) is
  what would let apps define Card-like and Button-like pieces themselves. It's a separate,
  smaller change, and it is what SwiftUI and Compose do.

## 3. Three candidate syntaxes

All three use the same vocabulary: the shared set of §5, `gap:` for spacing, `margin_*` for the
space outside, `frame:` for a fixed box. Only the syntax and the order semantics differ.

### A. Chained modifiers (the pipeline)

```rust
Text(place.risk, style: small, weight: semibold, color: error).padding(x: sm, y: xxs).rigid()
    .background(risk_high_wash, radius: radius_sm).border(risk_high_border, radius: radius_sm)
```

- **Grammar:** `Kind(args) (.name(args)?)* |bindings|? { children }?`. The chain goes before the
  children, as in Rust builders. Putting it after `}` (SwiftUI's place) leaves a container's
  padding 30 lines below its head. syn parses it with no ambiguity, because no node starts with
  `.`. The prototype parses all three snippets.
- **Order:** kept, and that is the point of a chain. One reading direction has to win. Chosen
  here: SwiftUI's (each step wraps what's before), so `.padding(lg).look(card).padding(bottom:
  md)` is inner padding, the card, then a margin. The Compose emitter reverses the chain. Costs
  that showed up in the rewrites:
  - Radius is per layer (`background(…, radius:)`, `border(…, radius:)`), as in SwiftUI. A
    single `.radius()` would either be a hidden "shape for what follows" (normalizing again) or
    clip the border's corners. A is 2.5% longer than B in characters for this reason.
  - Looks and `[defaults]` are unordered bags (`with_theme`). In a chain they must become
    ordered lists, and they need a position. `[defaults.Card]` has no place in a chain, so A
    writes `Column(…).padding(lg).look(card)`. Overriding one part of a look (`Card(radius:
    radius_xl)` in snippet 3) is no longer a key replacement: A spells the card out.
  - `padding` means two things: inside if written before the background, outside if written
    after. Today `Card(padding: lg)` is always inside.
  - Scroll's `padding` is content inset, which a chain step outside the scroll can't express, so
    it stays an element argument (`Scroll(padding: lg).background(…)`).
  - In the three snippets, order is used for exactly one thing: two margins (`padding(bottom:)`
    after a background). The prototype counts one repeated modifier per chain in snippets 1
    and 2, and nothing else.
- **Gains:** modifiers on component uses with no clash against parameter names
  (`Detail(label: …).action(maps_viewed)`); multi-argument modifiers (`padding(x:, y:)`); familiar
  to SwiftUI developers.
- **rust-analyzer** (`rust.rs:361-398`): a modifier ref (`::twinui::view::Text::padding`, or a
  `padding` module with consts `x`, `y`, `bottom` for the sub-arguments). One new hazard: a
  dangling `.` while typing. `Text(x).` followed by `Spacer(size: 4)` on the next line parses as
  a modifier named `Spacer`, and if the parser errors instead, `expand_screen` returns only
  `compile_error!` (`lib.rs:43-46`). The whole screen then drops out of the editor, which is the
  failure the spike's editor part was built to avoid. The prototype's fix (6 lines): a modifier
  is snake_case, so an UpperCamel name after `.` is noted as a dangling dot and parsed as the
  next sibling. With that, the half-typed form (`Text | Spacer`) and rust-analyzer's completion
  placeholder (`Text .intellijRulezz | Spacer`) both parse (`cargo run -- --probe`). Not
  checked against rust-analyzer itself.

### B. Attributes, shared by every element, one box model (normalized)

```rust
Text(place.risk, style: small, weight: semibold, color: error, rigid: true, radius: radius_sm,
     background: risk_high_wash, border: risk_high_border, padding_x: sm, padding_y: xxs)
```

- **Grammar:** today's, unchanged (`ast.rs` Node). The B snippets parse with the current grammar.
- **Order:** normalized to one box model, written once per emitter: margin, then frame/size (the
  border box, which is also the tap target), then shadow, clip, background and border with
  `radius`, then padding, then content. This is what `kotlin.rs:444-494` and `swift.rs:320-382`
  already do for Card, extracted and applied to every element. Margin is the only thing order
  would add for nijii, and it gets its own word.
- Looks and defaults stay bags, so the shipped `with_theme` keeps working unchanged.
- **rust-analyzer:** nothing new. Shared names are refs like any attribute
  (`ViewRef::Attribute`, `rust.rs:370`); `vocabulary()` lists them per element, so completion on
  `Row(mar|` offers `margin_bottom`. Half-typed input behaves as today (`--probe`: `Text(x, padd)`
  parses; `padding: ` with no value yet fails, as it already does).
- **Weakness:** component uses. `Detail(label: …)` has a `label` parameter, and `label` is also
  a shared modifier. In snippet 3, B keeps a `Column(action:, id:) { Detail(…) }` wrapper where
  A and C put the action on the use (one line more). The fix is either "shared names that aren't
  parameters apply to the component's root, and a clash is an error", or C's block for uses only.

### C. A modifier block (normalized, separated)

```rust
Text(place.risk, style: small, weight: semibold, color: error) [rigid, radius: radius_sm,
    background: risk_high_wash, border: risk_high_border, padding_x: sm, padding_y: xxs]
```

- **Grammar:** `Kind(args) [item, …] |bindings|? { children }?`; an item is `name: value` or a bare
  name (a look, or a flag such as `rigid`). syn's `bracketed!`; no ambiguity.
- **Order:** normalized, as B. Within the block, bare names are looks, so `[card, warning]`
  composes looks (the spike's open question 3) without new syntax.
- It separates what an element *is* (parens) from how it's *dressed* (brackets), and works on
  component uses (`Detail(…) [action: maps_viewed]`) with no namespace clash.
- **rust-analyzer:** as B; the brackets bound a half-typed item (`[padd]` parses).
- **Cost:** a second argument list to learn, and every rule ("is `align` an argument or a
  modifier?") has to be decided per element. Line counts match B.

Rejected without a rewrite: wrapper elements (`Padding(lg) { Background(card) { … } }`, as in
Flutter), which add the nesting we want to remove; a `|>` operator, which is the same as A in
non-Rust tokens and collides with `|bindings|`.

## 4. Three nijii snippets, rewritten

The snippets, from the spike branch (after defaults and looks):

1. **A busy button card:** a Place in Destinations' list (`destinations.rs:467-512`): a tappable
   Card holding a Row (category tile, name, edit button), a Row of four badge Cards, a tappable
   address, and the `Spacer(size: md)` after it.
2. **A form with Spacers:** the Contacts form (`contacts.rs:308-360`): headline, fields, the phone
   field written out, the role chips, the notify row, the trailing Spacer.
3. **A modal:** Destinations' detail dialog (`destinations.rs:525-565`).

Each rewrite keeps the generated UI's meaning (same colors, borders, radii, paddings, test IDs),
keeps line widths within today's widest line of the snippet (±2 columns), and adds no new looks,
apart from one `look: card`, which is today's `[defaults.Card]` renamed. Files:
`modifiers-and-box/snippets/*.{today,a,b,c}`, counted by `count.py`:

| snippet | | today | A chain | B attributes | C block |
|---|---|---|---|---|---|
| 1. place card | lines | 46 | 31 | 31 | 31 |
| | closing-brace lines | 15 | 8 | 8 | 8 |
| | Spacers | 1 | 0 | 0 | 0 |
| | characters | 1,680 | 1,501 | 1,461 | 1,446 |
| 2. contact form | lines | 53 | 44 | 44 | 44 |
| | closing-brace lines | 7 | 6 | 6 | 6 |
| | Spacers | 7 | 0 | 0 | 0 |
| | characters | 2,611 | 2,626 | 2,600 | 2,600 |
| 3. detail modal | lines | 41 | 34 | 35 | 34 |
| | closing-brace lines | 14 | 10 | 11 | 10 |
| | Spacers | 0 | 0 | 0 | 0 |
| | characters | 1,565 | 1,463 | 1,391 | 1,386 |
| **total** | lines | **140** | **109** (−22%) | **110** (−21%) | **109** (−22%) |
| | closing-brace lines | **36** | **24** (−33%) | **25** (−31%) | **24** (−33%) |
| | Spacers | **8** | **0** | **0** | **0** |
| | elements (parser) | 81 | 61 | 62 | 61 |

Three syntaxes, the same result. The savings come from flattening:

- `Card { Row { … } }` becomes `Row(look/chrome, action) { … }`: one head and one `}` fewer.
- `Card { Text }` and `Card { Icon }` become the leaf with modifiers (badges, the edit button,
  the category tile).
- Invisible tap targets lose `background: clear, border: clear, radius: 0, padding: 0, spacing:
  0`. A Row with an action has no chrome to cancel.
- Spacers become `margin_bottom` / `gap` / the container's `padding_bottom`.

The edit button, today and in B, with what each emits (from the emitter code, `kotlin.rs:440-512`,
`swift.rs:309-385`):

```rust
// today: a Card around an Icon
Card(action: edit(index), id: place.edit_tag, size: 40, radius: radius_md, background: clear,
     border: clear, padding: 0) {
    Icon("pencil", size: 18, color: primary_600, label: t("common:edit"))
}
// B
Icon("pencil", size: 18, color: primary_600, label: t("common:edit"), action: edit(index),
     id: place.edit_tag, frame: 40, radius: radius_md)
```

```kotlin
// today
Column(
    modifier = Modifier.size(40.dp).testTag(place.editTag).clip(RoundedCornerShape(8.dp)).background(Tokens.clear)
        .border(1.dp, Tokens.clear, RoundedCornerShape(8.dp)).clickable(role = Role.Button) { … }.padding(0.dp),
    verticalArrangement = Arrangement.Center,
    horizontalAlignment = Alignment.CenterHorizontally,
) { Icon(imageVector = Icons.Filled.Edit, …, modifier = Modifier.size(18.dp)) }
// B: one node; nothing drawn that can't be seen
Icon(imageVector = Icons.Filled.Edit, …, modifier = Modifier.size(40.dp).testTag(place.editTag)
    .clip(RoundedCornerShape(8.dp)).clickable(role = Role.Button) { … }.wrapContentSize().size(18.dp))
```

```swift
// today: VStack { Image(…) }.padding(0).frame(width: 40, height: 40).background(…clear).overlay(…clear…)
//        .contentShape(…).onTapGesture { … }.accessibilityElement(children: .combine)…
// B:     Image(systemName: "pencil").font(.system(size: 18))….frame(width: 40, height: 40)
//        .contentShape(RoundedRectangle(cornerRadius: 8)).onTapGesture { … }…
```

### Across nijii

`estimate.py` parses every view and component into a tree and counts what the shared set
absorbs. It counts only unambiguous merges and doesn't count shorter attribute lists:

| Pattern | Count | Lines | Brace lines | Spacers |
|---|---|---|---|---|
| `Card { Row/Column/Flow }`, the container takes the Card's modifiers | 42 | 84 | 42 | |
| `Card { Text }`, the Text takes them | 41 | 41 | 41 | |
|   of which the Card filled across, so the Text needs `fill` | 29 | | | |
| `Card { Icon }`, the Icon takes `frame:` | 18 | 18 | 18 | |
| `Card { Spacer(size: 0) }`, a childless Box/Stack | 6 | 0 | | 6 |
| Spacer first or last among its siblings → padding / margin | 58 | 58 | | 58 |
| Spacer between siblings, in 15 uniform containers → `gap:` | 17 | 17 | | 17 |
| Spacer between siblings, nijii's rhythm → `margin_*` on a neighbour | 69 | 69 | | 69 |
| `Column { Spacer X }` wrappers that exist for a margin | 4 | 8 | 4 | |
| **total** | | **295** of 1,829 (−16%) | **105** of 496 (−21%) | **150** of 153 |

The 3 Spacers left are flexible `Spacer()` (push to the end), which stay. The 20 invisible tap
targets are among the merges. About 105 nested layout nodes disappear from the generated Compose
and SwiftUI.

Calibration: run on the three snippets (wrapped in a `components!`), the estimate predicts 22
lines, 11 brace lines and 8 Spacers. The hand rewrite removed 31, 11 and 8. Brace and Spacer
counts match exactly. Lines are under because the estimate doesn't count heads that get shorter.
App-wide, that puts the line saving at **≈295 to ≈415** (−16% to −23% of the view language). If
the owner prefers nijii's rhythm Spacers to stay visible as Spacers, subtract 69 lines and 69
Spacers.

For comparison, conditional values (the spike's option 6) would remove more lines from snippet 1
than any syntax. The three risk badges are the same Text in three `if`s that differ only in
colors: 12 lines in B, which would be 2.

## 5. Recommendation

**B: attributes, shared by every element, one normalized box model.** It is what the emitters
already do for Card, so the generated code keeps its shape. Looks and defaults stay bags. The
editor part needs nothing new. It gets the same line, brace and Spacer savings as the chain.
The chain's only gain for nijii, margins, gets its own word. Add C's bracket block later only if
modifiers on component uses can't be done with B's names (see the questions).

The shared set, on every element and on component uses (applied to the component's root):

| Group | Names | Note |
|---|---|---|
| test and identity | `id`, `look` | as today |
| space inside | `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom` | Scroll: content inset, as today |
| space outside | `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom` | new. Modal's `padding` becomes `margin` |
| chrome | `background`, `border`, `border_width`, `border_style`, `radius`, `shadow` | `radius` shapes background, border, clip and tap highlight together |
| size | `frame` (fixed square), `width`, `height`, `min_width`, `fill`, `rigid` | `frame` because `size` already means Icon points, Image size and Spacer length |
| state and touch | `action`, `label`, `enabled`, `dimmed`, `opacity` | `label` is the accessibility words of the tappable element |
| containers | `gap` (= `spacing`), `align`, `justify` | Column, Row, Flow, Scroll, Stack |

Card becomes `[look.card]` plus an alias (`Card(…)` = `Column(look: card, …)`). Stack takes zero
children and is renamed `Box` (or keeps its name). `progress`/`progress_color` stay on Column only.

**What changes in the generated code.** Each emitter gets one function that turns the shared set
into a modifier chain (Compose, outer to inner: margin padding, size, testTag, alpha, shadow, clip,
background, border, semantics and clickable, padding) or a modifier list (SwiftUI, inner to outer).
It is lifted from the Card arm (`kotlin.rs:444-494`, `swift.rs:320-382`). The `tag: &str` that
Tagged already threads into every element's own modifier (`kotlin.rs:380-393`) becomes that
chain, so no element gets a wrapping layout. Merged Cards emit one container (`Row(modifier =
chain)` / `HStack{}.modifiers`) instead of two; leaves carry their own chrome. `background:
clear` / `border: clear` stop emitting invisible draws. Layout changes to verify:

- A Text or Icon that replaces a filling Card needs `fill` (29 cases).
- Same-color borders on translucent fills (`category_tile`) are kept in the rewrites. Dropping
  them (64 Cards) would change a 1-point ring.
- Spacers that become margins move from a separate `Spacer`/`Color.clear` node to `padding` on the
  neighbour. The test ID must sit inside the margin (Compose: `testTag` after the margin's
  `padding`), or a test's bounds grow by the margin.

**Migration cost.** Checker: a `Common` reader used by every element arm, replacing Card's
24-attribute block and Column/Scroll's `look()`, about 150 lines. The emitters: the extracted
chain and a `fill` rule, about 200 lines each. The editor and reference come free from
`vocabulary()`. nijii: a tree rewrite driven by `estimate.py`'s patterns (merges, Spacers to
margins, `spacing` to `gap`), then a hand review of the 29 fills. Verify with `scripts/ui-diff`
over all nijii states; byte-identity is gone. Estimate: about 1.5 weeks, in line with the
previous spike's 1–2. `spacing` can stay as an alias, so the change is additive until the
rewrite lands.

## Questions for the owner

1. **Normalize or keep order?** Recommended: normalize (one box model, `margin_*` for the
   outside). Do you want ordered layering anywhere (a fill inside a border inside a second
   fill)? nijii has no such case.
2. **Chain sugar at all?** Should `.padding(…)` exist as another spelling of the same normalized
   attributes, for people coming from SwiftUI? It's cheap to parse, but it adds a second
   spelling and the dangling-dot recovery.
3. **Modifiers on component uses:** shared names that aren't parameters apply to the root (a
   clash like `Detail(label:)` is an error), or a `[…]` block (C) for uses?
4. **Fill rule:** keep "containers fill across, the first Text in a Row fills" with `rigid`, or make
   fill explicit everywhere (`fill: true`) once leaves can carry chrome? It affects 29 merges now
   and every Row later.
5. **Stack → Box?** Rename to Compose's word, and allow childless; or keep Stack?
6. **Card:** a look plus an alias (recommended), or remove the element and write `Column(look:
   card)`?
7. **Rhythm Spacers:** turn nijii's 69 non-uniform between-Spacers into `margin_*` on a
   neighbour, or leave them as Spacers (visible rhythm, 69 more lines)?
8. **`size` vs `frame`:** OK to use `frame` for the fixed box, leaving `size` to Icon, Image and
   Spacer?
9. **iOS press feedback:** switch tappables from `.onTapGesture` to `Button { } label: { }
   .buttonStyle(.plain)` so iOS gets a pressed state like Android's ripple?
10. **Component content slots** (children in a `component`): worth doing next, so apps can define
    Card- and Button-like pieces themselves?

## Files

- `docs/spikes/modifiers-and-box/snippets/`: the three snippets today and in A, B, C.
- `docs/spikes/modifiers-and-box/count.py`: their lines, brace lines, Spacers, characters, widths
  (`python3 -I count.py snippets`).
- `docs/spikes/modifiers-and-box/estimate.py`: the app-wide pattern count
  (`python3 -I estimate.py ../../../examples/nijii/src`).
- `docs/spikes/modifiers-and-box/parse/`: the throwaway syn parser (its own workspace):
  `CARGO_TARGET_DIR=/tmp/modparse cargo run --offline -- ../snippets/*` parses every snippet,
  and `-- --probe` shows half-typed input.
