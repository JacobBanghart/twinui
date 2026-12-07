//! Every attribute of the view language, declared once: its name, what it takes, the elements
//! that take it, and what it does. The checker reads an element's attributes from this table
//! ([`crate::check`]), and the reference, `twinui::view` (what the editor completes and hovers)
//! and tests/coverage.rs are made from it, so none of them can drift from the others.

/// What an attribute takes, and so how the checker reads it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Takes {
    /// A number or a spacing or radius token from theme.toml, one chosen by the state, or a Rust
    /// expression of a number.
    Number,
    /// A color role from theme.toml, or one chosen by the state.
    Color,
    /// One of these words.
    Keyword(&'static [&'static str]),
    /// One of these words, or one chosen by the state.
    ChosenKeyword(&'static [&'static str]),
    /// Words for people: a string literal or `t("ns:key")`.
    Words,
    /// A string literal.
    Str,
    /// `true` or `false`.
    Flag,
    /// An action.
    Action,
    /// A bool of the state.
    Condition,
    /// A bool of the state, or of the row (`item.done`).
    Test,
    /// An f64 of the state, 0 to 1.
    Fraction,
    /// Words, or a String of the state.
    Label,
    /// Something only its element knows how to read: what it takes, for the reference.
    Own(&'static str),
}

impl Takes {
    /// What it takes, for the reference and the editor.
    pub fn describe(self) -> String {
        const CHOSEN: &str = ", or `if … { a } else { b }`";
        match self {
            Takes::Number => "a number, a spacing/radius token, `if … { a } else { b }`, or an expression".into(),
            Takes::Color => format!("a color role{CHOSEN}"),
            Takes::Keyword(words) => words.join(" | "),
            Takes::ChosenKeyword(words) => format!("{}{CHOSEN}", words.join(" | ")),
            Takes::Words => "words: \"…\" or t(\"ns:key\", name: value…)".into(),
            Takes::Str => "a string literal".into(),
            Takes::Flag => "true or false".into(),
            Takes::Action => "an action".into(),
            Takes::Condition => "a bool field or method".into(),
            Takes::Test => "a bool field or method, or the row item's (`item.done`)".into(),
            Takes::Fraction => "an f64 field or method, or an expression".into(),
            Takes::Label => "words or a String binding".into(),
            Takes::Own(what) => what.into(),
        }
    }
}

/// One attribute, on the elements in `elements`. A name that means something else on another
/// element (`align`, `style`) has a row of its own there.
pub struct Attribute {
    pub name: &'static str,
    pub takes: Takes,
    pub elements: &'static [&'static str],
    pub doc: &'static str,
}

const fn attr(name: &'static str, takes: Takes, elements: &'static [&'static str], doc: &'static str) -> Attribute {
    Attribute { name, takes, elements, doc }
}

use Takes::*;

/// `elements` of the attributes every element takes.
pub const EVERY: &[&str] = &["*"];
/// Every element with a box of its own: the shared set's sizes and margins go on these.
const BOXED: &[&str] = &["Column", "Row", "Box", "Flow", "Scroll", "Card", "Text", "TextField", "Button", "Toggle", "List", "Canvas", "Image", "Photo", "Icon", "Progress", "Divider", "Picker", "Segmented", "Slider", "DatePicker"];
/// [`BOXED`] and a Modal (its content's distance from the screen's edges).
const MARGINED: &[&str] = &["Column", "Row", "Box", "Flow", "Scroll", "Card", "Text", "TextField", "Button", "Toggle", "List", "Canvas", "Image", "Photo", "Icon", "Progress", "Divider", "Modal", "Picker", "Segmented", "Slider", "DatePicker"];
/// What can be a fixed square.
const FRAMED: &[&str] = &["Column", "Card", "Row", "Box", "Text", "Image", "Photo", "Icon"];
/// What keeps its natural size unless it says `fill: true` (decision D9d).
const FILLED: &[&str] = &["Column", "Card", "Box", "Button", "Image", "Photo", "Icon"];
/// The platform's controls that edit a field, as a Toggle does.
const INPUTS: &[&str] = &["Picker", "Segmented", "Slider", "DatePicker"];
/// What draws its own box, so chrome goes on it (not the platform's Button, Toggle and inputs).
const DRAWN: &[&str] = &["Column", "Row", "Box", "Flow", "Scroll", "Card", "Text", "TextField", "List", "Canvas", "Image", "Photo", "Icon"];
/// What has an inside: padding (a Scroll's and a List's is around their content).
const PADDED: &[&str] = &["Column", "Row", "Box", "Flow", "Scroll", "Card", "Text", "TextField", "List", "Image", "Photo", "Icon"];
/// What can be tapped as a whole.
const TAPPABLE: &[&str] = &["Column", "Row", "Box", "Flow", "Card", "Text", "Icon", "Image", "Photo"];
/// What has no words of its own for a screen reader.
const LABELED: &[&str] = &["Column", "Row", "Box", "Flow", "Card", "Text"];

/// The shared attributes' names, reserved: a component's parameter can't have one, because a
/// use's `name:` applies to the component's root (decision D9c).
pub const SHARED: &[&str] = &[
    "id", "look", "margin", "margin_x", "margin_y", "margin_top", "margin_bottom", "margin_start", "margin_end", "frame", "width", "height", "min_width", "fill", "shadow", "radius", "background", "border",
    "border_width", "border_style", "opacity", "action", "label", "dimmed", "enabled", "padding", "padding_x", "padding_y", "padding_top", "padding_bottom", "padding_start", "padding_end", "gap", "align", "justify",
];

pub const ATTRIBUTES: &[Attribute] = &[
    attr("id", Own("\"literal\", a String binding, or a Rust expression"), EVERY, "A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier."),
    // The elements' own attributes that come first in their references.
    attr("gap", Number, &["Column", "Card", "Row", "Scroll"], "The gap between children. Default 8; the `card` look's is 0."),
    attr("gap", Number, &["Flow"], "The gap between chips, both ways. Default 8."),
    attr("align", Keyword(&["start", "center"]), &["Column", "Scroll", "Card"], "`center`: children centered across (horizontally). Default start."),
    attr("align", Keyword(&["top"]), &["Row"], "Across the row: `top`; the middle without it. (`align: center` is an error: to center along the row, `justify: center`.)"),
    attr("align", Keyword(&["center", "top_start", "top_end", "bottom_start", "bottom_end"]), &["Box"], "Where the children sit. Default center."),
    attr("align", Keyword(&["start", "center"]), &["Text"], "`center`: centered across the available width (the text's own alignment)."),
    attr("stacks", Flag, &["Row"], "When its children don't fit side by side at their natural widths (large text, a narrow phone), they stack: a column, with the same gap, at the leading edge (centered with `justify: center`). Compose measures the row's natural width; SwiftUI's ViewThatFits."),
    attr("justify", Keyword(&["start", "center"]), &["Row"], "Along the row: `center`: the children centered in its width. Default start."),
    attr("scrolled", Own("a bool field"), &["Scroll"], "Set true while the content is scrolled past its top (by more than 10 points)."),
    attr("progress", Fraction, &["Column", "Card"], "That much of the width (0 to 1), from the leading edge, filled with `progress_color` behind the content."),
    attr("progress_color", Color, &["Column", "Card"], "The `progress:` fill. Default the theme's `primary`."),
    attr("shown", Own("a bool field or method, or `field == \"value\"`"), &["Modal"], "Shown while true. Required."),
    attr("on_dismiss", Action, &["Modal"], "Back, or a tap outside, calls it."),
    attr("scrim", Color, &["Modal"], "A color dimming the screen (the platform's dimming without it)."),
    attr("max_width", Number, &["Modal"], "The most the content takes."),
    attr("sheet", Flag, &["Modal"], "A bottom sheet: anchored to the bottom edge at its content's height, dragged down to dismiss (Material's ModalBottomSheet, a SwiftUI sheet). It needs `on_dismiss:` (or `dismiss_outside: false`), and takes no `scrim:` (the platform dims). Its `margin:` is the space inside it, none by default."),
    attr("dismiss_outside", Flag, &["Modal"], "`false`: a tap outside does nothing. Default true."),
    attr("title", Label, &["Tab"], "What the tab bar says for the tab, under its icon. Required."),
    attr("icon", Own("an Icon's symbol name, or `if … { \"a\" } else { \"b\" }`"), &["Tab"], "The tab's icon: an SF Symbol name, Android's mapped Material icon. Required."),
    attr("badge", Own("words, or what a Text shows"), &["Tab"], "Words on the tab's icon (a count): none while they're empty or \"0\"."),
    attr("style", Own("title | headline | body | caption, or a theme.toml [text] style"), &["Text"], "The type style: the app's own of that name first. Default body (the theme's `body` when it has one)."),
    attr("color", Color, &["Text"], "Its color. Without it, the `on` role of the fill it sits on, else the theme's `text` (a `caption` on no fill: `text_secondary`), else the platform's."),
    attr("weight", ChosenKeyword(&["regular", "medium", "semibold", "bold"]), &["Text"], "Overrides the style's weight."),
    attr("upper", Flag, &["Text"], "Upper-cased."),
    attr("lines", Number, &["Text"], "At most this many lines, ending in an ellipsis; at least 1."),
    attr("tracking", Number, &["Text"], "Extra space between letters, in points."),
    attr("italic", Flag, &["Text"], "Italic."),
    attr("strike", Flag, &["Text"], "Struck through."),
    attr("color", Color, &["Span"], "Its words' color. Without it, the Text's."),
    attr("background", Color, &["Span"], "A color behind its words only, as a highlighter's (a fill in the words, not a box)."),
    attr("weight", ChosenKeyword(&["regular", "medium", "semibold", "bold"]), &["Span"], "Its words' weight. Without it, the Text's."),
    attr("italic", Flag, &["Span"], "Italic."),
    attr("strike", Flag, &["Span"], "Struck through."),
    attr("placeholder", Words, &["TextField"], "Shown while empty."),
    attr("on_submit", Action, &["TextField"], "The keyboard's return calls it."),
    attr("style", Own("a theme.toml [text] style"), &["TextField"], "The text's style; makes it a styled field (the app's look, not the platform's)."),
    attr("color", Color, &["TextField"], "The text's color (styled fields; an error on the platform's own). Default as a Text's."),
    attr("placeholder_color", Color, &["TextField"], "The placeholder's color (styled fields; an error on the platform's own)."),
    attr("capitalize", Keyword(&["words", "sentences"]), &["TextField"], "The keyboard's capitalization (styled fields)."),
    attr("keyboard", Keyword(&["number", "phone", "email"]), &["TextField"], "Which keyboard (styled fields)."),
    attr("on_change", Action, &["TextField"], "Called after every change, to reformat what was typed (styled fields)."),
    attr("lines", Number, &["TextField"], "More than one: a text area that grows (styled fields)."),
    attr("action", Action, &["Button"], "Tapping calls it. Required."),
    attr("style", Keyword(&["prominent", "plain", "destructive"]), &["Button"], "The platform's button style. Default prominent."),
    attr("label", Words, &["Button"], "What screen readers read, instead of the title."),
    attr("bind", Own("a bool field"), &["Toggle"], "The bool it shows and sets. Required."),
    attr("bind", Own("a u32 field, or a held record's"), &["Picker", "Segmented"], "The index of the option chosen, which it shows and sets. Required."),
    attr("options", Own("[\"…\", t(\"ns:key\"), …], or a Vec<String> field or method"), &["Picker", "Segmented"], "What it chooses between, in order. Required."),
    attr("bind", Own("an f64 field, or a held record's"), &["Slider"], "The number it shows and sets. Required."),
    attr("min", Number, &["Slider"], "The least it sets; may be negative. Default 0."),
    attr("max", Number, &["Slider"], "The most it sets. Default 1."),
    attr("step", Number, &["Slider"], "It sets `min:` plus a whole number of these (Material draws a tick at each); without it, anything between."),
    attr("value", Label, &["Slider"], "What screen readers read as its value. Default the number, as Rust writes it (`Text(field)` shows the same)."),
    attr("label", Words, &["Segmented", "Slider"], "What screen readers read it as, before its value. Required: neither shows a title."),
    attr("bind", Own("a twinui::Date, twinui::Time or i64 field"), &["DatePicker"], "What it shows and sets, which its type says: a day (`twinui::Date`), a time of day (`twinui::Time`), or both, as a moment (`i64`, ms since the Unix epoch, with `zone:`). Required."),
    attr("zone", Keyword(&["local", "utc"]), &["DatePicker"], "The time zone a moment is shown and picked in: the phone's (`local`, as it changes) or UTC. Required for an i64, and an error for a Date or a Time, which are in none."),
    attr("color", Color, INPUTS, "Its accent (Material's `primary`, iOS's tint): the chosen segment, the slider's track, the picker's value. Default the theme's `primary`."),
    attr("enabled", Condition, INPUTS, "It can be changed only while true; drawn the platform's disabled way otherwise."),
    attr("gap", Number, &["header"], "The gap between the header's children. Default 12."),
    attr("on_select", Own("an indexed action"), &["List"], "Tapping a row calls it with the row's index."),
    attr("key", Own("a String or i32 field of the row's record"), &["List"], "Each row's identity (Compose `key`, SwiftUI `ForEach(id:)`): rows keep their state and scroll position across inserts above them. Must be unique; opt-in."),
    attr("shader", Own("a path to a .wgsl file"), &["Canvas"], "The fragment shader, validated at compile time. Required."),
    attr("uniforms", Own("`fn …(&self) -> [f32; 4]`"), &["Canvas"], "Read every frame, passed as `twin.user`. Required."),
    attr("animate", Own("a bool field or method"), &["Canvas"], "Draw every frame only while true; otherwise once per change."),
    attr("label", Str, &["Canvas"], "What screen readers read. Required."),
    attr("value", Own("a binding"), &["Canvas"], "What changes, read after the label."),
    attr("asset", Own("\"file.png\" in assets/"), &["Image"], "The picture, from the crate. It or `url:` is required."),
    attr("url", Own("a String field, method or row's field"), &["Image"], "The picture, from the web: an `https:` address. Loaded at the size it's shown, kept in memory and on disk, and not loaded again as rows scroll; a row that leaves cancels its load. A host twinui.toml pins (`[[http.pins]]`) is reached only through its pins. Anything but `https:` (an `http:` address, a redirect to one) is a failure."),
    attr("placeholder", Own("\"file.png\" in assets/, or an Icon's symbol name"), &["Image"], "With `url:`: shown while it loads and while the String is empty; an icon at half the size, centered, in an Icon's color. A color is `background:`. Without it, nothing but the background."),
    attr("failure", Own("\"file.png\" in assets/, or an Icon's symbol name"), &["Image"], "With `url:`: shown when it doesn't load (no connection, an HTTP error, not a picture, not `https:`). Default the placeholder."),
    attr("decorative", Flag, &["Image", "Photo", "Icon"], "Hidden from screen readers (instead of a `label:`)."),
    attr("label", Words, &["Image", "Photo", "Icon"], "What screen readers read."),
    attr("size", Number, &["Image", "Photo"], "The picture's width and height, whatever its box: centered in a `frame:`, at the start of a `width:` or of what it fills. Default 48."),
    attr("shape", Keyword(&["square", "rounded", "circle"]), &["Image", "Photo"], "Its clip. Default square."),
    attr("size", Number, &["Icon"], "The symbol's size in points, whatever its box: centered in a `frame:`, at the start of a `width:` or of what it fills. Default 20."),
    attr("color", Color, &["Icon"], "Its color. Without it, as a Text's: the fill's `on`, the theme's `text`, or the platform's."),
    attr("color", Color, &["Progress"], "The filled part. Default the theme's `primary`."),
    attr("track", Color, &["Progress"], "The unfilled part."),
    attr("size", Number, &["Spacer"], "A fixed gap; without it, the free space."),
    attr("color", Color, &["Divider"], "The rule's color. The platform's without it."),
    attr("thickness", Number, &["Divider"], "In points. Default 1."),
    attr("reorder", Own("a `fn …(&mut self, from: u32, to: u32)` action"), &["for"], "Long-press a row and drag it; the action gets (from, to) when it's dropped."),
    // The shared set: one box model, in this order from the outside in, on every element that has
    // the part (decision D9a).
    attr("margin", Number, MARGINED, "Space outside, all round; not negative. On a Modal, from the screen's edges (default 20 at the sides)."),
    attr("margin_x", Number, MARGINED, "Space outside at the sides, where it differs from `margin`."),
    attr("margin_y", Number, MARGINED, "Space outside above and below, where it differs from `margin`."),
    attr("margin_top", Number, MARGINED, "Space outside above."),
    attr("margin_bottom", Number, MARGINED, "Space outside below."),
    attr("margin_start", Number, MARGINED, "Space outside before it (the left, in left-to-right text)."),
    attr("margin_end", Number, MARGINED, "Space outside after it."),
    attr("width", Number, BOXED, "A fixed width."),
    attr("frame", Number, FRAMED, "A fixed square, its content centered (a circle with a radius of half the side or more)."),
    attr("height", Number, &["Column", "Row", "Box", "Flow", "Scroll", "Card", "Text", "Button", "Toggle", "List", "Image", "Photo", "Icon", "Divider", "Picker", "Segmented", "Slider", "DatePicker"], "A fixed height."),
    attr("height", Number, &["TextField"], "Its height; makes it a styled field. Default 48 (80 for a text area, which grows from it)."),
    attr("height", Number, &["Canvas"], "Its height. Default 200."),
    attr("height", Number, &["Progress"], "The bar's height. Default 6."),
    attr("min_width", Number, BOXED, "At least this wide."),
    attr("fill", Flag, FILLED, "Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. Everything else keeps its natural size. A fixed `width:` or `frame:` is its size instead."),
    attr("fill", Flag, &["Row"], "Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. With `justify: center` it does unless it says `fill: false`."),
    attr("fill", Flag, &["Text"], "Takes the space it's given: as wide as a Column or a Box, a share of what's free in a Row. With `align: center` it does unless it says `fill: false`."),
    attr("fill", Flag, &["TextField", "Toggle", "Canvas", "Progress", "Picker", "Segmented", "Slider", "DatePicker"], "`false`: its natural size. It has none to speak of, so by default it takes the space it's given."),
    attr("shadow", Number, DRAWN, "Elevation in points."),
    attr("radius", Number, &["Column", "Card", "Row", "Box", "Flow", "Scroll", "Text", "List", "Image", "Photo", "Icon"], "Corner radius, of the fill, the border, the clip and the tap together; one of half the height or more is a circle or pill (`twinui new`'s theme.toml has `[radius] round = 9999` for it: `radius: round`). The `card` look's is 12."),
    attr("radius", Number, &["TextField"], "Corner radius (styled fields). Default 12."),
    attr("radius", Number, &["Canvas"], "Corner radius. Default 12."),
    attr("radius", Number, &["Progress"], "Corner radius. Default half the height."),
    attr("background", Color, &["Column", "Card", "Row", "Box", "Flow", "Scroll", "Text", "List", "Canvas", "Image", "Photo", "Icon"], "A color behind it and its padding; Text and Icons in it that name no color get its `on` role. With the `card` look: the theme's `surface` without it (the platform's surface without one), and no edge with it unless it names a `border` or `border_width`."),
    attr("background", Color, &["TextField"], "Fill color; makes it a styled field."),
    attr("border", Color, &["Column", "Card", "Row", "Box", "Flow", "Scroll", "Text", "List", "Canvas", "Image", "Photo", "Icon"], "Edge color, drawn inside its box. The `card` look's is the theme's `border` (the platform's outline) on a Card that names no fill, and none on one that does."),
    attr("border", Color, &["TextField"], "Border color; makes it a styled field."),
    attr("border_width", Number, DRAWN, "Edge width in points. Default 1 where there's an edge; giving it gives one."),
    attr("border_style", Keyword(&["solid", "dashed"]), DRAWN, "`dashed`: 6-point dashes, 6 apart."),
    attr("opacity", Number, BOXED, "Drawn at this opacity (0 to 1)."),
    attr("action", Action, TAPPABLE, "Tapping calls it; it's read as one element, as a button."),
    attr("label", Label, LABELED, "What screen readers and UI tests read for the whole of it, instead of its children's words."),
    attr("value", Label, LABELED, "What it's at, read after its words: a checked row's \"Done\", a tally's \"3 of 5\"."),
    attr("actions", Own("`[(words, action), …]`"), LABELED, "Actions TalkBack and VoiceOver offer on it by name, besides a tap: `actions: [(\"Move up\", up(index)), (\"Move down\", down(index))]` on a row only dragged otherwise."),
    attr("heading", Flag, LABELED, "Read as a heading: TalkBack and VoiceOver can jump from heading to heading."),
    attr("checked", Test, LABELED, "A checkbox: its `action:` toggles it, and TalkBack and VoiceOver read whether it's checked (iOS: selected). It needs an `action:`; `value:` words the state (\"Done\", \"Not done\") instead of the platform's."),
    attr("dimmed", Condition, TAPPABLE, "Dimmed to half while true, but still tappable."),
    attr("enabled", Condition, TAPPABLE, "Its `action:` can be tapped only while true; dimmed to half otherwise. It needs an `action:`, and nothing inside that takes taps of its own (iOS would stop those, and Android not)."),
    attr("padding", Number, &["Column", "Card", "Row", "Box", "Flow", "Text", "Image", "Photo", "Icon"], "Space inside, all round. Default 0; the `card` look's is 16."),
    attr("padding", Number, &["Scroll"], "Space inside the scrolled content, all round. Default 0."),
    attr("padding", Number, &["List"], "Space around the rows. Default 0."),
    attr("padding", Number, &["TextField"], "Space inside the field, around the text (styled fields; an error on the platform's own). Default 16 at the sides, 8 above and below a text area."),
    attr("padding_x", Number, PADDED, "Space inside at the sides, where it differs from `padding`."),
    attr("padding_y", Number, PADDED, "Space inside above and below, where it differs from `padding`."),
    attr("padding_top", Number, PADDED, "Space inside above."),
    attr("padding_bottom", Number, PADDED, "Space inside below."),
    attr("padding_start", Number, PADDED, "Space inside before the content."),
    attr("padding_end", Number, PADDED, "Space inside after the content."),
];

/// Names that went, one spelling per meaning: (the old name, the element it's about or "" for
/// any, what to write).
pub const RENAMED: &[(&str, &str, &str)] = &[
    ("spacing", "", "it's `gap:` now"),
    ("rigid", "", "everything keeps its natural size unless it says `fill: true`, and a Card's look fills, so `fill: false` turns that off"),
    ("size", "", "a fixed box is `frame:` now; `size:` is for Icon, Image, Photo and Spacer"),
    ("padding", "Modal", "a Modal's distance from the screen's edges is `margin:` now"),
];

/// The attributes `element` takes, in the table's order.
pub fn of(element: &str) -> impl Iterator<Item = &'static Attribute> {
    // A tab bar's items are the platform's own, found by their titles (iOS has no ID for them).
    let every = !["header", "Tabs", "Tab", "Span"].contains(&element);
    ATTRIBUTES.iter().filter(move |a| a.elements.contains(&element) || (every && a.elements == EVERY))
}
