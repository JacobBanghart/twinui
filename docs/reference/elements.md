<!-- Generated from the checker (crates/twinui-dsl/src/reference.rs); TWINUI_BLESS=1 cargo test -p twinui-dsl --test reference rewrites it. -->

# The view language

Every element, and every attribute it takes. Lengths take a number or a theme.toml `[spacing]`/`[radius]` token, colors a `[colors]` role. Any element takes `id:`, and `look:` (a theme.toml `[look.name]`, or several, `look: [tile, warning]`: attributes it gets unless it gives them, a later look's over an earlier's); theme.toml's `[defaults.Element]` gives every element of a kind what it doesn't say.

Every element has one box, written the same on each: from the outside in, `margin*`, the size (`frame:`, `width:`, `height:`, `min_width:`, `fill:`), `shadow:`, then the `background:` and `border:` clipped to one `radius:`, then `padding*`, then the content. The order is the box model's, not the order written. What the platform draws itself (Button, Toggle, Picker, Segmented, Slider, DatePicker) takes the size and margin parts, and a Spacer is only space; a Native view's attributes are its own, but for `id:`. Nothing fills unless it says `fill: true`: in a Column it's as wide as the column, in a Row it takes a share of what's free. What has no size of its own (TextField, Canvas, Progress, Toggle, the inputs, Flow, Scroll, List, Divider) takes the space anyway, and so does what's centered along its own width (`Row(justify: center)`, `Text(align: center)`); `fill: false` says otherwise. A screen's root Column is the screen unless it says `fill: false`; a root of its natural size sits at the top and the start.

## The theme

An app's theme.toml, next to its Cargo.toml: `[spacing]` and `[radius]` (lengths), `[palette]` (raw colors: `white = "#FFFFFF"`, `indigo = { 700 = "#4A55B8" }`), `[colors]` (roles: a palette name, one at an alpha, `"white@40%"`, or a hex; once or `{ light, dark }`; `on = "role"` names the color of content on it), `[text]` (`{ size, line, weight, tracking, font_padding, max_scale }`), `[defaults.Element]`, `[look.name]`, and `[platform] dynamic_color` (Android's wallpaper colors under the theme's; on only for a theme without colors).

Views name roles, never the palette: a palette name in a view is an error that names the roles of that color. Looks and defaults may name the palette. Text styles scale with the user's text size on both platforms (iOS: Dynamic Type, relative to the UIKit style nearest the size), at most `max_scale` times.

The color roles twinui knows. Its elements read them where the view says nothing, and they become Material's color scheme (so its Button, Switch, fields and dialogs wear them) and iOS's tint:

| role | read by | Material |
|---|---|---|
| `background` | Behind the screen; content on it is `text`. | background |
| `surface` | A Card's fill when it names none; content on it is `text`. | surface, surfaceContainerLowest, surfaceContainerLow, surfaceContainer, surfaceContainerHigh, surfaceContainerHighest |
| `text` | A Text's and an Icon's color when they name none and sit on no fill with its own `on`. | onBackground, onSurface |
| `text_secondary` | A `caption`'s color when the app has no caption style of its own. | onSurfaceVariant |
| `border` | A Card's edge when it names no fill. | outline, outlineVariant |
| `primary` | The accent: Progress and a Card's progress, Material's filled controls, iOS's tint. | primary |
| `on_primary` | Content on `primary` (unless `primary` names its own `on`). | onPrimary |
| `error` | Errors; a destructive Button. | error |
| `on_error` | Content on `error` (unless `error` names its own `on`). | onError |

The type roles: `style: title` and the rest name the app's style of that name, from theme.toml's `[text]`, and they become Material's typography. Without the app's style, `title`, `headline`, `body` and `caption` are the platform's; `display`, `label` and `small` are an error until theme.toml's `[text]` has them. A view names any other style the app's `[text]` has the same way.

| style | for | Material | without the app's style |
|---|---|---|---|
| `display` | Big numbers and splash titles. | displayLarge, displayMedium, displaySmall | an error: add it to theme.toml's `[text]` |
| `title` | A screen's title; a dialog's. | headlineLarge, headlineMedium, headlineSmall | SwiftUI's `.title`, bold, Material's headlineMedium |
| `headline` | A section's heading. | titleLarge, titleMedium, titleSmall | SwiftUI's `.headline`, Material's titleMedium |
| `body` | Text's default; a dialog's message, a field's text. | bodyLarge, bodyMedium | SwiftUI's `.body`, Material's bodyLarge |
| `label` | A control's label (Material's buttons). | labelLarge, labelMedium | an error: add it to theme.toml's `[text]` |
| `caption` | Secondary text, smaller. | bodySmall | SwiftUI's `.caption`, Material's bodySmall |
| `small` | The smallest text. | labelSmall | an error: add it to theme.toml's `[text]` |

## Expressions

Where an element reads a bool (`if`, `shown:`, `enabled:`, `dimmed:`), words (Text, `id:`) or a number (`progress:`, Progress, sizes and widths), the view may write a Rust expression instead of a name: `if !notes.is_empty()`, `Text(format!("{}/{}", done, total))`, `Progress(done as f64 / total as f64)`, and in a row `if task.pinned && !task.done`. The macro makes each a method of the state (`expr_notes_is_empty`), so rustc checks it where it's written, and the native screen reads its value like a field's, again whenever an action changes it.

- One expression: no closures (`|s| …`), blocks or statements. An `if`/`else` or `match` between expressions is one. Logic that needs more goes in a `fn` on the impl, called as `self.method()`.
- Name the state's fields bare (`notes`: a Copy field by value, any other by reference), its methods as `self.method()`; call functions by name (`tr(…)`), and give anything else from outside the screen its path (`crate::x`).
- Text shows a String, &str, char, number, or an Option of one (None shows nothing). Rust writes every number a view shows, a bound field's too: `1.0` shows `1` on both platforms.
- A row expression reads the row's item or index. The list is then shown as one generated record per row (`BoardTasksRow`: the item's fields and each expression's value), so a row's values arrive together. `if`, Text and `id:` take one in `for` and List rows; other attributes take expressions of the state.
- A panic in an expression (or any of the screen's code) logs the screen, the expression and its view line (logcat, or stderr on iOS), then the app crashes, in debug and release builds alike.

## Values chosen by the state

An attribute that takes a color, a number or a keyword (`weight:`), and Icon's symbol, can choose between its values: `background: if overdue { error } else { accent }`, `border_width: if chosen { 2 } else { 1 }`, `Icon(if open { "chevron.up" } else { "chevron.down" })`, with any number of `else if`s. The test is anything an `if` takes, a row's too (`if !filter.selected { clear } else if filter.flagged { warning } else { primary }`); each branch is checked as the attribute's own value. The native code picks the value, so the element stays the same element (a field keeps its focus).

## Translations

Where an element takes words, `t("ns:key")` shows the message `key` of the catalog's namespace `ns` (twinui.toml `[i18n]`) in the app's language. Arguments fill its `{{placeholders}}`: `t("common:nItems", count: items.len())`, `t("notes:deleteModal.message", title: note.title)`. Each is a field, a getter, `item.field`, a literal, or a Rust expression; `count` picks the plural form and `context` the variant. With arguments it's a method of the state (`t_common_n_items`), like an expression. The compiler checks that the key is in the catalog's source language, that the arguments are its placeholders (less the `defaults`), and that a plural gets `count`. In Rust, `twinui::t!("ns:key", name = value)` is the same, checked the same way.

## `if` and `for`

A Modal in an `if` shows while the `if` is true and its `shown:` is. A Modal can't be in a `for` or a List row: it's over the whole screen, so it goes outside the list, and an action of the row chooses what it shows. `id:` on a `for` goes on what it writes for each row. A row's item and index can be named anything: what's taken in Kotlin or Swift is written around.

- `if cond { … } else { … }`: `cond` is a bool field or `&self -> bool` method, `!` to negate, `field == "value"` on a String field, a row's `item.field`, or a Rust expression. SwiftUI `if`, Compose `if`.
- `for item in items { … }` (or `for item, index in items`): the children once per item of a `Vec<String>` or `Vec` of records field, laid out by the parent; not lazy (a long list is a List). `for item, index in items, reorder: moved { … }`: long-press a row and drag it; `fn moved(&mut self, from: u32, to: u32)` gets where it went. SwiftUI `ForEach`, Compose `forEach`.

## Components

`component Name(param, …) { … }`, between a screen's impl and its view, is a piece of view used as `Name(param: value, …)`: its body with each parameter replaced by the value given. A parameter written `param?` may be left out; the attributes it's given in the body are then left out too. Components every screen in a crate uses go in `twinui::components! { … }` in its `src/components.rs`, which must be a module of the crate (`mod components;` in src/lib.rs).

A component takes children where its body says `children`: `component Section(heading) { Card { Text(heading) children } }`, used as `Section(heading: t("settings:account")) { … }`. The children are the screen's: its fields, actions, expressions and the rows around the use. A parameter written alone as an element is a named slot, filled at the use by a block of that name among the children (`Dialog(…) { top { Icon(…) } Button(…) }`); `children?` or `top?` makes a slot optional. Children for a component without a slot, a slot left empty, an unknown slot or one given twice are errors.

The shared attributes (the box model's, and `id`, `look`, `action`, `label`, `enabled`, `dimmed`, `opacity`, `gap`, `align`, `justify`) are reserved: a parameter can't be named like one, and one given at a use goes on the component's root, over what its body says, on each branch of an `if` at the root: `Detail(value: x, margin_top: md, action: open)`.

A use of a component with children is generated as a function of its own: a `@Composable` taking `content: @Composable ColumnScope.() -> Unit` (the slot's scope), and a SwiftUI View generic over `Content: View` with a `@ViewBuilder` init. Words, test IDs, actions, bools and icon names it's given are the function's parameters; other values (tokens, numbers, and a literal shown as Text, which SwiftUI reads as a localized key) are written into it, so uses that differ in those get a function each. A slot in a `for` or a List, a Modal below the component's root, or a shared attribute at the use that reads a row keeps the use written in place. A component that's a Modal is drawn where SwiftUI draws Modals, the screen's overlay.

## The view's arguments

`view(on_enter: load, every_second: tick) { … }`: each takes a `fn(&mut self)` action. Per screen they come in order and in pairs (enter, start, resume … pause, stop, exit); rotation calls none. `on_appear` and `on_leave` are gone: the checker says which to use.

| argument | when |
|---|---|
| `on_enter` | The screen comes to the top of the navigation stack: pushed, uncovered by a pop, or the first screen at launch. Not the app coming back to the foreground. Load what it shows here. |
| `on_exit` | It leaves the top: popped, or covered by another screen. |
| `on_start` | It shows: on top with the app in the foreground (Android ON_START; iOS the scene out of the background). After on_enter, and each time the app comes back. |
| `on_stop` | It stops showing: covered, popped, or the app in the background. |
| `on_resume` | Showing and interactive (Android ON_RESUME; iOS the scene active); also after the shade, a permission dialog or a link. Rarely what a screen means. |
| `on_pause` | No longer interactive (the shade, a dialog, a link), or on its way to on_stop. |
| `every_second` | Each second between on_start and on_stop, the first at the start. |
| `on_back` | Back (the button, the gesture) calls it instead of leaving the screen. |

## Column

Children top to bottom (SwiftUI `VStack`, Compose `Column`).

| attribute | takes | |
|---|---|---|
| `gap` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The gap between children. Default 8; the `card` look's is 0. |
| `align` | start \| center | `center`: children centered across (horizontally). Default start. |
| `progress` | an f64 field or method, or an expression | That much of the width (0 to 1), from the leading edge, filled with `progress_color` behind the content. |
| `progress_color` | a color role, or `if … { a } else { b }` | The `progress:` fill. Default the theme's `primary`. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `frame` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed square, its content centered (a circle with a radius of half the side or more). |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12. |
| `background` | a color role, or `if … { a } else { b }` | A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`. |
| `border` | a color role, or `if … { a } else { b }` | Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |
| `action` | an action | Tapping calls it; it's read as one element, as a button. |
| `label` | words or a String binding | What screen readers and UI tests read for the whole of it, instead of its children's words. |
| `value` | words or a String binding | What it's at, read after its words: a checked row's "Done", a tally's "3 of 5". |
| `actions` | `[(words, action), …]` | Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [("Move up", up(index)), ("Move down", down(index))]` on a row only dragged otherwise. |
| `heading` | true or false | Read as a heading: TalkBack and VoiceOver can jump from heading to heading. |
| `checked` | a bool field or method, or the row item's (`item.done`) | A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state ("Done", "Not done") instead of the platform's. |
| `dimmed` | a bool field or method | Dimmed to half while true, but still tappable. |
| `enabled` | a bool field or method | Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not). |
| `padding` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside, all round. Default 0; the `card` look's is 16. |
| `padding_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside at the sides, where it differs from `padding`. |
| `padding_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above and below, where it differs from `padding`. |
| `padding_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above. |
| `padding_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside below. |
| `padding_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside before the content. |
| `padding_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside after the content. |

## Row

Children side by side, centered vertically (SwiftUI `HStack`, Compose `Row`).

| attribute | takes | |
|---|---|---|
| `gap` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The gap between children. Default 8; the `card` look's is 0. |
| `align` | top | Across the row: `top`; the middle without it. (`align: center` is an error: to center along the row, `justify: center`.) |
| `stacks` | true or false | When its children don't fit side by side at their natural widths (large text, a narrow phone), they stack: a column, with the same gap, at the leading edge (centered with `justify: center`). Compose measures the row's natural width; SwiftUI's ViewThatFits. |
| `justify` | start \| center | Along the row: `center`: the children centered in its width. Default start. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `frame` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed square, its content centered (a circle with a radius of half the side or more). |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. With `justify: center` it does unless it says `fill: false`. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12. |
| `background` | a color role, or `if … { a } else { b }` | A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`. |
| `border` | a color role, or `if … { a } else { b }` | Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |
| `action` | an action | Tapping calls it; it's read as one element, as a button. |
| `label` | words or a String binding | What screen readers and UI tests read for the whole of it, instead of its children's words. |
| `value` | words or a String binding | What it's at, read after its words: a checked row's "Done", a tally's "3 of 5". |
| `actions` | `[(words, action), …]` | Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [("Move up", up(index)), ("Move down", down(index))]` on a row only dragged otherwise. |
| `heading` | true or false | Read as a heading: TalkBack and VoiceOver can jump from heading to heading. |
| `checked` | a bool field or method, or the row item's (`item.done`) | A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state ("Done", "Not done") instead of the platform's. |
| `dimmed` | a bool field or method | Dimmed to half while true, but still tappable. |
| `enabled` | a bool field or method | Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not). |
| `padding` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside, all round. Default 0; the `card` look's is 16. |
| `padding_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside at the sides, where it differs from `padding`. |
| `padding_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above and below, where it differs from `padding`. |
| `padding_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above. |
| `padding_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside below. |
| `padding_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside before the content. |
| `padding_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside after the content. |

## Box

Children layered on each other, each at its natural size (SwiftUI `ZStack`, Compose `Box`). Without children, a shape: a dot, a knob.

| attribute | takes | |
|---|---|---|
| `align` | center \| top_start \| top_end \| bottom_start \| bottom_end | Where the children sit. Default center. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `frame` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed square, its content centered (a circle with a radius of half the side or more). |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12. |
| `background` | a color role, or `if … { a } else { b }` | A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`. |
| `border` | a color role, or `if … { a } else { b }` | Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |
| `action` | an action | Tapping calls it; it's read as one element, as a button. |
| `label` | words or a String binding | What screen readers and UI tests read for the whole of it, instead of its children's words. |
| `value` | words or a String binding | What it's at, read after its words: a checked row's "Done", a tally's "3 of 5". |
| `actions` | `[(words, action), …]` | Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [("Move up", up(index)), ("Move down", down(index))]` on a row only dragged otherwise. |
| `heading` | true or false | Read as a heading: TalkBack and VoiceOver can jump from heading to heading. |
| `checked` | a bool field or method, or the row item's (`item.done`) | A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state ("Done", "Not done") instead of the platform's. |
| `dimmed` | a bool field or method | Dimmed to half while true, but still tappable. |
| `enabled` | a bool field or method | Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not). |
| `padding` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside, all round. Default 0; the `card` look's is 16. |
| `padding_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside at the sides, where it differs from `padding`. |
| `padding_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above and below, where it differs from `padding`. |
| `padding_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above. |
| `padding_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside below. |
| `padding_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside before the content. |
| `padding_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside after the content. |

## Flow

Children in rows that wrap (chips), each at its natural size.

| attribute | takes | |
|---|---|---|
| `gap` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The gap between chips, both ways. Default 8. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12. |
| `background` | a color role, or `if … { a } else { b }` | A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`. |
| `border` | a color role, or `if … { a } else { b }` | Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |
| `action` | an action | Tapping calls it; it's read as one element, as a button. |
| `label` | words or a String binding | What screen readers and UI tests read for the whole of it, instead of its children's words. |
| `value` | words or a String binding | What it's at, read after its words: a checked row's "Done", a tally's "3 of 5". |
| `actions` | `[(words, action), …]` | Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [("Move up", up(index)), ("Move down", down(index))]` on a row only dragged otherwise. |
| `heading` | true or false | Read as a heading: TalkBack and VoiceOver can jump from heading to heading. |
| `checked` | a bool field or method, or the row item's (`item.done`) | A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state ("Done", "Not done") instead of the platform's. |
| `dimmed` | a bool field or method | Dimmed to half while true, but still tappable. |
| `enabled` | a bool field or method | Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not). |
| `padding` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside, all round. Default 0; the `card` look's is 16. |
| `padding_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside at the sides, where it differs from `padding`. |
| `padding_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above and below, where it differs from `padding`. |
| `padding_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above. |
| `padding_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside below. |
| `padding_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside before the content. |
| `padding_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside after the content. |

## Scroll

A vertically scrolling column.

| attribute | takes | |
|---|---|---|
| `gap` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The gap between children. Default 8; the `card` look's is 0. |
| `align` | start \| center | `center`: children centered across (horizontally). Default start. |
| `scrolled` | a bool field | Set true while the content is scrolled past its top (by more than 10 points). |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12. |
| `background` | a color role, or `if … { a } else { b }` | A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`. |
| `border` | a color role, or `if … { a } else { b }` | Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |
| `padding` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside the scrolled content, all round. Default 0. |
| `padding_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside at the sides, where it differs from `padding`. |
| `padding_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above and below, where it differs from `padding`. |
| `padding_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above. |
| `padding_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside below. |
| `padding_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside before the content. |
| `padding_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside after the content. |

## Card

`Column(look: card, …)`: a rounded column on the theme's surface, edged unless it names its own fill, filling across, flush, 16 inside. The `card` look goes on anything: `Row(look: card)`, `Text(look: card)`. `[look.card]` in theme.toml adds to it.

| attribute | takes | |
|---|---|---|
| `gap` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The gap between children. Default 8; the `card` look's is 0. |
| `align` | start \| center | `center`: children centered across (horizontally). Default start. |
| `progress` | an f64 field or method, or an expression | That much of the width (0 to 1), from the leading edge, filled with `progress_color` behind the content. |
| `progress_color` | a color role, or `if … { a } else { b }` | The `progress:` fill. Default the theme's `primary`. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `frame` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed square, its content centered (a circle with a radius of half the side or more). |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12. |
| `background` | a color role, or `if … { a } else { b }` | A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`. |
| `border` | a color role, or `if … { a } else { b }` | Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |
| `action` | an action | Tapping calls it; it's read as one element, as a button. |
| `label` | words or a String binding | What screen readers and UI tests read for the whole of it, instead of its children's words. |
| `value` | words or a String binding | What it's at, read after its words: a checked row's "Done", a tally's "3 of 5". |
| `actions` | `[(words, action), …]` | Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [("Move up", up(index)), ("Move down", down(index))]` on a row only dragged otherwise. |
| `heading` | true or false | Read as a heading: TalkBack and VoiceOver can jump from heading to heading. |
| `checked` | a bool field or method, or the row item's (`item.done`) | A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state ("Done", "Not done") instead of the platform's. |
| `dimmed` | a bool field or method | Dimmed to half while true, but still tappable. |
| `enabled` | a bool field or method | Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not). |
| `padding` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside, all round. Default 0; the `card` look's is 16. |
| `padding_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside at the sides, where it differs from `padding`. |
| `padding_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above and below, where it differs from `padding`. |
| `padding_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above. |
| `padding_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside below. |
| `padding_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside before the content. |
| `padding_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside after the content. |

## Modal

The app's own dialog: its children over a dimmed screen while `shown:` is true.

| attribute | takes | |
|---|---|---|
| `shown` | a bool field or method, or `field == "value"` | Shown while true. Required. |
| `on_dismiss` | an action | Back, or a tap outside, calls it. |
| `scrim` | a color role, or `if … { a } else { b }` | A color dimming the screen (the platform's dimming without it). |
| `max_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The most the content takes. |
| `sheet` | true or false | A bottom sheet: anchored to the bottom edge at its content's height, dragged down to dismiss (Material's ModalBottomSheet, a SwiftUI sheet). It needs `on_dismiss:` (or `dismiss_outside: false`), and takes no `scrim:` (the platform dims). Its `margin:` is the space inside it, none by default. |
| `dismiss_outside` | true or false | `false`: a tap outside does nothing. Default true. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |

## Text

Words: a literal, `t("ns:key", name: value…)`, a binding (String, Option<String>, i32, f64), or a Rust expression (`format!(…)`, `name.len()`). Or, with a block instead, its words in runs: `Text(style: body) { Span("Call ") Span(name, weight: bold, color: accent) }`, with `for` and `if` around Spans, one paragraph that wraps and is read as one.

First, unnamed: the text.

| attribute | takes | |
|---|---|---|
| `align` | start \| center | `center`: centered across the available width (the text's own alignment). |
| `style` | title \| headline \| body \| caption, or a theme.toml [text] style | The type style: the app's own of that name first. Default body (the theme's `body` when it has one). |
| `color` | a color role, or `if … { a } else { b }` | Its color. Without it, the `on` role of the fill it sits on, else the theme's `text` (a `caption` on no fill: `text_secondary`), else the platform's. |
| `weight` | regular \| medium \| semibold \| bold, or `if … { a } else { b }` | Overrides the style's weight. |
| `upper` | true or false | Upper-cased. |
| `lines` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At most this many lines, ending in an ellipsis; at least 1. |
| `tracking` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Extra space between letters, in points. |
| `italic` | true or false | Italic. |
| `strike` | true or false | Struck through. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `frame` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed square, its content centered (a circle with a radius of half the side or more). |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. With `align: center` it does unless it says `fill: false`. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12. |
| `background` | a color role, or `if … { a } else { b }` | A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`. |
| `border` | a color role, or `if … { a } else { b }` | Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |
| `action` | an action | Tapping calls it; it's read as one element, as a button. |
| `label` | words or a String binding | What screen readers and UI tests read for the whole of it, instead of its children's words. |
| `value` | words or a String binding | What it's at, read after its words: a checked row's "Done", a tally's "3 of 5". |
| `actions` | `[(words, action), …]` | Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [("Move up", up(index)), ("Move down", down(index))]` on a row only dragged otherwise. |
| `heading` | true or false | Read as a heading: TalkBack and VoiceOver can jump from heading to heading. |
| `checked` | a bool field or method, or the row item's (`item.done`) | A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state ("Done", "Not done") instead of the platform's. |
| `dimmed` | a bool field or method | Dimmed to half while true, but still tappable. |
| `enabled` | a bool field or method | Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not). |
| `padding` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside, all round. Default 0; the `card` look's is 16. |
| `padding_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside at the sides, where it differs from `padding`. |
| `padding_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above and below, where it differs from `padding`. |
| `padding_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above. |
| `padding_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside below. |
| `padding_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside before the content. |
| `padding_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside after the content. |

## Span

A run of a Text's words with a look of its own (color, highlight, weight, italic, struck through), only in a Text's block: `Text { for part in parts { if part.blank { Span(part.text, background: highlight, weight: bold) } else { Span(part.text) } } }`. Compose's AnnotatedString span, SwiftUI's Texts joined.

First, unnamed: the words.

| attribute | takes | |
|---|---|---|
| `color` | a color role, or `if … { a } else { b }` | Its words' color. Without it, the Text's. |
| `background` | a color role, or `if … { a } else { b }` | A color behind its words only, as a highlighter's (a fill in the words, not a box). |
| `weight` | regular \| medium \| semibold \| bold, or `if … { a } else { b }` | Its words' weight. Without it, the Text's. |
| `italic` | true or false | Italic. |
| `strike` | true or false | Struck through. |

## TextField

An input editing a String field (the platform's outlined field, or the app's look with `style:`/`background:` or theme.toml's [defaults.TextField]).

First, unnamed: the String field it edits.

| attribute | takes | |
|---|---|---|
| `placeholder` | words: "…" or t("ns:key", name: value…) | Shown while empty. |
| `on_submit` | an action | The keyboard's return calls it. |
| `style` | a theme.toml [text] style | The text's style; makes it a styled field (the app's look, not the platform's). |
| `color` | a color role, or `if … { a } else { b }` | The text's color (styled fields; an error on the platform's own). Default as a Text's. |
| `placeholder_color` | a color role, or `if … { a } else { b }` | The placeholder's color (styled fields; an error on the platform's own). |
| `capitalize` | words \| sentences | The keyboard's capitalization (styled fields). |
| `keyboard` | number \| phone \| email | Which keyboard (styled fields). |
| `on_change` | an action | Called after every change, to reformat what was typed (styled fields). |
| `lines` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | More than one: a text area that grows (styled fields). |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Its height; makes it a styled field. Default 48 (80 for a text area, which grows from it). |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | `false`: its natural size. It has none to speak of, so by default it takes the space it's given. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius (styled fields). Default 12. |
| `background` | a color role, or `if … { a } else { b }` | Fill color; makes it a styled field. |
| `border` | a color role, or `if … { a } else { b }` | Border color; makes it a styled field. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |
| `padding` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside the field, around the text (styled fields; an error on the platform's own). Default 16 at the sides, 8 above and below a text area. |
| `padding_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside at the sides, where it differs from `padding`. |
| `padding_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above and below, where it differs from `padding`. |
| `padding_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above. |
| `padding_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside below. |
| `padding_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside before the content. |
| `padding_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside after the content. |

## Button

The platform's button.

First, unnamed: the title.

| attribute | takes | |
|---|---|---|
| `action` | an action | Tapping calls it. Required. |
| `style` | prominent \| plain \| destructive | The platform's button style. Default prominent. |
| `label` | words: "…" or t("ns:key", name: value…) | What screen readers read, instead of the title. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |

## Toggle

A switch bound to a bool field.

First, unnamed: the title.

| attribute | takes | |
|---|---|---|
| `bind` | a bool field | The bool it shows and sets. Required. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | `false`: its natural size. It has none to speak of, so by default it takes the space it's given. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |

## Picker

One of several options, from a menu (Material's exposed dropdown, SwiftUI's `.menu` Picker), bound to the index of the one chosen: `Picker("Size", bind: size, options: ["Small", "Medium", "Large"])`.

First, unnamed: the title.

| attribute | takes | |
|---|---|---|
| `bind` | a u32 field, or a held record's | The index of the option chosen, which it shows and sets. Required. |
| `options` | ["…", t("ns:key"), …], or a Vec<String> field or method | What it chooses between, in order. Required. |
| `color` | a color role, or `if … { a } else { b }` | Its accent (Material's `primary`, iOS's tint): the chosen segment, the slider's track, the picker's value. Default the theme's `primary`. |
| `enabled` | a bool field or method | It can be changed only while true; drawn the platform's disabled way otherwise. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | `false`: its natural size. It has none to speak of, so by default it takes the space it's given. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |

## Segmented

One of a few options, from a row of segments (Material's SegmentedButton, SwiftUI's `.segmented` Picker), bound to the index of the one chosen: `Segmented(bind: unit, options: ["°C", "°F"], label: "Units")`.

| attribute | takes | |
|---|---|---|
| `bind` | a u32 field, or a held record's | The index of the option chosen, which it shows and sets. Required. |
| `options` | ["…", t("ns:key"), …], or a Vec<String> field or method | What it chooses between, in order. Required. |
| `label` | words: "…" or t("ns:key", name: value…) | What screen readers read it as, before its value. Required: neither shows a title. |
| `color` | a color role, or `if … { a } else { b }` | Its accent (Material's `primary`, iOS's tint): the chosen segment, the slider's track, the picker's value. Default the theme's `primary`. |
| `enabled` | a bool field or method | It can be changed only while true; drawn the platform's disabled way otherwise. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | `false`: its natural size. It has none to speak of, so by default it takes the space it's given. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |

## Slider

A number dragged along a track (Material's and SwiftUI's Slider), any value between `min:` and `max:` or in `step:`s: `Slider(bind: volume, max: 10, step: 1, label: "Volume")`.

| attribute | takes | |
|---|---|---|
| `bind` | an f64 field, or a held record's | The number it shows and sets. Required. |
| `min` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The least it sets; may be negative. Default 0. |
| `max` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The most it sets. Default 1. |
| `step` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | It sets `min:` plus a whole number of these (Material draws a tick at each); without it, anything between. |
| `value` | words or a String binding | What screen readers read as its value. Default the number, as Rust writes it (`Text(field)` shows the same). |
| `label` | words: "…" or t("ns:key", name: value…) | What screen readers read it as, before its value. Required: neither shows a title. |
| `color` | a color role, or `if … { a } else { b }` | Its accent (Material's `primary`, iOS's tint): the chosen segment, the slider's track, the picker's value. Default the theme's `primary`. |
| `enabled` | a bool field or method | It can be changed only while true; drawn the platform's disabled way otherwise. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | `false`: its natural size. It has none to speak of, so by default it takes the space it's given. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |

## DatePicker

A day, a time of day, or both, by the bound field's type (SwiftUI's compact DatePicker; on Android a field that opens Material's DatePicker and TimePicker dialogs): `DatePicker("Birthday", bind: birthday)`, `DatePicker("Remind me", bind: remind_at, zone: local)`. A `twinui::Date` and a `twinui::Time` are in no time zone; a moment, an `i64` of ms since the Unix epoch, is shown in `zone:`.

First, unnamed: the title.

| attribute | takes | |
|---|---|---|
| `bind` | a twinui::Date, twinui::Time or i64 field | What it shows and sets, which its type says: a day (`twinui::Date`), a time of day (`twinui::Time`), or both, as a moment (`i64`, ms since the Unix epoch, with `zone:`). Required. |
| `zone` | local \| utc | The time zone a moment is shown and picked in: the phone's (`local`, as it changes) or UTC. Required for an i64, and an error for a Date or a Time, which are in none. |
| `color` | a color role, or `if … { a } else { b }` | Its accent (Material's `primary`, iOS's tint): the chosen segment, the slider's track, the picker's value. Default the theme's `primary`. |
| `enabled` | a bool field or method | It can be changed only while true; drawn the platform's disabled way otherwise. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | `false`: its natural size. It has none to speak of, so by default it takes the space it's given. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |

## List

A lazy list of rows over a Vec field; `|item, index|` names the row; an optional `header(spacing) { … }` scrolls with it.

First, unnamed: the Vec field.

| attribute | takes | |
|---|---|---|
| `on_select` | an indexed action | Tapping a row calls it with the row's index. |
| `key` | a String or i32 field of the row's record | Each row's identity (Compose `key`, SwiftUI `ForEach(id:)`): rows keep their state and scroll position across inserts above them. Must be unique; opt-in. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12. |
| `background` | a color role, or `if … { a } else { b }` | A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`. |
| `border` | a color role, or `if … { a } else { b }` | Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |
| `padding` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space around the rows. Default 0. |
| `padding_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside at the sides, where it differs from `padding`. |
| `padding_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above and below, where it differs from `padding`. |
| `padding_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above. |
| `padding_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside below. |
| `padding_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside before the content. |
| `padding_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside after the content. |
| `header(gap)` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The gap between the header's children. Default 12. |

## Canvas

A wgpu surface drawing a WGSL shader.

| attribute | takes | |
|---|---|---|
| `shader` | a path to a .wgsl file | The fragment shader, validated at compile time. Required. |
| `uniforms` | `fn …(&self) -> [f32; 4]` | Read every frame, passed as `twin.user`. Required. |
| `animate` | a bool field or method | Draw every frame only while true; otherwise once per change. |
| `label` | a string literal | What screen readers read. Required. |
| `value` | a binding | What changes, read after the label. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Its height. Default 200. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | `false`: its natural size. It has none to speak of, so by default it takes the space it's given. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius. Default 12. |
| `background` | a color role, or `if … { a } else { b }` | A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`. |
| `border` | a color role, or `if … { a } else { b }` | Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |

## Image

A picture from the crate's assets/ (`asset:`), or from the web (`url:`, with a `placeholder:` while it loads and a `failure:` if it doesn't).

| attribute | takes | |
|---|---|---|
| `asset` | "file.png" in assets/ | The picture, from the crate. It or `url:` is required. |
| `url` | a String field, method or row's field | The picture, from the web: an `https:` address. Loaded at the size it's shown, kept in memory and on disk, and not loaded again as rows scroll; a row that leaves cancels its load. A host twinui.toml pins (`[[http.pins]]`) is reached only through its pins. Anything but `https:` (an `http:` address, a redirect to one) is a failure. |
| `placeholder` | "file.png" in assets/, or an Icon's symbol name | With `url:`: shown while it loads and while the String is empty; an icon at half the size, centered, in an Icon's color. A color is `background:`. Without it, nothing but the background. |
| `failure` | "file.png" in assets/, or an Icon's symbol name | With `url:`: shown when it doesn't load (no connection, an HTTP error, not a picture, not `https:`). Default the placeholder. |
| `decorative` | true or false | Hidden from screen readers (instead of a `label:`). |
| `label` | words: "…" or t("ns:key", name: value…) | What screen readers read. |
| `size` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The picture's width and height, whatever its box: centered in a `frame:`, at the start of a `width:` or of what it fills. Default 48. |
| `shape` | square \| rounded \| circle | Its clip. Default square. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `frame` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed square, its content centered (a circle with a radius of half the side or more). |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12. |
| `background` | a color role, or `if … { a } else { b }` | A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`. |
| `border` | a color role, or `if … { a } else { b }` | Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |
| `action` | an action | Tapping calls it; it's read as one element, as a button. |
| `dimmed` | a bool field or method | Dimmed to half while true, but still tappable. |
| `enabled` | a bool field or method | Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not). |
| `padding` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside, all round. Default 0; the `card` look's is 16. |
| `padding_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside at the sides, where it differs from `padding`. |
| `padding_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above and below, where it differs from `padding`. |
| `padding_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above. |
| `padding_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside below. |
| `padding_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside before the content. |
| `padding_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside after the content. |

## Photo

A picture from a file named by a String (a photo the user took).

First, unnamed: the String holding the path or file:// URI.

| attribute | takes | |
|---|---|---|
| `decorative` | true or false | Hidden from screen readers (instead of a `label:`). |
| `label` | words: "…" or t("ns:key", name: value…) | What screen readers read. |
| `size` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The picture's width and height, whatever its box: centered in a `frame:`, at the start of a `width:` or of what it fills. Default 48. |
| `shape` | square \| rounded \| circle | Its clip. Default square. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `frame` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed square, its content centered (a circle with a radius of half the side or more). |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12. |
| `background` | a color role, or `if … { a } else { b }` | A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`. |
| `border` | a color role, or `if … { a } else { b }` | Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |
| `action` | an action | Tapping calls it; it's read as one element, as a button. |
| `dimmed` | a bool field or method | Dimmed to half while true, but still tappable. |
| `enabled` | a bool field or method | Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not). |
| `padding` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside, all round. Default 0; the `card` look's is 16. |
| `padding_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside at the sides, where it differs from `padding`. |
| `padding_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above and below, where it differs from `padding`. |
| `padding_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above. |
| `padding_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside below. |
| `padding_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside before the content. |
| `padding_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside after the content. |

## Icon

An SF Symbols name (Android shows the mapped Material icon), names chosen by the state (`if open { "chevron.up" } else { "chevron.down" }`), or a String binding.

First, unnamed: the symbol's name.

| attribute | takes | |
|---|---|---|
| `decorative` | true or false | Hidden from screen readers (instead of a `label:`). |
| `label` | words: "…" or t("ns:key", name: value…) | What screen readers read. |
| `size` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The symbol's size in points, whatever its box: centered in a `frame:`, at the start of a `width:` or of what it fills. Default 20. |
| `color` | a color role, or `if … { a } else { b }` | Its color. Without it, as a Text's: the fill's `on`, the theme's `text`, or the platform's. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `frame` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed square, its content centered (a circle with a radius of half the side or more). |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead. |
| `shadow` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Elevation in points. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12. |
| `background` | a color role, or `if … { a } else { b }` | A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`. |
| `border` | a color role, or `if … { a } else { b }` | Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does. |
| `border_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Edge width in points. Default 1 where there's an edge; giving it gives one. |
| `border_style` | solid \| dashed | `dashed`: 6-point dashes, 6 apart. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |
| `action` | an action | Tapping calls it; it's read as one element, as a button. |
| `dimmed` | a bool field or method | Dimmed to half while true, but still tappable. |
| `enabled` | a bool field or method | Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not). |
| `padding` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside, all round. Default 0; the `card` look's is 16. |
| `padding_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside at the sides, where it differs from `padding`. |
| `padding_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above and below, where it differs from `padding`. |
| `padding_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside above. |
| `padding_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside below. |
| `padding_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside before the content. |
| `padding_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space inside after the content. |

## Progress

A bar filled to an f64 (0 to 1).

First, unnamed: an f64 field or method, or an expression.

| attribute | takes | |
|---|---|---|
| `color` | a color role, or `if … { a } else { b }` | The filled part. Default the theme's `primary`. |
| `track` | a color role, or `if … { a } else { b }` | The unfilled part. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | The bar's height. Default 6. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `fill` | true or false | `false`: its natural size. It has none to speak of, so by default it takes the space it's given. |
| `radius` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Corner radius. Default half the height. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |

## Spacer

With `size:`, a fixed gap (height in a column, width in a row); without, the free space.

| attribute | takes | |
|---|---|---|
| `size` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed gap; without it, the free space. |

## Divider

A hairline rule across a column (down a row).

| attribute | takes | |
|---|---|---|
| `color` | a color role, or `if … { a } else { b }` | The rule's color. The platform's without it. |
| `thickness` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | In points. Default 1. |
| `margin` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides). |
| `margin_x` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside at the sides, where it differs from `margin`. |
| `margin_y` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above and below, where it differs from `margin`. |
| `margin_top` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside above. |
| `margin_bottom` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside below. |
| `margin_start` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside before it (the left, in left-to-right text). |
| `margin_end` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Space outside after it. |
| `width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed width. |
| `height` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | A fixed height. |
| `min_width` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | At least this wide. |
| `opacity` | a number, a spacing/radius token, `if … { a } else { b }`, or an expression | Drawn at this opacity (0 to 1). |

## Native

The app's own @Composable and SwiftUI View (in its crate's android/kotlin/ and ios/), for what no element does. Each named argument is passed by name: a field, `&self` method, row item or `item.field` as its value; `bind(field)` as a value and its setter (Compose `name` + `onNameChange`, SwiftUI `@Binding`); an action as a callback; a string or a number. `twinui generate` prints the signature it calls when the app hasn't written it.

First, unnamed: the view's name, a string.

| attribute | takes | |
|---|---|---|

## Tabs

A tab bar: a screen's whole view, `view { Tabs { Tab(…) … } }`. Each Tab is the root of a stack of its own (Material's NavigationBar, SwiftUI's TabView). Pushing goes onto the chosen tab's stack; a tap on the chosen tab pops it to its root; on Android back leaves a tab's stack, then goes to the first tab. A tab switched away from is covered: its top screen exits, and enters again when it's chosen. The screen's `ROUTE` names each tab's screen: push or reset it to show the tabs.

| attribute | takes | |
|---|---|---|

## Tab

One tab of `Tabs`: the screen at the root of its stack (a screen of the crate without route parameters), and its item in the tab bar. UI tests find the item by its title: iOS's tab bar has no IDs for its items.

First, unnamed: the screen, by its name.

| attribute | takes | |
|---|---|---|
| `title` | words or a String binding | What the tab bar says for the tab, under its icon. Required. |
| `icon` | an Icon's symbol name, or `if … { "a" } else { "b" }` | The tab's icon: an SF Symbol name, Android's mapped Material icon. Required. |
| `badge` | words, or what a Text shows | Words on the tab's icon (a count): none while they're empty or "0". |

