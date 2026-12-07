//! The `view { … }` language's elements and attributes, for the editor: `screen!` refers to
//! these where each is written, so hovering `Card` or `radius:` shows its docs and go to
//! definition lands here. Generated from the checker (twinui-dsl's reference.rs); not code to
//! call. TWINUI_BLESS=1 cargo test -p twinui-dsl --test reference rewrites it.

#![allow(non_upper_case_globals, non_camel_case_types)]

/// An attribute of an element (only its docs matter).
pub struct Attribute;

/// Children top to bottom (SwiftUI `VStack`, Compose `Column`).
///
/// Attributes: `id`, `gap`, `align`, `progress`, `progress_color`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `frame`, `height`, `min_width`, `fill`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`, `action`, `label`, `value`, `actions`, `heading`, `checked`, `dimmed`, `enabled`, `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom`, `padding_start`, `padding_end`.
pub struct Column;

impl Column {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The gap between children. Default 8; the `card` look's is 0.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const gap: Attribute = Attribute;
    /// `center`: children centered across (horizontally). Default start.
    ///
    /// Takes start | center.
    pub const align: Attribute = Attribute;
    /// That much of the width (0 to 1), from the leading edge, filled with `progress_color` behind the content.
    ///
    /// Takes an f64 field or method, or an expression.
    pub const progress: Attribute = Attribute;
    /// The `progress:` fill. Default the theme's `primary`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const progress_color: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed square, its content centered (a circle with a radius of half the side or more).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const frame: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// Tapping calls it; it's read as one element, as a button.
    ///
    /// Takes an action.
    pub const action: Attribute = Attribute;
    /// What screen readers and UI tests read for the whole of it, instead of its children's words.
    ///
    /// Takes words or a String binding.
    pub const label: Attribute = Attribute;
    /// What it's at, read after its words: a checked row's "Done", a tally's "3 of 5".
    ///
    /// Takes words or a String binding.
    pub const value: Attribute = Attribute;
    /// Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [("Move up", up(index)), ("Move down", down(index))]` on a row only dragged otherwise.
    ///
    /// Takes `[(words, action), …]`.
    pub const actions: Attribute = Attribute;
    /// Read as a heading: TalkBack and VoiceOver can jump from heading to heading.
    ///
    /// Takes true or false.
    pub const heading: Attribute = Attribute;
    /// A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state ("Done", "Not done") instead of the platform's.
    ///
    /// Takes a bool field or method, or the row item's (`item.done`).
    pub const checked: Attribute = Attribute;
    /// Dimmed to half while true, but still tappable.
    ///
    /// Takes a bool field or method.
    pub const dimmed: Attribute = Attribute;
    /// Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not).
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space inside, all round. Default 0; the `card` look's is 16.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Space inside at the sides, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Space inside above and below, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// Space inside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_top: Attribute = Attribute;
    /// Space inside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_bottom: Attribute = Attribute;
    /// Space inside before the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_start: Attribute = Attribute;
    /// Space inside after the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_end: Attribute = Attribute;
}

/// Children side by side, centered vertically (SwiftUI `HStack`, Compose `Row`).
///
/// Attributes: `id`, `gap`, `align`, `stacks`, `justify`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `frame`, `height`, `min_width`, `fill`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`, `action`, `label`, `value`, `actions`, `heading`, `checked`, `dimmed`, `enabled`, `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom`, `padding_start`, `padding_end`.
pub struct Row;

impl Row {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The gap between children. Default 8; the `card` look's is 0.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const gap: Attribute = Attribute;
    /// Across the row: `top`; the middle without it. (`align: center` is an error: to center along the row, `justify: center`.)
    ///
    /// Takes top.
    pub const align: Attribute = Attribute;
    /// When its children don't fit side by side at their natural widths (large text, a narrow phone), they stack: a column, with the same gap, at the leading edge (centered with `justify: center`). Compose measures the row's natural width; SwiftUI's ViewThatFits.
    ///
    /// Takes true or false.
    pub const stacks: Attribute = Attribute;
    /// Along the row: `center`: the children centered in its width. Default start.
    ///
    /// Takes start | center.
    pub const justify: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed square, its content centered (a circle with a radius of half the side or more).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const frame: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. With `justify: center` it does unless it says `fill: false`.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// Tapping calls it; it's read as one element, as a button.
    ///
    /// Takes an action.
    pub const action: Attribute = Attribute;
    /// What screen readers and UI tests read for the whole of it, instead of its children's words.
    ///
    /// Takes words or a String binding.
    pub const label: Attribute = Attribute;
    /// What it's at, read after its words: a checked row's "Done", a tally's "3 of 5".
    ///
    /// Takes words or a String binding.
    pub const value: Attribute = Attribute;
    /// Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [("Move up", up(index)), ("Move down", down(index))]` on a row only dragged otherwise.
    ///
    /// Takes `[(words, action), …]`.
    pub const actions: Attribute = Attribute;
    /// Read as a heading: TalkBack and VoiceOver can jump from heading to heading.
    ///
    /// Takes true or false.
    pub const heading: Attribute = Attribute;
    /// A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state ("Done", "Not done") instead of the platform's.
    ///
    /// Takes a bool field or method, or the row item's (`item.done`).
    pub const checked: Attribute = Attribute;
    /// Dimmed to half while true, but still tappable.
    ///
    /// Takes a bool field or method.
    pub const dimmed: Attribute = Attribute;
    /// Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not).
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space inside, all round. Default 0; the `card` look's is 16.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Space inside at the sides, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Space inside above and below, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// Space inside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_top: Attribute = Attribute;
    /// Space inside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_bottom: Attribute = Attribute;
    /// Space inside before the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_start: Attribute = Attribute;
    /// Space inside after the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_end: Attribute = Attribute;
}

/// Children layered on each other, each at its natural size (SwiftUI `ZStack`, Compose `Box`). Without children, a shape: a dot, a knob.
///
/// Attributes: `id`, `align`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `frame`, `height`, `min_width`, `fill`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`, `action`, `label`, `value`, `actions`, `heading`, `checked`, `dimmed`, `enabled`, `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom`, `padding_start`, `padding_end`.
pub struct Box;

impl Box {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// Where the children sit. Default center.
    ///
    /// Takes center | top_start | top_end | bottom_start | bottom_end.
    pub const align: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed square, its content centered (a circle with a radius of half the side or more).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const frame: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// Tapping calls it; it's read as one element, as a button.
    ///
    /// Takes an action.
    pub const action: Attribute = Attribute;
    /// What screen readers and UI tests read for the whole of it, instead of its children's words.
    ///
    /// Takes words or a String binding.
    pub const label: Attribute = Attribute;
    /// What it's at, read after its words: a checked row's "Done", a tally's "3 of 5".
    ///
    /// Takes words or a String binding.
    pub const value: Attribute = Attribute;
    /// Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [("Move up", up(index)), ("Move down", down(index))]` on a row only dragged otherwise.
    ///
    /// Takes `[(words, action), …]`.
    pub const actions: Attribute = Attribute;
    /// Read as a heading: TalkBack and VoiceOver can jump from heading to heading.
    ///
    /// Takes true or false.
    pub const heading: Attribute = Attribute;
    /// A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state ("Done", "Not done") instead of the platform's.
    ///
    /// Takes a bool field or method, or the row item's (`item.done`).
    pub const checked: Attribute = Attribute;
    /// Dimmed to half while true, but still tappable.
    ///
    /// Takes a bool field or method.
    pub const dimmed: Attribute = Attribute;
    /// Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not).
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space inside, all round. Default 0; the `card` look's is 16.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Space inside at the sides, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Space inside above and below, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// Space inside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_top: Attribute = Attribute;
    /// Space inside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_bottom: Attribute = Attribute;
    /// Space inside before the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_start: Attribute = Attribute;
    /// Space inside after the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_end: Attribute = Attribute;
}

/// Children in rows that wrap (chips), each at its natural size.
///
/// Attributes: `id`, `gap`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`, `action`, `label`, `value`, `actions`, `heading`, `checked`, `dimmed`, `enabled`, `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom`, `padding_start`, `padding_end`.
pub struct Flow;

impl Flow {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The gap between chips, both ways. Default 8.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const gap: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// Tapping calls it; it's read as one element, as a button.
    ///
    /// Takes an action.
    pub const action: Attribute = Attribute;
    /// What screen readers and UI tests read for the whole of it, instead of its children's words.
    ///
    /// Takes words or a String binding.
    pub const label: Attribute = Attribute;
    /// What it's at, read after its words: a checked row's "Done", a tally's "3 of 5".
    ///
    /// Takes words or a String binding.
    pub const value: Attribute = Attribute;
    /// Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [("Move up", up(index)), ("Move down", down(index))]` on a row only dragged otherwise.
    ///
    /// Takes `[(words, action), …]`.
    pub const actions: Attribute = Attribute;
    /// Read as a heading: TalkBack and VoiceOver can jump from heading to heading.
    ///
    /// Takes true or false.
    pub const heading: Attribute = Attribute;
    /// A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state ("Done", "Not done") instead of the platform's.
    ///
    /// Takes a bool field or method, or the row item's (`item.done`).
    pub const checked: Attribute = Attribute;
    /// Dimmed to half while true, but still tappable.
    ///
    /// Takes a bool field or method.
    pub const dimmed: Attribute = Attribute;
    /// Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not).
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space inside, all round. Default 0; the `card` look's is 16.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Space inside at the sides, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Space inside above and below, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// Space inside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_top: Attribute = Attribute;
    /// Space inside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_bottom: Attribute = Attribute;
    /// Space inside before the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_start: Attribute = Attribute;
    /// Space inside after the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_end: Attribute = Attribute;
}

/// A vertically scrolling column.
///
/// Attributes: `id`, `gap`, `align`, `scrolled`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`, `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom`, `padding_start`, `padding_end`.
pub struct Scroll;

impl Scroll {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The gap between children. Default 8; the `card` look's is 0.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const gap: Attribute = Attribute;
    /// `center`: children centered across (horizontally). Default start.
    ///
    /// Takes start | center.
    pub const align: Attribute = Attribute;
    /// Set true while the content is scrolled past its top (by more than 10 points).
    ///
    /// Takes a bool field.
    pub const scrolled: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// Space inside the scrolled content, all round. Default 0.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Space inside at the sides, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Space inside above and below, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// Space inside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_top: Attribute = Attribute;
    /// Space inside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_bottom: Attribute = Attribute;
    /// Space inside before the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_start: Attribute = Attribute;
    /// Space inside after the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_end: Attribute = Attribute;
}

/// `Column(look: card, …)`: a rounded column on the theme's surface, edged unless it names its own fill, filling across, flush, 16 inside. The `card` look goes on anything: `Row(look: card)`, `Text(look: card)`. `[look.card]` in theme.toml adds to it.
///
/// Attributes: `id`, `gap`, `align`, `progress`, `progress_color`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `frame`, `height`, `min_width`, `fill`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`, `action`, `label`, `value`, `actions`, `heading`, `checked`, `dimmed`, `enabled`, `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom`, `padding_start`, `padding_end`.
pub struct Card;

impl Card {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The gap between children. Default 8; the `card` look's is 0.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const gap: Attribute = Attribute;
    /// `center`: children centered across (horizontally). Default start.
    ///
    /// Takes start | center.
    pub const align: Attribute = Attribute;
    /// That much of the width (0 to 1), from the leading edge, filled with `progress_color` behind the content.
    ///
    /// Takes an f64 field or method, or an expression.
    pub const progress: Attribute = Attribute;
    /// The `progress:` fill. Default the theme's `primary`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const progress_color: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed square, its content centered (a circle with a radius of half the side or more).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const frame: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// Tapping calls it; it's read as one element, as a button.
    ///
    /// Takes an action.
    pub const action: Attribute = Attribute;
    /// What screen readers and UI tests read for the whole of it, instead of its children's words.
    ///
    /// Takes words or a String binding.
    pub const label: Attribute = Attribute;
    /// What it's at, read after its words: a checked row's "Done", a tally's "3 of 5".
    ///
    /// Takes words or a String binding.
    pub const value: Attribute = Attribute;
    /// Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [("Move up", up(index)), ("Move down", down(index))]` on a row only dragged otherwise.
    ///
    /// Takes `[(words, action), …]`.
    pub const actions: Attribute = Attribute;
    /// Read as a heading: TalkBack and VoiceOver can jump from heading to heading.
    ///
    /// Takes true or false.
    pub const heading: Attribute = Attribute;
    /// A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state ("Done", "Not done") instead of the platform's.
    ///
    /// Takes a bool field or method, or the row item's (`item.done`).
    pub const checked: Attribute = Attribute;
    /// Dimmed to half while true, but still tappable.
    ///
    /// Takes a bool field or method.
    pub const dimmed: Attribute = Attribute;
    /// Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not).
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space inside, all round. Default 0; the `card` look's is 16.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Space inside at the sides, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Space inside above and below, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// Space inside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_top: Attribute = Attribute;
    /// Space inside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_bottom: Attribute = Attribute;
    /// Space inside before the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_start: Attribute = Attribute;
    /// Space inside after the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_end: Attribute = Attribute;
}

/// The app's own dialog: its children over a dimmed screen while `shown:` is true.
///
/// Attributes: `id`, `shown`, `on_dismiss`, `scrim`, `max_width`, `sheet`, `dismiss_outside`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`.
pub struct Modal;

impl Modal {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// Shown while true. Required.
    ///
    /// Takes a bool field or method, or `field == "value"`.
    pub const shown: Attribute = Attribute;
    /// Back, or a tap outside, calls it.
    ///
    /// Takes an action.
    pub const on_dismiss: Attribute = Attribute;
    /// A color dimming the screen (the platform's dimming without it).
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const scrim: Attribute = Attribute;
    /// The most the content takes.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const max_width: Attribute = Attribute;
    /// A bottom sheet: anchored to the bottom edge at its content's height, dragged down to dismiss (Material's ModalBottomSheet, a SwiftUI sheet). It needs `on_dismiss:` (or `dismiss_outside: false`), and takes no `scrim:` (the platform dims). Its `margin:` is the space inside it, none by default.
    ///
    /// Takes true or false.
    pub const sheet: Attribute = Attribute;
    /// `false`: a tap outside does nothing. Default true.
    ///
    /// Takes true or false.
    pub const dismiss_outside: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
}

/// Words: a literal, `t("ns:key", name: value…)`, a binding (String, Option<String>, i32, f64), or a Rust expression (`format!(…)`, `name.len()`). Or, with a block instead, its words in runs: `Text(style: body) { Span("Call ") Span(name, weight: bold, color: accent) }`, with `for` and `if` around Spans, one paragraph that wraps and is read as one.
///
/// First, unnamed: the text.
///
/// Attributes: `id`, `align`, `style`, `color`, `weight`, `upper`, `lines`, `tracking`, `italic`, `strike`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `frame`, `height`, `min_width`, `fill`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`, `action`, `label`, `value`, `actions`, `heading`, `checked`, `dimmed`, `enabled`, `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom`, `padding_start`, `padding_end`.
pub struct Text;

impl Text {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// `center`: centered across the available width (the text's own alignment).
    ///
    /// Takes start | center.
    pub const align: Attribute = Attribute;
    /// The type style: the app's own of that name first. Default body (the theme's `body` when it has one).
    ///
    /// Takes title | headline | body | caption, or a theme.toml [text] style.
    pub const style: Attribute = Attribute;
    /// Its color. Without it, the `on` role of the fill it sits on, else the theme's `text` (a `caption` on no fill: `text_secondary`), else the platform's.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// Overrides the style's weight.
    ///
    /// Takes regular | medium | semibold | bold, or `if … { a } else { b }`.
    pub const weight: Attribute = Attribute;
    /// Upper-cased.
    ///
    /// Takes true or false.
    pub const upper: Attribute = Attribute;
    /// At most this many lines, ending in an ellipsis; at least 1.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const lines: Attribute = Attribute;
    /// Extra space between letters, in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const tracking: Attribute = Attribute;
    /// Italic.
    ///
    /// Takes true or false.
    pub const italic: Attribute = Attribute;
    /// Struck through.
    ///
    /// Takes true or false.
    pub const strike: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed square, its content centered (a circle with a radius of half the side or more).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const frame: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. With `align: center` it does unless it says `fill: false`.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// Tapping calls it; it's read as one element, as a button.
    ///
    /// Takes an action.
    pub const action: Attribute = Attribute;
    /// What screen readers and UI tests read for the whole of it, instead of its children's words.
    ///
    /// Takes words or a String binding.
    pub const label: Attribute = Attribute;
    /// What it's at, read after its words: a checked row's "Done", a tally's "3 of 5".
    ///
    /// Takes words or a String binding.
    pub const value: Attribute = Attribute;
    /// Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [("Move up", up(index)), ("Move down", down(index))]` on a row only dragged otherwise.
    ///
    /// Takes `[(words, action), …]`.
    pub const actions: Attribute = Attribute;
    /// Read as a heading: TalkBack and VoiceOver can jump from heading to heading.
    ///
    /// Takes true or false.
    pub const heading: Attribute = Attribute;
    /// A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state ("Done", "Not done") instead of the platform's.
    ///
    /// Takes a bool field or method, or the row item's (`item.done`).
    pub const checked: Attribute = Attribute;
    /// Dimmed to half while true, but still tappable.
    ///
    /// Takes a bool field or method.
    pub const dimmed: Attribute = Attribute;
    /// Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not).
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space inside, all round. Default 0; the `card` look's is 16.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Space inside at the sides, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Space inside above and below, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// Space inside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_top: Attribute = Attribute;
    /// Space inside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_bottom: Attribute = Attribute;
    /// Space inside before the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_start: Attribute = Attribute;
    /// Space inside after the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_end: Attribute = Attribute;
}

/// A run of a Text's words with a look of its own (color, highlight, weight, italic, struck through), only in a Text's block: `Text { for part in parts { if part.blank { Span(part.text, background: highlight, weight: bold) } else { Span(part.text) } } }`. Compose's AnnotatedString span, SwiftUI's Texts joined.
///
/// First, unnamed: the words.
///
/// Attributes: `color`, `background`, `weight`, `italic`, `strike`.
pub struct Span;

impl Span {
    /// Its words' color. Without it, the Text's.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// A color behind its words only, as a highlighter's (a fill in the words, not a box).
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Its words' weight. Without it, the Text's.
    ///
    /// Takes regular | medium | semibold | bold, or `if … { a } else { b }`.
    pub const weight: Attribute = Attribute;
    /// Italic.
    ///
    /// Takes true or false.
    pub const italic: Attribute = Attribute;
    /// Struck through.
    ///
    /// Takes true or false.
    pub const strike: Attribute = Attribute;
}

/// An input editing a String field (the platform's outlined field, or the app's look with `style:`/`background:` or theme.toml's [defaults.TextField]).
///
/// First, unnamed: the String field it edits.
///
/// Attributes: `id`, `placeholder`, `on_submit`, `style`, `color`, `placeholder_color`, `capitalize`, `keyboard`, `on_change`, `lines`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `fill`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`, `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom`, `padding_start`, `padding_end`.
pub struct TextField;

impl TextField {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// Shown while empty.
    ///
    /// Takes words: "…" or t("ns:key", name: value…).
    pub const placeholder: Attribute = Attribute;
    /// The keyboard's return calls it.
    ///
    /// Takes an action.
    pub const on_submit: Attribute = Attribute;
    /// The text's style; makes it a styled field (the app's look, not the platform's).
    ///
    /// Takes a theme.toml [text] style.
    pub const style: Attribute = Attribute;
    /// The text's color (styled fields; an error on the platform's own). Default as a Text's.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// The placeholder's color (styled fields; an error on the platform's own).
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const placeholder_color: Attribute = Attribute;
    /// The keyboard's capitalization (styled fields).
    ///
    /// Takes words | sentences.
    pub const capitalize: Attribute = Attribute;
    /// Which keyboard (styled fields).
    ///
    /// Takes number | phone | email.
    pub const keyboard: Attribute = Attribute;
    /// Called after every change, to reformat what was typed (styled fields).
    ///
    /// Takes an action.
    pub const on_change: Attribute = Attribute;
    /// More than one: a text area that grows (styled fields).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const lines: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// Its height; makes it a styled field. Default 48 (80 for a text area, which grows from it).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// `false`: its natural size. It has none to speak of, so by default it takes the space it's given.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius (styled fields). Default 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// Fill color; makes it a styled field.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Border color; makes it a styled field.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// Space inside the field, around the text (styled fields; an error on the platform's own). Default 16 at the sides, 8 above and below a text area.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Space inside at the sides, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Space inside above and below, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// Space inside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_top: Attribute = Attribute;
    /// Space inside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_bottom: Attribute = Attribute;
    /// Space inside before the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_start: Attribute = Attribute;
    /// Space inside after the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_end: Attribute = Attribute;
}

/// The platform's button.
///
/// First, unnamed: the title.
///
/// Attributes: `id`, `action`, `style`, `label`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `fill`, `opacity`.
pub struct Button;

impl Button {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// Tapping calls it. Required.
    ///
    /// Takes an action.
    pub const action: Attribute = Attribute;
    /// The platform's button style. Default prominent.
    ///
    /// Takes prominent | plain | destructive.
    pub const style: Attribute = Attribute;
    /// What screen readers read, instead of the title.
    ///
    /// Takes words: "…" or t("ns:key", name: value…).
    pub const label: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
}

/// A switch bound to a bool field.
///
/// First, unnamed: the title.
///
/// Attributes: `id`, `bind`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `fill`, `opacity`.
pub struct Toggle;

impl Toggle {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The bool it shows and sets. Required.
    ///
    /// Takes a bool field.
    pub const bind: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// `false`: its natural size. It has none to speak of, so by default it takes the space it's given.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
}

/// One of several options, from a menu (Material's exposed dropdown, SwiftUI's `.menu` Picker), bound to the index of the one chosen: `Picker("Size", bind: size, options: ["Small", "Medium", "Large"])`.
///
/// First, unnamed: the title.
///
/// Attributes: `id`, `bind`, `options`, `color`, `enabled`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `fill`, `opacity`.
pub struct Picker;

impl Picker {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The index of the option chosen, which it shows and sets. Required.
    ///
    /// Takes a u32 field, or a held record's.
    pub const bind: Attribute = Attribute;
    /// What it chooses between, in order. Required.
    ///
    /// Takes ["…", t("ns:key"), …], or a Vec<String> field or method.
    pub const options: Attribute = Attribute;
    /// Its accent (Material's `primary`, iOS's tint): the chosen segment, the slider's track, the picker's value. Default the theme's `primary`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// It can be changed only while true; drawn the platform's disabled way otherwise.
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// `false`: its natural size. It has none to speak of, so by default it takes the space it's given.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
}

/// One of a few options, from a row of segments (Material's SegmentedButton, SwiftUI's `.segmented` Picker), bound to the index of the one chosen: `Segmented(bind: unit, options: ["°C", "°F"], label: "Units")`.
///
/// Attributes: `id`, `bind`, `options`, `label`, `color`, `enabled`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `fill`, `opacity`.
pub struct Segmented;

impl Segmented {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The index of the option chosen, which it shows and sets. Required.
    ///
    /// Takes a u32 field, or a held record's.
    pub const bind: Attribute = Attribute;
    /// What it chooses between, in order. Required.
    ///
    /// Takes ["…", t("ns:key"), …], or a Vec<String> field or method.
    pub const options: Attribute = Attribute;
    /// What screen readers read it as, before its value. Required: neither shows a title.
    ///
    /// Takes words: "…" or t("ns:key", name: value…).
    pub const label: Attribute = Attribute;
    /// Its accent (Material's `primary`, iOS's tint): the chosen segment, the slider's track, the picker's value. Default the theme's `primary`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// It can be changed only while true; drawn the platform's disabled way otherwise.
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// `false`: its natural size. It has none to speak of, so by default it takes the space it's given.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
}

/// A number dragged along a track (Material's and SwiftUI's Slider), any value between `min:` and `max:` or in `step:`s: `Slider(bind: volume, max: 10, step: 1, label: "Volume")`.
///
/// Attributes: `id`, `bind`, `min`, `max`, `step`, `value`, `label`, `color`, `enabled`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `fill`, `opacity`.
pub struct Slider;

impl Slider {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The number it shows and sets. Required.
    ///
    /// Takes an f64 field, or a held record's.
    pub const bind: Attribute = Attribute;
    /// The least it sets; may be negative. Default 0.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min: Attribute = Attribute;
    /// The most it sets. Default 1.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const max: Attribute = Attribute;
    /// It sets `min:` plus a whole number of these (Material draws a tick at each); without it, anything between.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const step: Attribute = Attribute;
    /// What screen readers read as its value. Default the number, as Rust writes it (`Text(field)` shows the same).
    ///
    /// Takes words or a String binding.
    pub const value: Attribute = Attribute;
    /// What screen readers read it as, before its value. Required: neither shows a title.
    ///
    /// Takes words: "…" or t("ns:key", name: value…).
    pub const label: Attribute = Attribute;
    /// Its accent (Material's `primary`, iOS's tint): the chosen segment, the slider's track, the picker's value. Default the theme's `primary`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// It can be changed only while true; drawn the platform's disabled way otherwise.
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// `false`: its natural size. It has none to speak of, so by default it takes the space it's given.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
}

/// A day, a time of day, or both, by the bound field's type (SwiftUI's compact DatePicker; on Android a field that opens Material's DatePicker and TimePicker dialogs): `DatePicker("Birthday", bind: birthday)`, `DatePicker("Remind me", bind: remind_at, zone: local)`. A `twinui::Date` and a `twinui::Time` are in no time zone; a moment, an `i64` of ms since the Unix epoch, is shown in `zone:`.
///
/// First, unnamed: the title.
///
/// Attributes: `id`, `bind`, `zone`, `color`, `enabled`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `fill`, `opacity`.
pub struct DatePicker;

impl DatePicker {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// What it shows and sets, which its type says: a day (`twinui::Date`), a time of day (`twinui::Time`), or both, as a moment (`i64`, ms since the Unix epoch, with `zone:`). Required.
    ///
    /// Takes a twinui::Date, twinui::Time or i64 field.
    pub const bind: Attribute = Attribute;
    /// The time zone a moment is shown and picked in: the phone's (`local`, as it changes) or UTC. Required for an i64, and an error for a Date or a Time, which are in none.
    ///
    /// Takes local | utc.
    pub const zone: Attribute = Attribute;
    /// Its accent (Material's `primary`, iOS's tint): the chosen segment, the slider's track, the picker's value. Default the theme's `primary`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// It can be changed only while true; drawn the platform's disabled way otherwise.
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// `false`: its natural size. It has none to speak of, so by default it takes the space it's given.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
}

/// A lazy list of rows over a Vec field; `|item, index|` names the row; an optional `header(spacing) { … }` scrolls with it.
///
/// First, unnamed: the Vec field.
///
/// Attributes: `id`, `on_select`, `key`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`, `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom`, `padding_start`, `padding_end`.
pub struct List;

impl List {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// Tapping a row calls it with the row's index.
    ///
    /// Takes an indexed action.
    pub const on_select: Attribute = Attribute;
    /// Each row's identity (Compose `key`, SwiftUI `ForEach(id:)`): rows keep their state and scroll position across inserts above them. Must be unique; opt-in.
    ///
    /// Takes a String or i32 field of the row's record.
    pub const key: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// Space around the rows. Default 0.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Space inside at the sides, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Space inside above and below, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// Space inside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_top: Attribute = Attribute;
    /// Space inside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_bottom: Attribute = Attribute;
    /// Space inside before the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_start: Attribute = Attribute;
    /// Space inside after the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_end: Attribute = Attribute;
}

/// A wgpu surface drawing a WGSL shader.
///
/// Attributes: `id`, `shader`, `uniforms`, `animate`, `label`, `value`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `fill`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`.
pub struct Canvas;

impl Canvas {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The fragment shader, validated at compile time. Required.
    ///
    /// Takes a path to a .wgsl file.
    pub const shader: Attribute = Attribute;
    /// Read every frame, passed as `twin.user`. Required.
    ///
    /// Takes `fn …(&self) -> [f32; 4]`.
    pub const uniforms: Attribute = Attribute;
    /// Draw every frame only while true; otherwise once per change.
    ///
    /// Takes a bool field or method.
    pub const animate: Attribute = Attribute;
    /// What screen readers read. Required.
    ///
    /// Takes a string literal.
    pub const label: Attribute = Attribute;
    /// What changes, read after the label.
    ///
    /// Takes a binding.
    pub const value: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// Its height. Default 200.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// `false`: its natural size. It has none to speak of, so by default it takes the space it's given.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius. Default 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
}

/// A picture from the crate's assets/ (`asset:`), or from the web (`url:`, with a `placeholder:` while it loads and a `failure:` if it doesn't).
///
/// Attributes: `id`, `asset`, `url`, `placeholder`, `failure`, `decorative`, `label`, `size`, `shape`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `frame`, `height`, `min_width`, `fill`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`, `action`, `dimmed`, `enabled`, `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom`, `padding_start`, `padding_end`.
pub struct Image;

impl Image {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The picture, from the crate. It or `url:` is required.
    ///
    /// Takes "file.png" in assets/.
    pub const asset: Attribute = Attribute;
    /// The picture, from the web: an `https:` address. Loaded at the size it's shown, kept in memory and on disk, and not loaded again as rows scroll; a row that leaves cancels its load. A host twinui.toml pins (`[[http.pins]]`) is reached only through its pins. Anything but `https:` (an `http:` address, a redirect to one) is a failure.
    ///
    /// Takes a String field, method or row's field.
    pub const url: Attribute = Attribute;
    /// With `url:`: shown while it loads and while the String is empty; an icon at half the size, centered, in an Icon's color. A color is `background:`. Without it, nothing but the background.
    ///
    /// Takes "file.png" in assets/, or an Icon's symbol name.
    pub const placeholder: Attribute = Attribute;
    /// With `url:`: shown when it doesn't load (no connection, an HTTP error, not a picture, not `https:`). Default the placeholder.
    ///
    /// Takes "file.png" in assets/, or an Icon's symbol name.
    pub const failure: Attribute = Attribute;
    /// Hidden from screen readers (instead of a `label:`).
    ///
    /// Takes true or false.
    pub const decorative: Attribute = Attribute;
    /// What screen readers read.
    ///
    /// Takes words: "…" or t("ns:key", name: value…).
    pub const label: Attribute = Attribute;
    /// The picture's width and height, whatever its box: centered in a `frame:`, at the start of a `width:` or of what it fills. Default 48.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const size: Attribute = Attribute;
    /// Its clip. Default square.
    ///
    /// Takes square | rounded | circle.
    pub const shape: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed square, its content centered (a circle with a radius of half the side or more).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const frame: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// Tapping calls it; it's read as one element, as a button.
    ///
    /// Takes an action.
    pub const action: Attribute = Attribute;
    /// Dimmed to half while true, but still tappable.
    ///
    /// Takes a bool field or method.
    pub const dimmed: Attribute = Attribute;
    /// Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not).
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space inside, all round. Default 0; the `card` look's is 16.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Space inside at the sides, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Space inside above and below, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// Space inside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_top: Attribute = Attribute;
    /// Space inside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_bottom: Attribute = Attribute;
    /// Space inside before the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_start: Attribute = Attribute;
    /// Space inside after the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_end: Attribute = Attribute;
}

/// A picture from a file named by a String (a photo the user took).
///
/// First, unnamed: the String holding the path or file:// URI.
///
/// Attributes: `id`, `decorative`, `label`, `size`, `shape`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `frame`, `height`, `min_width`, `fill`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`, `action`, `dimmed`, `enabled`, `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom`, `padding_start`, `padding_end`.
pub struct Photo;

impl Photo {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// Hidden from screen readers (instead of a `label:`).
    ///
    /// Takes true or false.
    pub const decorative: Attribute = Attribute;
    /// What screen readers read.
    ///
    /// Takes words: "…" or t("ns:key", name: value…).
    pub const label: Attribute = Attribute;
    /// The picture's width and height, whatever its box: centered in a `frame:`, at the start of a `width:` or of what it fills. Default 48.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const size: Attribute = Attribute;
    /// Its clip. Default square.
    ///
    /// Takes square | rounded | circle.
    pub const shape: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed square, its content centered (a circle with a radius of half the side or more).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const frame: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// Tapping calls it; it's read as one element, as a button.
    ///
    /// Takes an action.
    pub const action: Attribute = Attribute;
    /// Dimmed to half while true, but still tappable.
    ///
    /// Takes a bool field or method.
    pub const dimmed: Attribute = Attribute;
    /// Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not).
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space inside, all round. Default 0; the `card` look's is 16.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Space inside at the sides, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Space inside above and below, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// Space inside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_top: Attribute = Attribute;
    /// Space inside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_bottom: Attribute = Attribute;
    /// Space inside before the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_start: Attribute = Attribute;
    /// Space inside after the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_end: Attribute = Attribute;
}

/// An SF Symbols name (Android shows the mapped Material icon), names chosen by the state (`if open { "chevron.up" } else { "chevron.down" }`), or a String binding.
///
/// First, unnamed: the symbol's name.
///
/// Attributes: `id`, `decorative`, `label`, `size`, `color`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `frame`, `height`, `min_width`, `fill`, `shadow`, `radius`, `background`, `border`, `border_width`, `border_style`, `opacity`, `action`, `dimmed`, `enabled`, `padding`, `padding_x`, `padding_y`, `padding_top`, `padding_bottom`, `padding_start`, `padding_end`.
pub struct Icon;

impl Icon {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// Hidden from screen readers (instead of a `label:`).
    ///
    /// Takes true or false.
    pub const decorative: Attribute = Attribute;
    /// What screen readers read.
    ///
    /// Takes words: "…" or t("ns:key", name: value…).
    pub const label: Attribute = Attribute;
    /// The symbol's size in points, whatever its box: centered in a `frame:`, at the start of a `width:` or of what it fills. Default 20.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const size: Attribute = Attribute;
    /// Its color. Without it, as a Text's: the fill's `on`, the theme's `text`, or the platform's.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed square, its content centered (a circle with a radius of half the side or more).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const frame: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Edge width in points. Default 1 where there's an edge; giving it gives one.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const border_width: Attribute = Attribute;
    /// `dashed`: 6-point dashes, 6 apart.
    ///
    /// Takes solid | dashed.
    pub const border_style: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// Tapping calls it; it's read as one element, as a button.
    ///
    /// Takes an action.
    pub const action: Attribute = Attribute;
    /// Dimmed to half while true, but still tappable.
    ///
    /// Takes a bool field or method.
    pub const dimmed: Attribute = Attribute;
    /// Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not).
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
    /// Space inside, all round. Default 0; the `card` look's is 16.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Space inside at the sides, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Space inside above and below, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// Space inside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_top: Attribute = Attribute;
    /// Space inside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_bottom: Attribute = Attribute;
    /// Space inside before the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_start: Attribute = Attribute;
    /// Space inside after the content.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_end: Attribute = Attribute;
}

/// A bar filled to an f64 (0 to 1).
///
/// First, unnamed: an f64 field or method, or an expression.
///
/// Attributes: `id`, `color`, `track`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `fill`, `radius`, `opacity`.
pub struct Progress;

impl Progress {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The filled part. Default the theme's `primary`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// The unfilled part.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const track: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// The bar's height. Default 6.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// `false`: its natural size. It has none to speak of, so by default it takes the space it's given.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
    /// Corner radius. Default half the height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const radius: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
}

/// With `size:`, a fixed gap (height in a column, width in a row); without, the free space.
///
/// Attributes: `id`, `size`.
pub struct Spacer;

impl Spacer {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// A fixed gap; without it, the free space.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const size: Attribute = Attribute;
}

/// A hairline rule across a column (down a row).
///
/// Attributes: `id`, `color`, `thickness`, `margin`, `margin_x`, `margin_y`, `margin_top`, `margin_bottom`, `margin_start`, `margin_end`, `width`, `height`, `min_width`, `opacity`.
pub struct Divider;

impl Divider {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The rule's color. The platform's without it.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// In points. Default 1.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const thickness: Attribute = Attribute;
    /// Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin: Attribute = Attribute;
    /// Space outside at the sides, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_x: Attribute = Attribute;
    /// Space outside above and below, where it differs from `margin`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_y: Attribute = Attribute;
    /// Space outside above.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_top: Attribute = Attribute;
    /// Space outside below.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_bottom: Attribute = Attribute;
    /// Space outside before it (the left, in left-to-right text).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_start: Attribute = Attribute;
    /// Space outside after it.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const margin_end: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
}

/// The app's own @Composable and SwiftUI View (in its crate's android/kotlin/ and ios/), for what no element does. Each named argument is passed by name: a field, `&self` method, row item or `item.field` as its value; `bind(field)` as a value and its setter (Compose `name` + `onNameChange`, SwiftUI `@Binding`); an action as a callback; a string or a number. `twinui generate` prints the signature it calls when the app hasn't written it.
///
/// First, unnamed: the view's name, a string.
///
/// Attributes: `id`.
pub struct Native;

impl Native {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
}

/// A tab bar: a screen's whole view, `view { Tabs { Tab(…) … } }`. Each Tab is the root of a stack of its own (Material's NavigationBar, SwiftUI's TabView). Pushing goes onto the chosen tab's stack; a tap on the chosen tab pops it to its root; on Android back leaves a tab's stack, then goes to the first tab. A tab switched away from is covered: its top screen exits, and enters again when it's chosen. The screen's `ROUTE` names each tab's screen: push or reset it to show the tabs.
///
/// Attributes: .
pub struct Tabs;

impl Tabs {
}

/// One tab of `Tabs`: the screen at the root of its stack (a screen of the crate without route parameters), and its item in the tab bar. UI tests find the item by its title: iOS's tab bar has no IDs for its items.
///
/// First, unnamed: the screen, by its name.
///
/// Attributes: `title`, `icon`, `badge`.
pub struct Tab;

impl Tab {
    /// What the tab bar says for the tab, under its icon. Required.
    ///
    /// Takes words or a String binding.
    pub const title: Attribute = Attribute;
    /// The tab's icon: an SF Symbol name, Android's mapped Material icon. Required.
    ///
    /// Takes an Icon's symbol name, or `if … { "a" } else { "b" }`.
    pub const icon: Attribute = Attribute;
    /// Words on the tab's icon (a count): none while they're empty or "0".
    ///
    /// Takes words, or what a Text shows.
    pub const badge: Attribute = Attribute;
}

/// A List's header: `header(gap: …) { … }` before its row, scrolling with the rows, laid out as a column.
///
/// Attributes: `gap`.
pub struct header;

impl header {
    /// The gap between the header's children. Default 12.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const gap: Attribute = Attribute;
}
