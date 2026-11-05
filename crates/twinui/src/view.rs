//! The `view { … }` language's elements and attributes, for the editor: `screen!` refers to
//! these where each is written, so hovering `Card` or `radius:` shows its docs and go to
//! definition lands here. Generated from the checker (twinui-dsl's reference.rs); not code to
//! call. TWINUI_BLESS=1 cargo test -p twinui-dsl --test reference rewrites it.

#![allow(non_upper_case_globals, non_camel_case_types)]

/// An attribute of an element (only its docs matter).
pub struct Attribute;

/// Children top to bottom (SwiftUI `VStack`, Compose `Column`).
///
/// Attributes: `id`, `spacing`, `padding`, `align`, `background`.
pub struct Column;

impl Column {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The gap between children. Default 8.
    ///
    /// Takes a number or a spacing/radius token.
    pub const spacing: Attribute = Attribute;
    /// Space inside, all round. Default 0.
    ///
    /// Takes a number or a spacing/radius token.
    pub const padding: Attribute = Attribute;
    /// `center`: children centered across (horizontally). Default start.
    ///
    /// Takes start | center.
    pub const align: Attribute = Attribute;
    /// A color behind it and its padding; Text and Icons inside that name no color get its `on` role.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
}

/// Children side by side, centered vertically; the first Text or TextField fills the space (SwiftUI `HStack`, Compose `Row`).
///
/// Attributes: `id`, `spacing`, `align`, `justify`.
pub struct Row;

impl Row {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The gap between children. Default 8.
    ///
    /// Takes a number or a spacing/radius token.
    pub const spacing: Attribute = Attribute;
    /// Across the row: `top`; the middle without it. (`align: center` is an error: to center along the row, `justify: center`.)
    ///
    /// Takes top.
    pub const align: Attribute = Attribute;
    /// Along the row: `center`: children at their natural widths, centered. Default start (the first Text or TextField fills).
    ///
    /// Takes start | center.
    pub const justify: Attribute = Attribute;
}

/// Children layered on each other, each at its natural size (SwiftUI `ZStack`, Compose `Box`).
///
/// Attributes: `id`, `align`, `fill`.
pub struct Stack;

impl Stack {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// Where the children sit. Default center.
    ///
    /// Takes center | top_start | top_end | bottom_start | bottom_end.
    pub const align: Attribute = Attribute;
    /// As wide as its parent, and so are its children.
    ///
    /// Takes true or false.
    pub const fill: Attribute = Attribute;
}

/// Children in rows that wrap (chips), each at its natural size.
///
/// Attributes: `id`, `spacing`.
pub struct Flow;

impl Flow {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The gap between chips, both ways. Default 8.
    ///
    /// Takes a number or a spacing/radius token.
    pub const spacing: Attribute = Attribute;
}

/// A vertically scrolling column.
///
/// Attributes: `id`, `spacing`, `padding`, `padding_x`, `padding_y`, `align`, `background`, `scrolled`.
pub struct Scroll;

impl Scroll {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The gap between children. Default 8.
    ///
    /// Takes a number or a spacing/radius token.
    pub const spacing: Attribute = Attribute;
    /// Space inside the scrolled content, all round. Default 0.
    ///
    /// Takes a number or a spacing/radius token.
    pub const padding: Attribute = Attribute;
    /// Horizontal padding, where it differs from `padding`.
    ///
    /// Takes a number or a spacing/radius token.
    pub const padding_x: Attribute = Attribute;
    /// Vertical padding, where it differs from `padding`.
    ///
    /// Takes a number or a spacing/radius token.
    pub const padding_y: Attribute = Attribute;
    /// `center`: children centered across. Default start.
    ///
    /// Takes start | center.
    pub const align: Attribute = Attribute;
    /// A color behind it; Text and Icons inside that name no color get its `on` role.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Set true while the content is scrolled past its top (by more than 10 points).
    ///
    /// Takes a bool field.
    pub const scrolled: Attribute = Attribute;
}

/// A rounded column on the theme's surface, edged unless it names its own fill; with `action:`, tappable and read as one element.
///
/// Attributes: `id`, `spacing`, `padding`, `radius`, `action`, `background`, `border`, `border_width`, `border_style`, `progress`, `progress_color`, `shadow`, `rigid`, `align`, `padding_x`, `padding_y`, `size`, `width`, `min_width`, `height`, `opacity`, `label`, `dimmed`, `enabled`.
pub struct Card;

impl Card {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The gap between children. Default 0.
    ///
    /// Takes a number or a spacing/radius token.
    pub const spacing: Attribute = Attribute;
    /// Space inside, all round. Default 16.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding: Attribute = Attribute;
    /// Corner radius. Default 12; `round` (9999) for a circle or pill.
    ///
    /// Takes a number or a spacing/radius token.
    pub const radius: Attribute = Attribute;
    /// Tapping calls it; the card is read as one element.
    ///
    /// Takes an action.
    pub const action: Attribute = Attribute;
    /// Fill color: then no edge unless it names a `border` or `border_width`, and Text and Icons inside that name no color get the fill's `on` role. Without it, the theme's `surface` (the platform's surface without one), edged.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Edge color. Without it, the theme's `border` (the platform's outline) on a Card that names no fill, and no edge on one that does.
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
    /// That much of the width (0 to 1), from the leading edge, filled with `progress_color` behind the content.
    ///
    /// Takes an f64 field or method, or an expression.
    pub const progress: Attribute = Attribute;
    /// The `progress:` fill. Default the theme's `primary`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const progress_color: Attribute = Attribute;
    /// Elevation in points.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const shadow: Attribute = Attribute;
    /// Its natural size in a Row, instead of a share of the width.
    ///
    /// Takes true or false.
    pub const rigid: Attribute = Attribute;
    /// `center`: children centered across. Default start.
    ///
    /// Takes start | center.
    pub const align: Attribute = Attribute;
    /// Horizontal padding, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_x: Attribute = Attribute;
    /// Vertical padding, where it differs from `padding`.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const padding_y: Attribute = Attribute;
    /// A fixed square, its content centered (a circle with `radius: round`).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const size: Attribute = Attribute;
    /// A fixed width.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const width: Attribute = Attribute;
    /// At least this wide.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const min_width: Attribute = Attribute;
    /// A fixed height.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const height: Attribute = Attribute;
    /// Drawn at this opacity (0 to 1).
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const opacity: Attribute = Attribute;
    /// What screen readers and UI tests read for the whole card, instead of its children's words.
    ///
    /// Takes words or a String binding.
    pub const label: Attribute = Attribute;
    /// Dimmed to half while true, but still tappable.
    ///
    /// Takes a bool field or method.
    pub const dimmed: Attribute = Attribute;
    /// Tappable only while true; dimmed to half otherwise.
    ///
    /// Takes a bool field or method.
    pub const enabled: Attribute = Attribute;
}

/// The app's own dialog: its children over a dimmed screen while `shown:` is true.
///
/// Attributes: `id`, `shown`, `on_dismiss`, `scrim`, `max_width`, `padding`, `dismiss_outside`.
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
    /// Takes a number or a spacing/radius token.
    pub const max_width: Attribute = Attribute;
    /// At least this much space on each side. Default 20.
    ///
    /// Takes a number or a spacing/radius token.
    pub const padding: Attribute = Attribute;
    /// `false`: a tap outside does nothing. Default true.
    ///
    /// Takes true or false.
    pub const dismiss_outside: Attribute = Attribute;
}

/// Words: a literal, `t("ns:key", name: value…)`, a binding (String, Option<String>, i32, f64), or a Rust expression (`format!(…)`, `name.len()`).
///
/// First, unnamed: the text.
///
/// Attributes: `id`, `style`, `color`, `weight`, `upper`, `lines`, `tracking`, `align`, `italic`, `strike`.
pub struct Text;

impl Text {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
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
    /// At most this many lines, ending in an ellipsis.
    ///
    /// Takes a number or a spacing/radius token.
    pub const lines: Attribute = Attribute;
    /// Extra space between letters, in points.
    ///
    /// Takes a number or a spacing/radius token.
    pub const tracking: Attribute = Attribute;
    /// `center`: centered across the available width (the text's own alignment).
    ///
    /// Takes start | center.
    pub const align: Attribute = Attribute;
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
/// Attributes: `id`, `placeholder`, `on_submit`, `style`, `color`, `placeholder_color`, `background`, `border`, `radius`, `height`, `padding_x`, `capitalize`, `keyboard`, `on_change`, `lines`.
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
    /// The text's color (styled fields). Default as a Text's.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// The placeholder's color (styled fields).
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const placeholder_color: Attribute = Attribute;
    /// Fill color; makes it a styled field.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const background: Attribute = Attribute;
    /// Border color; makes it a styled field.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const border: Attribute = Attribute;
    /// Corner radius (styled fields). Default 12.
    ///
    /// Takes a number or a spacing/radius token.
    pub const radius: Attribute = Attribute;
    /// Its height; makes it a styled field. Default 48 (80 for a text area).
    ///
    /// Takes a number or a spacing/radius token.
    pub const height: Attribute = Attribute;
    /// Space before and after the text (styled fields). Default 16.
    ///
    /// Takes a number or a spacing/radius token.
    pub const padding_x: Attribute = Attribute;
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
    /// Takes a number or a spacing/radius token.
    pub const lines: Attribute = Attribute;
}

/// The platform's button.
///
/// First, unnamed: the title.
///
/// Attributes: `id`, `action`, `style`, `label`.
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
}

/// A switch bound to a bool field.
///
/// First, unnamed: the title.
///
/// Attributes: `id`, `bind`.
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
}

/// A lazy list of rows over a Vec field; `|item, index|` names the row; an optional `header(spacing) { … }` scrolls with it.
///
/// First, unnamed: the Vec field.
///
/// Attributes: `id`, `padding`, `on_select`, `key`.
pub struct List;

impl List {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// Space around the rows. Default 0.
    ///
    /// Takes a number or a spacing/radius token.
    pub const padding: Attribute = Attribute;
    /// Tapping a row calls it with the row's index.
    ///
    /// Takes an indexed action.
    pub const on_select: Attribute = Attribute;
    /// Each row's identity (Compose `key`, SwiftUI `ForEach(id:)`): rows keep their state and scroll position across inserts above them. Must be unique; opt-in.
    ///
    /// Takes a String or i32 field of the row's record.
    pub const key: Attribute = Attribute;
}

/// A wgpu surface drawing a WGSL shader.
///
/// Attributes: `id`, `shader`, `uniforms`, `animate`, `height`, `label`, `value`.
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
    /// Its height. Default 200.
    ///
    /// Takes a number or a spacing/radius token.
    pub const height: Attribute = Attribute;
    /// What screen readers read. Required.
    ///
    /// Takes a string literal.
    pub const label: Attribute = Attribute;
    /// What changes, read after the label.
    ///
    /// Takes a binding.
    pub const value: Attribute = Attribute;
}

/// A picture from the crate's assets/.
///
/// Attributes: `id`, `asset`, `decorative`, `label`, `size`, `shape`.
pub struct Image;

impl Image {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The picture. Required.
    ///
    /// Takes "file.png" in assets/.
    pub const asset: Attribute = Attribute;
    /// Hidden from screen readers (instead of a `label:`).
    ///
    /// Takes true or false.
    pub const decorative: Attribute = Attribute;
    /// What screen readers read.
    ///
    /// Takes words: "…" or t("ns:key", name: value…).
    pub const label: Attribute = Attribute;
    /// Width and height. Default 48.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const size: Attribute = Attribute;
    /// Its clip. Default square.
    ///
    /// Takes square | rounded | circle.
    pub const shape: Attribute = Attribute;
}

/// A picture from a file named by a String (a photo the user took).
///
/// First, unnamed: the String holding the path or file:// URI.
///
/// Attributes: `id`, `decorative`, `label`, `size`, `shape`.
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
    /// Width and height. Default 48.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const size: Attribute = Attribute;
    /// Its clip. Default square.
    ///
    /// Takes square | rounded | circle.
    pub const shape: Attribute = Attribute;
}

/// An SF Symbols name (Android shows the mapped Material icon), names chosen by the state (`if open { "chevron.up" } else { "chevron.down" }`), or a String binding.
///
/// First, unnamed: the symbol's name.
///
/// Attributes: `id`, `size`, `color`, `decorative`, `label`.
pub struct Icon;

impl Icon {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// Its size in points. Default 20.
    ///
    /// Takes a number, a spacing/radius token, `if … { a } else { b }`, or an expression.
    pub const size: Attribute = Attribute;
    /// Its color. Without it, as a Text's: the fill's `on`, the theme's `text`, or the platform's.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// Hidden from screen readers (instead of a `label:`).
    ///
    /// Takes true or false.
    pub const decorative: Attribute = Attribute;
    /// What screen readers read.
    ///
    /// Takes words: "…" or t("ns:key", name: value…).
    pub const label: Attribute = Attribute;
}

/// A bar filled to an f64 (0 to 1).
///
/// First, unnamed: an f64 field or method, or an expression.
///
/// Attributes: `id`, `height`, `radius`, `color`, `track`.
pub struct Progress;

impl Progress {
    /// A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier.
    ///
    /// Takes "literal", a String binding, or a Rust expression.
    pub const id: Attribute = Attribute;
    /// The bar's height. Default 6.
    ///
    /// Takes a number or a spacing/radius token.
    pub const height: Attribute = Attribute;
    /// Corner radius. Default half the height.
    ///
    /// Takes a number or a spacing/radius token.
    pub const radius: Attribute = Attribute;
    /// The filled part. Default the theme's `primary`.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const color: Attribute = Attribute;
    /// The unfilled part.
    ///
    /// Takes a color role, or `if … { a } else { b }`.
    pub const track: Attribute = Attribute;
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
/// Attributes: `id`, `color`, `thickness`.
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
    /// Takes a number or a spacing/radius token.
    pub const thickness: Attribute = Attribute;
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

/// A List's header: `header(spacing: …) { … }` before its row, scrolling with the rows, laid out as a column.
///
/// Attributes: `spacing`.
pub struct header;

impl header {
    /// The gap between the header's children. Default 12.
    ///
    /// Takes a number or a spacing/radius token.
    pub const spacing: Attribute = Attribute;
}
