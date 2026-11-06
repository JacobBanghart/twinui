//! Every attribute of the view language, declared once: its name, what it takes, the elements
//! that take it, and what it does. The checker reads an element's attributes from this table
//! ([`crate::check`]), and the reference, `twinui::view` (what the editor completes and hovers)
//! and tests/coverage.rs are made from it, so none of them can drift from the others.

/// What an attribute takes, and so how the checker reads it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Takes {
    /// A number, or a spacing or radius token from theme.toml.
    Number,
    /// [`Takes::Number`], or one chosen by the state, or a Rust expression of a number.
    Chosen,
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
            Takes::Number => "a number or a spacing/radius token".into(),
            Takes::Chosen => format!("a number, a spacing/radius token, `if … {{ a }} else {{ b }}`, or an expression"),
            Takes::Color => format!("a color role{CHOSEN}"),
            Takes::Keyword(words) => words.join(" | "),
            Takes::ChosenKeyword(words) => format!("{}{CHOSEN}", words.join(" | ")),
            Takes::Words => "words: \"…\" or t(\"ns:key\", name: value…)".into(),
            Takes::Str => "a string literal".into(),
            Takes::Flag => "true or false".into(),
            Takes::Action => "an action".into(),
            Takes::Condition => "a bool field or method".into(),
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

pub const ATTRIBUTES: &[Attribute] = &[
    attr("id", Own("\"literal\", a String binding, or a Rust expression"), EVERY, "A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier."),
    attr("spacing", Number, &["Column"], "The gap between children. Default 8."),
    attr("padding", Number, &["Column"], "Space inside, all round. Default 0."),
    attr("align", Keyword(&["start", "center"]), &["Column"], "`center`: children centered across (horizontally). Default start."),
    attr("background", Color, &["Column"], "A color behind it and its padding; Text and Icons inside that name no color get its `on` role."),
    attr("spacing", Number, &["Row"], "The gap between children. Default 8."),
    attr("align", Keyword(&["top"]), &["Row"], "Across the row: `top`; the middle without it. (`align: center` is an error: to center along the row, `justify: center`.)"),
    attr("justify", Keyword(&["start", "center"]), &["Row"], "Along the row: `center`: children at their natural widths, centered. Default start (the first Text or TextField fills)."),
    attr("align", Keyword(&["center", "top_start", "top_end", "bottom_start", "bottom_end"]), &["Stack"], "Where the children sit. Default center."),
    attr("fill", Flag, &["Stack"], "As wide as its parent, and so are its children."),
    attr("spacing", Number, &["Flow"], "The gap between chips, both ways. Default 8."),
    attr("spacing", Number, &["Scroll"], "The gap between children. Default 8."),
    attr("padding", Number, &["Scroll"], "Space inside the scrolled content, all round. Default 0."),
    attr("padding_x", Number, &["Scroll"], "Horizontal padding, where it differs from `padding`."),
    attr("padding_y", Number, &["Scroll"], "Vertical padding, where it differs from `padding`."),
    attr("align", Keyword(&["start", "center"]), &["Scroll"], "`center`: children centered across. Default start."),
    attr("background", Color, &["Scroll"], "A color behind it; Text and Icons inside that name no color get its `on` role."),
    attr("scrolled", Own("a bool field"), &["Scroll"], "Set true while the content is scrolled past its top (by more than 10 points)."),
    attr("spacing", Number, &["Card"], "The gap between children. Default 0."),
    attr("padding", Chosen, &["Card"], "Space inside, all round. Default 16."),
    attr("radius", Number, &["Card"], "Corner radius. Default 12; `round` (9999) for a circle or pill."),
    attr("action", Action, &["Card"], "Tapping calls it; the card is read as one element."),
    attr("background", Color, &["Card"], "Fill color: then no edge unless it names a `border` or `border_width`, and Text and Icons inside that name no color get the fill's `on` role. Without it, the theme's `surface` (the platform's surface without one), edged."),
    attr("border", Color, &["Card"], "Edge color. Without it, the theme's `border` (the platform's outline) on a Card that names no fill, and no edge on one that does."),
    attr("border_width", Chosen, &["Card"], "Edge width in points. Default 1 where there's an edge; giving it gives one."),
    attr("border_style", Keyword(&["solid", "dashed"]), &["Card"], "`dashed`: 6-point dashes, 6 apart."),
    attr("progress", Fraction, &["Card"], "That much of the width (0 to 1), from the leading edge, filled with `progress_color` behind the content."),
    attr("progress_color", Color, &["Card"], "The `progress:` fill. Default the theme's `primary`."),
    attr("shadow", Chosen, &["Card"], "Elevation in points."),
    attr("rigid", Flag, &["Card"], "Its natural size in a Row, instead of a share of the width."),
    attr("align", Keyword(&["start", "center"]), &["Card"], "`center`: children centered across. Default start."),
    attr("padding_x", Chosen, &["Card"], "Horizontal padding, where it differs from `padding`."),
    attr("padding_y", Chosen, &["Card"], "Vertical padding, where it differs from `padding`."),
    attr("size", Chosen, &["Card"], "A fixed square, its content centered (a circle with `radius: round`)."),
    attr("width", Chosen, &["Card"], "A fixed width."),
    attr("min_width", Chosen, &["Card"], "At least this wide."),
    attr("height", Chosen, &["Card"], "A fixed height."),
    attr("opacity", Chosen, &["Card"], "Drawn at this opacity (0 to 1)."),
    attr("label", Label, &["Card"], "What screen readers and UI tests read for the whole card, instead of its children's words."),
    attr("dimmed", Condition, &["Card"], "Dimmed to half while true, but still tappable."),
    attr("enabled", Condition, &["Card"], "Tappable only while true; dimmed to half otherwise."),
    attr("shown", Own("a bool field or method, or `field == \"value\"`"), &["Modal"], "Shown while true. Required."),
    attr("on_dismiss", Action, &["Modal"], "Back, or a tap outside, calls it."),
    attr("scrim", Color, &["Modal"], "A color dimming the screen (the platform's dimming without it)."),
    attr("max_width", Number, &["Modal"], "The most the content takes."),
    attr("padding", Number, &["Modal"], "At least this much space on each side. Default 20."),
    attr("dismiss_outside", Flag, &["Modal"], "`false`: a tap outside does nothing. Default true."),
    attr("style", Own("title | headline | body | caption, or a theme.toml [text] style"), &["Text"], "The type style: the app's own of that name first. Default body (the theme's `body` when it has one)."),
    attr("color", Color, &["Text"], "Its color. Without it, the `on` role of the fill it sits on, else the theme's `text` (a `caption` on no fill: `text_secondary`), else the platform's."),
    attr("weight", ChosenKeyword(&["regular", "medium", "semibold", "bold"]), &["Text"], "Overrides the style's weight."),
    attr("upper", Flag, &["Text"], "Upper-cased."),
    attr("lines", Number, &["Text"], "At most this many lines, ending in an ellipsis."),
    attr("tracking", Number, &["Text"], "Extra space between letters, in points."),
    attr("align", Keyword(&["start", "center"]), &["Text"], "`center`: centered across the available width (the text's own alignment)."),
    attr("italic", Flag, &["Text"], "Italic."),
    attr("strike", Flag, &["Text"], "Struck through."),
    attr("placeholder", Words, &["TextField"], "Shown while empty."),
    attr("on_submit", Action, &["TextField"], "The keyboard's return calls it."),
    attr("style", Own("a theme.toml [text] style"), &["TextField"], "The text's style; makes it a styled field (the app's look, not the platform's)."),
    attr("color", Color, &["TextField"], "The text's color (styled fields). Default as a Text's."),
    attr("placeholder_color", Color, &["TextField"], "The placeholder's color (styled fields)."),
    attr("background", Color, &["TextField"], "Fill color; makes it a styled field."),
    attr("border", Color, &["TextField"], "Border color; makes it a styled field."),
    attr("radius", Number, &["TextField"], "Corner radius (styled fields). Default 12."),
    attr("height", Number, &["TextField"], "Its height; makes it a styled field. Default 48 (80 for a text area)."),
    attr("padding_x", Number, &["TextField"], "Space before and after the text (styled fields). Default 16."),
    attr("capitalize", Keyword(&["words", "sentences"]), &["TextField"], "The keyboard's capitalization (styled fields)."),
    attr("keyboard", Keyword(&["number", "phone", "email"]), &["TextField"], "Which keyboard (styled fields)."),
    attr("on_change", Action, &["TextField"], "Called after every change, to reformat what was typed (styled fields)."),
    attr("lines", Number, &["TextField"], "More than one: a text area that grows (styled fields)."),
    attr("action", Action, &["Button"], "Tapping calls it. Required."),
    attr("style", Keyword(&["prominent", "plain", "destructive"]), &["Button"], "The platform's button style. Default prominent."),
    attr("label", Words, &["Button"], "What screen readers read, instead of the title."),
    attr("bind", Own("a bool field"), &["Toggle"], "The bool it shows and sets. Required."),
    attr("spacing", Number, &["header"], "The gap between the header's children. Default 12."),
    attr("padding", Number, &["List"], "Space around the rows. Default 0."),
    attr("on_select", Own("an indexed action"), &["List"], "Tapping a row calls it with the row's index."),
    attr("key", Own("a String or i32 field of the row's record"), &["List"], "Each row's identity (Compose `key`, SwiftUI `ForEach(id:)`): rows keep their state and scroll position across inserts above them. Must be unique; opt-in."),
    attr("shader", Own("a path to a .wgsl file"), &["Canvas"], "The fragment shader, validated at compile time. Required."),
    attr("uniforms", Own("`fn …(&self) -> [f32; 4]`"), &["Canvas"], "Read every frame, passed as `twin.user`. Required."),
    attr("animate", Own("a bool field or method"), &["Canvas"], "Draw every frame only while true; otherwise once per change."),
    attr("height", Number, &["Canvas"], "Its height. Default 200."),
    attr("label", Str, &["Canvas"], "What screen readers read. Required."),
    attr("value", Own("a binding"), &["Canvas"], "What changes, read after the label."),
    attr("asset", Own("\"file.png\" in assets/"), &["Image"], "The picture. Required."),
    attr("decorative", Flag, &["Image"], "Hidden from screen readers (instead of a `label:`)."),
    attr("label", Words, &["Image"], "What screen readers read."),
    attr("size", Chosen, &["Image"], "Width and height. Default 48."),
    attr("shape", Keyword(&["square", "rounded", "circle"]), &["Image"], "Its clip. Default square."),
    attr("decorative", Flag, &["Photo"], "Hidden from screen readers (instead of a `label:`)."),
    attr("label", Words, &["Photo"], "What screen readers read."),
    attr("size", Chosen, &["Photo"], "Width and height. Default 48."),
    attr("shape", Keyword(&["square", "rounded", "circle"]), &["Photo"], "Its clip. Default square."),
    attr("size", Chosen, &["Icon"], "Its size in points. Default 20."),
    attr("color", Color, &["Icon"], "Its color. Without it, as a Text's: the fill's `on`, the theme's `text`, or the platform's."),
    attr("decorative", Flag, &["Icon"], "Hidden from screen readers (instead of a `label:`)."),
    attr("label", Words, &["Icon"], "What screen readers read."),
    attr("height", Number, &["Progress"], "The bar's height. Default 6."),
    attr("radius", Number, &["Progress"], "Corner radius. Default half the height."),
    attr("color", Color, &["Progress"], "The filled part. Default the theme's `primary`."),
    attr("track", Color, &["Progress"], "The unfilled part."),
    attr("size", Chosen, &["Spacer"], "A fixed gap; without it, the free space."),
    attr("color", Color, &["Divider"], "The rule's color. The platform's without it."),
    attr("thickness", Number, &["Divider"], "In points. Default 1."),
    attr("reorder", Own("a `fn …(&mut self, from: u32, to: u32)` action"), &["for"], "Long-press a row and drag it; the action gets (from, to) when it's dropped."),
];

/// The attributes `element` takes, in the table's order.
pub fn of(element: &str) -> impl Iterator<Item = &'static Attribute> {
    let every = element != "header";
    ATTRIBUTES.iter().filter(move |a| a.elements.contains(&element) || (every && a.elements == EVERY))
}
