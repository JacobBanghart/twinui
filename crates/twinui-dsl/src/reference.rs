//! The view language's reference: what each element is and what each attribute does. The
//! names and what they take come from the checker itself ([`crate::vocabulary`]); this adds the
//! words. Two files are generated from it (tests/reference.rs keeps them current):
//! docs/reference/elements.md, and `twinui::view`, the rustdoc items the editor shows when
//! hovering an element or attribute in a `view { … }`.

use crate::check::Vocabulary;

/// (element, what it is, what comes first in its parentheses: "" for nothing)
pub const ELEMENTS: &[(&str, &str, &str)] = &[
    ("Column", "Children top to bottom (SwiftUI `VStack`, Compose `Column`).", ""),
    ("Row", "Children side by side, centered vertically; the first Text or TextField fills the space (SwiftUI `HStack`, Compose `Row`).", ""),
    ("Stack", "Children layered on each other, each at its natural size (SwiftUI `ZStack`, Compose `Box`).", ""),
    ("Flow", "Children in rows that wrap (chips), each at its natural size.", ""),
    ("Scroll", "A vertically scrolling column.", ""),
    ("Card", "A rounded column on the theme's surface, edged unless it names its own fill; with `action:`, tappable and read as one element.", ""),
    ("Modal", "The app's own dialog: its children over a dimmed screen while `shown:` is true.", ""),
    ("Text", "Words: a literal, `t(\"ns:key\", name: value…)`, a binding (String, Option<String>, i32, f64), or a Rust expression (`format!(…)`, `name.len()`).", "the text"),
    ("TextField", "An input editing a String field (the platform's outlined field, or the app's look with `style:`/`background:` or theme.toml's [defaults.TextField]).", "the String field it edits"),
    ("Button", "The platform's button.", "the title"),
    ("Toggle", "A switch bound to a bool field.", "the title"),
    ("List", "A lazy list of rows over a Vec field; `|item, index|` names the row; an optional `header(spacing) { … }` scrolls with it.", "the Vec field"),
    ("Canvas", "A wgpu surface drawing a WGSL shader.", ""),
    ("Image", "A picture from the crate's assets/.", ""),
    ("Photo", "A picture from a file named by a String (a photo the user took).", "the String holding the path or file:// URI"),
    ("Icon", "An SF Symbols name (Android shows the mapped Material icon), names chosen by the state (`if open { \"chevron.up\" } else { \"chevron.down\" }`), or a String binding.", "the symbol's name"),
    ("Progress", "A bar filled to an f64 (0 to 1).", "an f64 field or method, or an expression"),
    ("Spacer", "With `size:`, a fixed gap (height in a column, width in a row); without, the free space.", ""),
    ("Divider", "A hairline rule across a column (down a row).", ""),
    ("Native", "The app's own @Composable and SwiftUI View (in its crate's android/kotlin/ and ios/), for what no element does. Each named argument is passed by name: a field, `&self` method, row item or `item.field` as its value; `bind(field)` as a value and its setter (Compose `name` + `onNameChange`, SwiftUI `@Binding`); an action as a callback; a string or a number. `twinui generate` prints the signature it calls when the app hasn't written it.", "the view's name, a string"),
    ("header", "A List's header: `header(spacing: …) { … }` before its row, scrolling with the rows, laid out as a column.", ""),
];

/// (element, or "*" for every element; attribute; what it takes where the checker doesn't say;
/// what it does)
pub const ATTRIBUTES: &[(&str, &str, &str, &str)] = &[
    ("*", "id", "\"literal\", a String binding, or a Rust expression", "A test ID: Compose testTag (a resource-id for Maestro) and iOS accessibilityIdentifier."),
    ("Column", "spacing", "", "The gap between children. Default 8."),
    ("Column", "padding", "", "Space inside, all round. Default 0."),
    ("Column", "align", "", "`center`: children centered across (horizontally). Default start."),
    ("Column", "background", "", "A color behind it and its padding; Text and Icons inside that name no color get its `on` role."),
    ("Row", "spacing", "", "The gap between children. Default 8."),
    ("Row", "align", "", "Across the row: `top`; the middle without it. (`align: center` is an error: to center along the row, `justify: center`.)"),
    ("Row", "justify", "", "Along the row: `center`: children at their natural widths, centered. Default start (the first Text or TextField fills)."),
    ("Stack", "align", "", "Where the children sit. Default center."),
    ("Stack", "fill", "", "As wide as its parent, and so are its children."),
    ("Flow", "spacing", "", "The gap between chips, both ways. Default 8."),
    ("Scroll", "spacing", "", "The gap between children. Default 8."),
    ("Scroll", "padding", "", "Space inside the scrolled content, all round. Default 0."),
    ("Scroll", "padding_x", "", "Horizontal padding, where it differs from `padding`."),
    ("Scroll", "padding_y", "", "Vertical padding, where it differs from `padding`."),
    ("Scroll", "align", "", "`center`: children centered across. Default start."),
    ("Scroll", "background", "", "A color behind it; Text and Icons inside that name no color get its `on` role."),
    ("Scroll", "scrolled", "a bool field", "Set true while the content is scrolled past its top (by more than 10 points)."),
    ("Card", "spacing", "", "The gap between children. Default 0."),
    ("Card", "padding", "", "Space inside, all round. Default 16."),
    ("Card", "radius", "", "Corner radius. Default 12; `round` (9999) for a circle or pill."),
    ("Card", "action", "an action", "Tapping calls it; the card is read as one element."),
    ("Card", "background", "", "Fill color: then no edge unless it names a `border` or `border_width`, and Text and Icons inside that name no color get the fill's `on` role. Without it, the theme's `surface` (the platform's surface without one), edged."),
    ("Card", "border", "", "Edge color. Without it, the theme's `border` (the platform's outline) on a Card that names no fill, and no edge on one that does."),
    ("Card", "border_width", "", "Edge width in points. Default 1 where there's an edge; giving it gives one."),
    ("Card", "border_style", "", "`dashed`: 6-point dashes, 6 apart."),
    ("Card", "progress", "an f64 field or method, or an expression", "That much of the width (0 to 1), from the leading edge, filled with `progress_color` behind the content."),
    ("Card", "progress_color", "", "The `progress:` fill. Default the theme's `primary`."),
    ("Card", "shadow", "", "Elevation in points."),
    ("Card", "rigid", "", "Its natural size in a Row, instead of a share of the width."),
    ("Card", "align", "", "`center`: children centered across. Default start."),
    ("Card", "padding_x", "", "Horizontal padding, where it differs from `padding`."),
    ("Card", "padding_y", "", "Vertical padding, where it differs from `padding`."),
    ("Card", "size", "", "A fixed square, its content centered (a circle with `radius: round`)."),
    ("Card", "width", "", "A fixed width."),
    ("Card", "min_width", "", "At least this wide."),
    ("Card", "height", "", "A fixed height."),
    ("Card", "opacity", "", "Drawn at this opacity (0 to 1)."),
    ("Card", "label", "words or a String binding", "What screen readers and UI tests read for the whole card, instead of its children's words."),
    ("Card", "dimmed", "a bool field or method", "Dimmed to half while true, but still tappable."),
    ("Card", "enabled", "a bool field or method", "Tappable only while true; dimmed to half otherwise."),
    ("Modal", "shown", "a bool field or method, or `field == \"value\"`", "Shown while true. Required."),
    ("Modal", "on_dismiss", "an action", "Back, or a tap outside, calls it."),
    ("Modal", "scrim", "", "A color dimming the screen (the platform's dimming without it)."),
    ("Modal", "max_width", "", "The most the content takes."),
    ("Modal", "padding", "", "At least this much space on each side. Default 20."),
    ("Modal", "dismiss_outside", "true or false", "`false`: a tap outside does nothing. Default true."),
    ("Text", "style", "title | headline | body | caption, or a theme.toml [text] style", "The type style: the app's own of that name first. Default body (the theme's `body` when it has one)."),
    ("Text", "color", "", "Its color. Without it, the `on` role of the fill it sits on, else the theme's `text` (a `caption` on no fill: `text_secondary`), else the platform's."),
    ("Text", "weight", "", "Overrides the style's weight."),
    ("Text", "upper", "", "Upper-cased."),
    ("Text", "lines", "", "At most this many lines, ending in an ellipsis."),
    ("Text", "tracking", "", "Extra space between letters, in points."),
    ("Text", "align", "", "`center`: centered across the available width (the text's own alignment)."),
    ("Text", "italic", "", "Italic."),
    ("Text", "strike", "", "Struck through."),
    ("TextField", "placeholder", "", "Shown while empty."),
    ("TextField", "on_submit", "an action", "The keyboard's return calls it."),
    ("TextField", "style", "a theme.toml [text] style", "The text's style; makes it a styled field (the app's look, not the platform's)."),
    ("TextField", "color", "", "The text's color (styled fields). Default as a Text's."),
    ("TextField", "placeholder_color", "", "The placeholder's color (styled fields)."),
    ("TextField", "background", "", "Fill color; makes it a styled field."),
    ("TextField", "border", "", "Border color; makes it a styled field."),
    ("TextField", "radius", "", "Corner radius (styled fields). Default 12."),
    ("TextField", "height", "", "Its height; makes it a styled field. Default 48 (80 for a text area)."),
    ("TextField", "padding_x", "", "Space before and after the text (styled fields). Default 16."),
    ("TextField", "capitalize", "", "The keyboard's capitalization (styled fields)."),
    ("TextField", "keyboard", "", "Which keyboard (styled fields)."),
    ("TextField", "on_change", "an action", "Called after every change, to reformat what was typed (styled fields)."),
    ("TextField", "lines", "", "More than one: a text area that grows (styled fields)."),
    ("Button", "action", "an action", "Tapping calls it. Required."),
    ("Button", "style", "", "The platform's button style. Default prominent."),
    ("Button", "label", "", "What screen readers read, instead of the title."),
    ("Toggle", "bind", "a bool field", "The bool it shows and sets. Required."),
    ("header", "spacing", "", "The gap between the header's children. Default 12."),
    ("List", "padding", "", "Space around the rows. Default 0."),
    ("List", "on_select", "an indexed action", "Tapping a row calls it with the row's index."),
    ("List", "key", "a String or i32 field of the row's record", "Each row's identity (Compose `key`, SwiftUI `ForEach(id:)`): rows keep their state and scroll position across inserts above them. Must be unique; opt-in."),
    ("Canvas", "shader", "a path to a .wgsl file", "The fragment shader, validated at compile time. Required."),
    ("Canvas", "uniforms", "`fn …(&self) -> [f32; 4]`", "Read every frame, passed as `twin.user`. Required."),
    ("Canvas", "animate", "a bool field or method", "Draw every frame only while true; otherwise once per change."),
    ("Canvas", "height", "", "Its height. Default 200."),
    ("Canvas", "label", "", "What screen readers read. Required."),
    ("Canvas", "value", "a binding", "What changes, read after the label."),
    ("Image", "asset", "\"file.png\" in assets/", "The picture. Required."),
    ("Image", "decorative", "true or false", "Hidden from screen readers (instead of a `label:`)."),
    ("Image", "label", "", "What screen readers read."),
    ("Image", "size", "", "Width and height. Default 48."),
    ("Image", "shape", "", "Its clip. Default square."),
    ("Photo", "decorative", "true or false", "Hidden from screen readers (instead of a `label:`)."),
    ("Photo", "label", "", "What screen readers read."),
    ("Photo", "size", "", "Width and height. Default 48."),
    ("Photo", "shape", "", "Its clip. Default square."),
    ("Icon", "size", "", "Its size in points. Default 20."),
    ("Icon", "color", "", "Its color. Without it, as a Text's: the fill's `on`, the theme's `text`, or the platform's."),
    ("Icon", "decorative", "", "Hidden from screen readers (instead of a `label:`)."),
    ("Icon", "label", "", "What screen readers read."),
    ("Progress", "height", "", "The bar's height. Default 6."),
    ("Progress", "radius", "", "Corner radius. Default half the height."),
    ("Progress", "color", "", "The filled part. Default the theme's `primary`."),
    ("Progress", "track", "", "The unfilled part."),
    ("Spacer", "size", "", "A fixed gap; without it, the free space."),
    ("Divider", "color", "", "The rule's color. The platform's without it."),
    ("Divider", "thickness", "", "In points. Default 1."),
];

/// What an attribute takes: the checker's word for it, or the table's.
fn takes(element: &str, attribute: &str, checker: &Option<String>) -> String {
    let doc = ATTRIBUTES.iter().find(|(e, a, _, _)| (*e == element || *e == "*") && *a == attribute);
    match (doc, checker) {
        (Some((_, _, written, _)), _) if !written.is_empty() => written.to_string(),
        (_, Some(kind)) => kind.clone(),
        _ => "a value".to_string(),
    }
}

fn doc(element: &str, attribute: &str) -> &'static str {
    ATTRIBUTES.iter().find(|(e, a, _, _)| *e == element && *a == attribute).or_else(|| ATTRIBUTES.iter().find(|(e, a, _, _)| *e == "*" && *a == attribute)).map_or("", |d| d.3)
}

/// Attributes the checker asks for that have no words here, and words for attributes it
/// doesn't ask for: both should be empty.
pub fn gaps(vocabulary: &[Vocabulary]) -> (Vec<String>, Vec<String>) {
    let mut undocumented = Vec::new();
    for (element, attributes) in vocabulary {
        for (attribute, _) in attributes {
            if doc(element, attribute).is_empty() {
                undocumented.push(format!("{element}.{attribute}"));
            }
        }
    }
    let stale = ATTRIBUTES
        .iter()
        .filter(|(e, a, _, _)| *e != "*" && !vocabulary.iter().any(|(ve, va)| ve == e && va.iter().any(|(n, _)| n == a)))
        .map(|(e, a, _, _)| format!("{e}.{a}"))
        .collect();
    (undocumented, stale)
}

/// The reference's words on Rust expressions in a view.
const EXPRESSIONS: &str = "## Expressions\n\nWhere an element reads a bool (`if`, `shown:`, `enabled:`, `dimmed:`), words (Text, `id:`) or a number (`progress:`, Progress, sizes and widths), the view may write a Rust expression instead of a name: `if !contacts.is_empty()`, `Text(format!(\"{}/{}\", done, total))`, `Progress(done as f64 / total as f64)`, and in a row `if step.urgent && !step.checked`. The macro makes each a method of the state (`expr_contacts_is_empty`), so rustc checks it where it's written, and the native screen reads its value like a field's, again whenever an action changes it.\n\n- One expression: no closures (`|s| …`), blocks or statements. An `if`/`else` or `match` between expressions is one. Logic that needs more goes in a `fn` on the impl, called as `self.method()`.\n- Name the state's fields bare (`contacts`: a Copy field by value, any other by reference), its methods as `self.method()`; call functions by name (`tr(…)`), and give anything else from outside the screen its path (`crate::x`).\n- Text shows a String, &str, char, number, or an Option of one (None shows nothing). Rust writes every number a view shows, a bound field's too: `1.0` shows `1` on both platforms.\n- A row expression reads the row's item or index. The list is then shown as one generated record per row (`EmergencyStepsRow`: the item's fields and each expression's value), so a row's values arrive together. `if`, Text and `id:` take one in `for` and List rows; other attributes take expressions of the state.\n- A panic in an expression (or any of the screen's code) logs the screen, the expression and its view line (logcat, or stderr on iOS), then the app crashes, in debug and release builds alike.\n\n## Values chosen by the state\n\nAn attribute that takes a color, a number or a keyword (`weight:`), and Icon's symbol, can choose between its values: `background: if expired { error } else { timer }`, `border_width: if chosen { 2 } else { 1 }`, `Icon(if open { \"chevron.up\" } else { \"chevron.down\" })`, with any number of `else if`s. The test is anything an `if` takes, a row's too (`if !chip.chosen { clear } else if chip.water { warning } else { primary }`); each branch is checked as the attribute's own value. The native code picks the value, so the element stays the same element (a field keeps its focus).\n\n## Translations\n\nWhere an element takes words, `t(\"ns:key\")` shows the message `key` of the catalog's namespace `ns` (twinui.toml `[i18n]`) in the app's language. Arguments fill its `{{placeholders}}`: `t(\"common:nContacts\", count: contacts.len())`, `t(\"contacts:deleteModal.message\", name: contact.name)`. Each is a field, a getter, `item.field`, a literal, or a Rust expression; `count` picks the plural form and `context` the variant. With arguments it's a method of the state (`t_common_n_contacts`), like an expression. The compiler checks that the key is in the catalog's source language, that the arguments are its placeholders (less the `defaults`), and that a plural gets `count`. In Rust, `twinui::t!(\"ns:key\", name = value)` is the same, checked the same way.\n\n";

/// The reference's theme.toml section: its sections, and the roles twinui knows.
fn theme_section() -> String {
    let mut out = String::from("## The theme\n\nAn app's theme.toml, next to its Cargo.toml: `[spacing]` and `[radius]` (lengths), `[palette]` (raw colors: `white = \"#FFFFFF\"`, `purple = { 700 = \"#785AB0\" }`), `[colors]` (roles: a palette name, one at an alpha, `\"white@75%\"`, or a hex; once or `{ light, dark }`; `on = \"role\"` names the color of content on it), `[text]` (`{ size, line, weight, tracking, font_padding, max_scale }`), `[defaults.Element]`, `[look.name]`, and `[platform] dynamic_color` (Android's wallpaper colors under the theme's; on only for a theme without colors).\n\nViews name roles, never the palette: a palette name in a view is an error that names the roles of that color. Looks and defaults may name the palette. Text styles scale with the user's text size on both platforms (iOS: Dynamic Type, relative to the UIKit style nearest the size), at most `max_scale` times.\n\nThe color roles twinui knows. Its elements read them where the view says nothing, and they become Material's color scheme (so its Button, Switch, fields and dialogs wear them) and iOS's tint:\n\n| role | read by | Material |\n|---|---|---|\n");
    for (role, what, material) in crate::theme::COLOR_ROLES {
        out.push_str(&format!("| `{role}` | {what} | {} |\n", material.join(", ")));
    }
    out.push_str("\nThe type roles: `style: title` and the rest name the app's style of that name, the platform's without one; they become Material's typography.\n\n| style | for | Material |\n|---|---|---|\n");
    for (role, what, material) in crate::theme::TEXT_ROLES {
        out.push_str(&format!("| `{role}` | {what} | {} |\n", material.join(", ")));
    }
    out.push('\n');
    out
}

/// The reference's words on `if` and `for`.
const CONTROL: &str = "## `if` and `for`\n\n- `if cond { … } else { … }`: `cond` is a bool field or `&self -> bool` method, `!` to negate, `field == \"value\"` on a String field, a row's `item.field`, or a Rust expression. SwiftUI `if`, Compose `if`.\n- `for item in items { … }` (or `for item, index in items`): the children once per item of a `Vec<String>` or `Vec` of records field, laid out by the parent; not lazy (a long list is a List). `for item, index in items, reorder: moved { … }`: long-press a row and drag it; `fn moved(&mut self, from: u32, to: u32)` gets where it went. SwiftUI `ForEach`, Compose `forEach`.\n\n";

/// The reference's words on components.
const COMPONENTS: &str = "## Components\n\n`component Name(param, …) { … }`, between a screen's impl and its view, is a piece of view used as `Name(param: value, …)`: its body with each parameter replaced by the value given. A parameter written `param?` may be left out; the attributes it's given in the body are then left out too. Components every screen in a crate uses go in `twinui::components! { … }` in its `src/components.rs`, which must be a module of the crate (`mod components;` in src/lib.rs).\n\nA component takes children where its body says `children`: `component Section(heading) { Card { Text(heading) children } }`, used as `Section(heading: t(\"profile:medical\")) { … }`. The children are the screen's: its fields, actions, expressions and the rows around the use. A parameter written alone as an element is a named slot, filled at the use by a block of that name among the children (`Dialog(…) { top { Icon(…) } Button(…) }`); `children?` or `top?` makes a slot optional. Children for a component without a slot, a slot left empty, an unknown slot or one given twice are errors.\n\nA use of a component with children is generated as a function of its own: a `@Composable` taking `content: @Composable ColumnScope.() -> Unit` (the slot's scope), and a SwiftUI View generic over `Content: View` with a `@ViewBuilder` init. Words, test IDs, actions, bools and icon names it's given are the function's parameters; other values (tokens, numbers, and a literal shown as Text, which SwiftUI reads as a localized key) are written into it, so uses that differ in those get a function each. A slot in a Row, a `for` or a List, a Modal below the component's root, or an `id:` on the use keeps the use written in place. A component that's a Modal is drawn where SwiftUI draws Modals, the screen's overlay.\n\n";

/// The view's own arguments, `view(on_enter: …, every_second: …) { … }`: (name, what it does).
pub const HOOKS: &[(&str, &str)] = &[
    ("on_enter", "The screen comes to the top of the navigation stack: pushed, uncovered by a pop, or the first screen at launch. Not the app coming back to the foreground. Load what it shows here."),
    ("on_exit", "It leaves the top: popped, or covered by another screen."),
    ("on_start", "It shows: on top with the app in the foreground (Android ON_START; iOS the scene out of the background). After on_enter, and each time the app comes back."),
    ("on_stop", "It stops showing: covered, popped, or the app in the background."),
    ("on_resume", "Showing and interactive (Android ON_RESUME; iOS the scene active); also after the shade, a permission dialog or a link. Rarely what a screen means."),
    ("on_pause", "No longer interactive (the shade, a dialog, a link), or on its way to on_stop."),
    ("every_second", "Each second between on_start and on_stop, the first at the start."),
    ("on_back", "Back (the button, the gesture) calls it instead of leaving the screen."),
];

/// docs/reference/elements.md.
pub fn markdown(vocabulary: &[Vocabulary]) -> String {
    let mut out = String::from(
        "<!-- Generated from the checker (crates/twinui-dsl/src/reference.rs); TWINUI_BLESS=1 cargo test -p twinui-dsl --test reference rewrites it. -->\n\n# The view language\n\n",
    );
    out.push_str("Every element, and every attribute it takes. Lengths take a number or a theme.toml `[spacing]`/`[radius]` token, colors a `[colors]` role. Any element takes `id:`, and `look:` (a theme.toml `[look.name]`, or several, `look: [tile, warning]`: attributes it gets unless it gives them, a later look's over an earlier's); theme.toml's `[defaults.Element]` gives every element of a kind what it doesn't say.\n\n");
    out.push_str(&theme_section());
    out.push_str(EXPRESSIONS);
    out.push_str(CONTROL);
    out.push_str(COMPONENTS);
    out.push_str("## The view's arguments\n\n`view(on_enter: load, every_second: tick) { … }`: each takes a `fn(&mut self)` action. Per screen they come in order and in pairs (enter, start, resume … pause, stop, exit); rotation calls none. `on_appear` and `on_leave` are gone: the checker says which to use.\n\n| argument | when |\n|---|---|\n");
    for (name, what) in HOOKS {
        out.push_str(&format!("| `{name}` | {what} |\n"));
    }
    out.push('\n');
    for (element, what, first) in ELEMENTS.iter().filter(|(e, _, _)| *e != "header") {
        let Some((_, attributes)) = vocabulary.iter().find(|(e, _)| e == element) else { continue };
        out.push_str(&format!("## {element}\n\n{what}\n\n"));
        if !first.is_empty() {
            out.push_str(&format!("First, unnamed: {first}.\n\n"));
        }
        out.push_str("| attribute | takes | |\n|---|---|---|\n");
        for (attribute, kind) in attributes.iter().filter(|(a, _)| a != "id") {
            out.push_str(&format!("| `{attribute}` | {} | {} |\n", takes(element, attribute, kind).replace('|', "\\|"), doc(element, attribute)));
        }
        if *element == "List" {
            if let Some((_, header)) = vocabulary.iter().find(|(e, _)| e == "header") {
                for (attribute, kind) in header {
                    out.push_str(&format!("| `header({attribute})` | {} | {} |\n", takes("header", attribute, kind).replace('|', "\\|"), doc("header", attribute)));
                }
            }
        }
        out.push('\n');
    }
    out
}

/// crates/twinui/src/view.rs: a unit struct per element and a constant per attribute, so an
/// editor hovering a `view { … }` shows these words (the macro emits a use of each, spanned
/// where it's written).
pub fn rust(vocabulary: &[Vocabulary]) -> String {
    let mut out = String::from(
        "//! The `view { … }` language's elements and attributes, for the editor: `screen!` refers to\n//! these where each is written, so hovering `Card` or `radius:` shows its docs and go to\n//! definition lands here. Generated from the checker (twinui-dsl's reference.rs); not code to\n//! call. TWINUI_BLESS=1 cargo test -p twinui-dsl --test reference rewrites it.\n\n#![allow(non_upper_case_globals, non_camel_case_types)]\n\n/// An attribute of an element (only its docs matter).\npub struct Attribute;\n",
    );
    for (element, what, first) in ELEMENTS {
        let Some((_, attributes)) = vocabulary.iter().find(|(e, _)| e == element) else { continue };
        out.push_str(&format!("\n/// {what}\n"));
        if !first.is_empty() {
            out.push_str(&format!("///\n/// First, unnamed: {first}.\n"));
        }
        out.push_str(&format!("///\n/// Attributes: {}.\npub struct {element};\n\nimpl {element} {{\n", attributes.iter().map(|(a, _)| format!("`{a}`")).collect::<Vec<_>>().join(", ")));
        for (attribute, kind) in attributes {
            out.push_str(&format!("    /// {}\n    ///\n    /// Takes {}.\n    pub const {attribute}: Attribute = Attribute;\n", doc(element, attribute), takes(element, attribute, kind)));
        }
        out.push_str("}\n");
    }
    out
}
