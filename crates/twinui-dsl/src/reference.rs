//! The view language's reference: what each element is. Its attributes, what they take and what
//! they do come from the attribute table ([`crate::attributes`]). Two files are generated from it (tests/reference.rs keeps them current):
//! docs/reference/elements.md, and `twinui::view`, the rustdoc items the editor shows when
//! hovering an element or attribute in a `view { … }`.

use crate::check::Vocabulary;

/// (element, what it is, what comes first in its parentheses: "" for nothing)
pub const ELEMENTS: &[(&str, &str, &str)] = &[
    ("Column", "Children top to bottom (SwiftUI `VStack`, Compose `Column`).", ""),
    ("Row", "Children side by side, centered vertically (SwiftUI `HStack`, Compose `Row`).", ""),
    ("Box", "Children layered on each other, each at its natural size (SwiftUI `ZStack`, Compose `Box`). Without children, a shape: a dot, a knob.", ""),
    ("Flow", "Children in rows that wrap (chips), each at its natural size.", ""),
    ("Scroll", "A vertically scrolling column.", ""),
    ("Card", "`Column(look: card, …)`: a rounded column on the theme's surface, edged unless it names its own fill, filling across, flush, 16 inside. The `card` look goes on anything: `Row(look: card)`, `Text(look: card)`. `[look.card]` in theme.toml adds to it.", ""),
    ("Modal", "The app's own dialog: its children over a dimmed screen while `shown:` is true.", ""),
    ("Text", "Words: a literal, `t(\"ns:key\", name: value…)`, a binding (String, Option<String>, i32, f64), or a Rust expression (`format!(…)`, `name.len()`). Or, with a block instead, its words in runs: `Text(style: body) { Span(\"Call \") Span(name, weight: bold, color: accent) }`, with `for` and `if` around Spans, one paragraph that wraps and is read as one.", "the text"),
    ("Span", "A run of a Text's words with a look of its own (color, highlight, weight, italic, struck through), only in a Text's block: `Text { for part in parts { if part.blank { Span(part.text, background: highlight, weight: bold) } else { Span(part.text) } } }`. Compose's AnnotatedString span, SwiftUI's Texts joined.", "the words"),
    ("TextField", "An input editing a String field (the platform's outlined field, or the app's look with `style:`/`background:` or theme.toml's [defaults.TextField]).", "the String field it edits"),
    ("Button", "The platform's button.", "the title"),
    ("Toggle", "A switch bound to a bool field.", "the title"),
    ("Picker", "One of several options, from a menu (Material's exposed dropdown, SwiftUI's `.menu` Picker), bound to the index of the one chosen: `Picker(\"Size\", bind: size, options: [\"Small\", \"Medium\", \"Large\"])`.", "the title"),
    ("Segmented", "One of a few options, from a row of segments (Material's SegmentedButton, SwiftUI's `.segmented` Picker), bound to the index of the one chosen: `Segmented(bind: unit, options: [\"°C\", \"°F\"], label: \"Units\")`.", ""),
    ("Slider", "A number dragged along a track (Material's and SwiftUI's Slider), any value between `min:` and `max:` or in `step:`s: `Slider(bind: volume, max: 10, step: 1, label: \"Volume\")`.", ""),
    ("DatePicker", "A day, a time of day, or both, by the bound field's type (SwiftUI's compact DatePicker; on Android a field that opens Material's DatePicker and TimePicker dialogs): `DatePicker(\"Birthday\", bind: birthday)`, `DatePicker(\"Remind me\", bind: remind_at, zone: local)`. A `twinui::Date` and a `twinui::Time` are in no time zone; a moment, an `i64` of ms since the Unix epoch, is shown in `zone:`.", "the title"),
    ("List", "A lazy list of rows over a Vec field; `|item, index|` names the row; an optional `header(spacing) { … }` scrolls with it.", "the Vec field"),
    ("Canvas", "A wgpu surface drawing a WGSL shader.", ""),
    ("Image", "A picture from the crate's assets/ (`asset:`), or from the web (`url:`, with a `placeholder:` while it loads and a `failure:` if it doesn't).", ""),
    ("Photo", "A picture from a file named by a String (a photo the user took).", "the String holding the path or file:// URI"),
    ("Icon", "An SF Symbols name (Android shows the mapped Material icon), names chosen by the state (`if open { \"chevron.up\" } else { \"chevron.down\" }`), or a String binding.", "the symbol's name"),
    ("Progress", "A bar filled to an f64 (0 to 1).", "an f64 field or method, or an expression"),
    ("Spacer", "With `size:`, a fixed gap (height in a column, width in a row); without, the free space.", ""),
    ("Divider", "A hairline rule across a column (down a row).", ""),
    ("Native", "The app's own @Composable and SwiftUI View (in its crate's android/kotlin/ and ios/), for what no element does. Each named argument is passed by name: a field, `&self` method, row item or `item.field` as its value; `bind(field)` as a value and its setter (Compose `name` + `onNameChange`, SwiftUI `@Binding`); an action as a callback; a string or a number. `twinui generate` prints the signature it calls when the app hasn't written it.", "the view's name, a string"),
    ("Tabs", "A tab bar: a screen's whole view, `view { Tabs { Tab(…) … } }`. Each Tab is the root of a stack of its own (Material's NavigationBar, SwiftUI's TabView). Pushing goes onto the chosen tab's stack; a tap on the chosen tab pops it to its root; on Android back leaves a tab's stack, then goes to the first tab. A tab switched away from is covered: its top screen exits, and enters again when it's chosen. The screen's `ROUTE` names each tab's screen: push or reset it to show the tabs.", ""),
    ("Tab", "One tab of `Tabs`: the screen at the root of its stack (a screen of the crate without route parameters), and its item in the tab bar. UI tests find the item by its title: iOS's tab bar has no IDs for its items.", "the screen, by its name"),
    ("header", "A List's header: `header(gap: …) { … }` before its row, scrolling with the rows, laid out as a column.", ""),
];

/// What an attribute takes, for the reference.
fn takes(checker: &Option<String>) -> String {
    checker.clone().unwrap_or_else(|| "a value".to_string())
}

fn doc(element: &str, attribute: &str) -> &'static str {
    crate::attributes::of(element).find(|a| a.name == attribute).map_or("", |a| a.doc)
}

/// Attributes with no words: should be empty.
pub fn undocumented(vocabulary: &[Vocabulary]) -> Vec<String> {
    let mut undocumented = Vec::new();
    for (element, attributes) in vocabulary {
        for (attribute, _) in attributes {
            if doc(element, attribute).is_empty() {
                undocumented.push(format!("{element}.{attribute}"));
            }
        }
    }
    undocumented
}

/// The reference's words on Rust expressions in a view.
const EXPRESSIONS: &str = "## Expressions\n\nWhere an element reads a bool (`if`, `shown:`, `enabled:`, `dimmed:`), words (Text, `id:`) or a number (`progress:`, Progress, sizes and widths), the view may write a Rust expression instead of a name: `if !notes.is_empty()`, `Text(format!(\"{}/{}\", done, total))`, `Progress(done as f64 / total as f64)`, and in a row `if task.pinned && !task.done`. The macro makes each a method of the state (`expr_notes_is_empty`), so rustc checks it where it's written, and the native screen reads its value like a field's, again whenever an action changes it.\n\n- One expression: no closures (`|s| …`), blocks or statements. An `if`/`else` or `match` between expressions is one. Logic that needs more goes in a `fn` on the impl, called as `self.method()`.\n- Name the state's fields bare (`notes`: a Copy field by value, any other by reference), its methods as `self.method()`; call functions by name (`tr(…)`), and give anything else from outside the screen its path (`crate::x`).\n- Text shows a String, &str, char, number, or an Option of one (None shows nothing). Rust writes every number a view shows, a bound field's too: `1.0` shows `1` on both platforms.\n- A row expression reads the row's item or index. The list is then shown as one generated record per row (`BoardTasksRow`: the item's fields and each expression's value), so a row's values arrive together. `if`, Text and `id:` take one in `for` and List rows; other attributes take expressions of the state.\n- A panic in an expression (or any of the screen's code) logs the screen, the expression and its view line (logcat, or stderr on iOS), then the app crashes, in debug and release builds alike.\n\n## Values chosen by the state\n\nAn attribute that takes a color, a number or a keyword (`weight:`), and Icon's symbol, can choose between its values: `background: if overdue { error } else { accent }`, `border_width: if chosen { 2 } else { 1 }`, `Icon(if open { \"chevron.up\" } else { \"chevron.down\" })`, with any number of `else if`s. The test is anything an `if` takes, a row's too (`if !filter.selected { clear } else if filter.flagged { warning } else { primary }`); each branch is checked as the attribute's own value. The native code picks the value, so the element stays the same element (a field keeps its focus).\n\n## Translations\n\nWhere an element takes words, `t(\"ns:key\")` shows the message `key` of the catalog's namespace `ns` (twinui.toml `[i18n]`) in the app's language. Arguments fill its `{{placeholders}}`: `t(\"common:nItems\", count: items.len())`, `t(\"notes:deleteModal.message\", title: note.title)`. Each is a field, a getter, `item.field`, a literal, or a Rust expression; `count` picks the plural form and `context` the variant. With arguments it's a method of the state (`t_common_n_items`), like an expression. The compiler checks that the key is in the catalog's source language, that the arguments are its placeholders (less the `defaults`), and that a plural gets `count`. In Rust, `twinui::t!(\"ns:key\", name = value)` is the same, checked the same way.\n\n";

/// The reference's theme.toml section: its sections, and the roles twinui knows.
fn theme_section() -> String {
    let mut out = String::from("## The theme\n\nAn app's theme.toml, next to its Cargo.toml: `[spacing]` and `[radius]` (lengths), `[palette]` (raw colors: `white = \"#FFFFFF\"`, `indigo = { 700 = \"#4A55B8\" }`), `[colors]` (roles: a palette name, one at an alpha, `\"white@40%\"`, or a hex; once or `{ light, dark }`; `on = \"role\"` names the color of content on it), `[text]` (`{ size, line, weight, tracking, font_padding, max_scale }`), `[defaults.Element]`, `[look.name]`, and `[platform] dynamic_color` (Android's wallpaper colors under the theme's; on only for a theme without colors).\n\nViews name roles, never the palette: a palette name in a view is an error that names the roles of that color. Looks and defaults may name the palette. Text styles scale with the user's text size on both platforms (iOS: Dynamic Type, relative to the UIKit style nearest the size), at most `max_scale` times.\n\nThe color roles twinui knows. Its elements read them where the view says nothing, and they become Material's color scheme (so its Button, Switch, fields and dialogs wear them) and iOS's tint:\n\n| role | read by | Material |\n|---|---|---|\n");
    for (role, what, material) in crate::theme::COLOR_ROLES {
        out.push_str(&format!("| `{role}` | {what} | {} |\n", material.join(", ")));
    }
    // Each list as the checker has it (theme::PLATFORM_TEXT_STYLES).
    let listed = |styles: Vec<&str>| {
        let styles: Vec<String> = styles.iter().map(|s| format!("`{s}`")).collect();
        match styles.split_last() {
            Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
            _ => styles.concat(),
        }
    };
    let platform = |role: &str| crate::theme::PLATFORM_TEXT_STYLES.iter().any(|(style, _, _)| *style == role);
    let roles = crate::theme::TEXT_ROLES.iter().map(|(role, _, _)| *role);
    out.push_str(&format!(
        "\nThe type roles: `style: title` and the rest name the app's style of that name, from theme.toml's `[text]`, and they become Material's typography. Without the app's style, {} are the platform's; {} are an error until theme.toml's `[text]` has them. A view names any other style the app's `[text]` has the same way.\n\n| style | for | Material | without the app's style |\n|---|---|---|---|\n",
        listed(roles.clone().filter(|r| platform(r)).collect()),
        listed(roles.filter(|r| !platform(r)).collect()),
    ));
    for (role, what, material) in crate::theme::TEXT_ROLES {
        let platform = match crate::theme::PLATFORM_TEXT_STYLES.iter().find(|(style, _, _)| style == role) {
            Some((_, swiftui, compose)) => format!("SwiftUI's {swiftui}, Material's {compose}"),
            None => "an error: add it to theme.toml's `[text]`".to_string(),
        };
        out.push_str(&format!("| `{role}` | {what} | {} | {platform} |\n", material.join(", ")));
    }
    out.push('\n');
    out
}

/// The reference's words on `if` and `for`.
const CONTROL: &str = "## `if` and `for`\n\nA Modal in an `if` shows while the `if` is true and its `shown:` is. A Modal can't be in a `for` or a List row: it's over the whole screen, so it goes outside the list, and an action of the row chooses what it shows. `id:` on a `for` goes on what it writes for each row. A row's item and index can be named anything: what's taken in Kotlin or Swift is written around.\n\n- `if cond { … } else { … }`: `cond` is a bool field or `&self -> bool` method, `!` to negate, `field == \"value\"` on a String field, a row's `item.field`, or a Rust expression. SwiftUI `if`, Compose `if`.\n- `for item in items { … }` (or `for item, index in items`): the children once per item of a `Vec<String>` or `Vec` of records field, laid out by the parent; not lazy (a long list is a List). `for item, index in items, reorder: moved { … }`: long-press a row and drag it; `fn moved(&mut self, from: u32, to: u32)` gets where it went. SwiftUI `ForEach`, Compose `forEach`.\n\n";

/// The reference's words on components.
const COMPONENTS: &str = "## Components\n\n`component Name(param, …) { … }`, between a screen's impl and its view, is a piece of view used as `Name(param: value, …)`: its body with each parameter replaced by the value given. A parameter written `param?` may be left out; the attributes it's given in the body are then left out too. Components every screen in a crate uses go in `twinui::components! { … }` in its `src/components.rs`, which must be a module of the crate (`mod components;` in src/lib.rs).\n\nA component takes children where its body says `children`: `component Section(heading) { Card { Text(heading) children } }`, used as `Section(heading: t(\"settings:account\")) { … }`. The children are the screen's: its fields, actions, expressions and the rows around the use. A parameter written alone as an element is a named slot, filled at the use by a block of that name among the children (`Dialog(…) { top { Icon(…) } Button(…) }`); `children?` or `top?` makes a slot optional. Children for a component without a slot, a slot left empty, an unknown slot or one given twice are errors.\n\nThe shared attributes (the box model's, and `id`, `look`, `action`, `label`, `enabled`, `dimmed`, `opacity`, `gap`, `align`, `justify`) are reserved: a parameter can't be named like one, and one given at a use goes on the component's root, over what its body says, on each branch of an `if` at the root: `Detail(value: x, margin_top: md, action: open)`.\n\nA use of a component with children is generated as a function of its own: a `@Composable` taking `content: @Composable ColumnScope.() -> Unit` (the slot's scope), and a SwiftUI View generic over `Content: View` with a `@ViewBuilder` init. Words, test IDs, actions, bools and icon names it's given are the function's parameters; other values (tokens, numbers, and a literal shown as Text, which SwiftUI reads as a localized key) are written into it, so uses that differ in those get a function each. A slot in a `for` or a List, a Modal below the component's root, or a shared attribute at the use that reads a row keeps the use written in place. A component that's a Modal is drawn where SwiftUI draws Modals, the screen's overlay.\n\n";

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
    out.push_str("Every element, and every attribute it takes. Lengths take a number or a theme.toml `[spacing]`/`[radius]` token, colors a `[colors]` role. Any element takes `id:`, and `look:` (a theme.toml `[look.name]`, or several, `look: [tile, warning]`: attributes it gets unless it gives them, a later look's over an earlier's); theme.toml's `[defaults.Element]` gives every element of a kind what it doesn't say.\n\nEvery element has one box, written the same on each: from the outside in, `margin*`, the size (`frame:`, `width:`, `height:`, `min_width:`, `fill:`), `shadow:`, then the `background:` and `border:` clipped to one `radius:`, then `padding*`, then the content. The order is the box model's, not the order written. What the platform draws itself (Button, Toggle, Picker, Segmented, Slider, DatePicker) takes the size and margin parts, and a Spacer is only space; a Native view's attributes are its own, but for `id:`. Nothing fills unless it says `fill: true`: in a Column it's as wide as the column, in a Row it takes a share of what's free. What has no size of its own (TextField, Canvas, Progress, Toggle, the inputs, Flow, Scroll, List, Divider) takes the space anyway, and so does what's centered along its own width (`Row(justify: center)`, `Text(align: center)`); `fill: false` says otherwise. A screen's root Column is the screen unless it says `fill: false`; a root of its natural size sits at the top and the start.\n\n");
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
            out.push_str(&format!("| `{attribute}` | {} | {} |\n", takes(kind).replace('|', "\\|"), doc(element, attribute)));
        }
        if *element == "List" {
            if let Some((_, header)) = vocabulary.iter().find(|(e, _)| e == "header") {
                for (attribute, kind) in header {
                    out.push_str(&format!("| `header({attribute})` | {} | {} |\n", takes(kind).replace('|', "\\|"), doc("header", attribute)));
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
            out.push_str(&format!("    /// {}\n    ///\n    /// Takes {}.\n    pub const {attribute}: Attribute = Attribute;\n", doc(element, attribute), takes(kind)));
        }
        out.push_str("}\n");
    }
    out
}
