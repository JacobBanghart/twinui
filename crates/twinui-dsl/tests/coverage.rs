//! examples/gallery uses every element, every attribute and every keyword value the checker
//! accepts. Building it (Gradle on Linux, xcodebuild on a Mac) is then what compiles each
//! construct the Kotlin and Swift emitters can write; the substring tests in emit.rs only say
//! the text is there.
//!
//! A new attribute in the table (attributes.rs) fails here until the gallery uses it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use twinui_dsl::attributes::Takes;

/// What the table says the gallery has to show: each element's own attributes, each with its
/// keywords, and the rows several elements share. The emitters write a shared attribute once (the
/// box model), so the gallery has it on one element of its row, and each element with some shared
/// attribute beside `id`, which is what compiles that element's place for the chain.
struct Accepted {
    /// Element → its own attributes, and keyword attribute → its values.
    own: BTreeMap<String, (BTreeSet<String>, BTreeMap<String, Vec<String>>)>,
    /// (name, its elements, its keywords).
    shared: Vec<(&'static str, Vec<&'static str>, Vec<&'static str>)>,
}

fn accepted() -> Accepted {
    let mut own = BTreeMap::new();
    let mut shared = Vec::new();
    for element in twinui_dsl::ELEMENTS {
        let (mut attributes, mut keywords) = (BTreeSet::new(), BTreeMap::new());
        for attribute in twinui_dsl::attributes::of(element).filter(|a| a.elements.len() == 1 && a.elements != twinui_dsl::attributes::EVERY) {
            attributes.insert(attribute.name.to_string());
            if let Takes::Keyword(values) | Takes::ChosenKeyword(values) = attribute.takes {
                keywords.insert(attribute.name.to_string(), values.iter().map(|v| v.to_string()).collect());
            }
        }
        own.insert(element.to_string(), (attributes, keywords));
    }
    for attribute in twinui_dsl::attributes::ATTRIBUTES.iter().filter(|a| a.elements.len() > 1) {
        let values = match attribute.takes {
            Takes::Keyword(values) | Takes::ChosenKeyword(values) => values.to_vec(),
            _ => Vec::new(),
        };
        shared.push((attribute.name, attribute.elements.to_vec(), values));
    }
    Accepted { own, shared }
}

/// Every `Element(name: value, …)` in the gallery's sources: element → name → the values given.
fn used() -> BTreeMap<String, BTreeMap<String, BTreeSet<String>>> {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/gallery/src");
    let mut out: BTreeMap<String, BTreeMap<String, BTreeSet<String>>> = BTreeMap::new();
    for entry in std::fs::read_dir(&src).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        let bytes = text.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            // An identifier starting with a capital, right before `(`, not after `.` or `::`.
            if bytes[i].is_ascii_uppercase() && (i == 0 || !(bytes[i - 1].is_ascii_alphanumeric() || bytes[i - 1] == b'_' || bytes[i - 1] == b'.' || bytes[i - 1] == b':')) {
                let mut j = i;
                while j < bytes.len() && (bytes[j].is_ascii_alphanumeric() || bytes[j] == b'_') {
                    j += 1;
                }
                if bytes.get(j) == Some(&b'(') {
                    let element = text[i..j].to_string();
                    let names = out.entry(element).or_default();
                    // The arguments at depth one: `name: value`.
                    let (mut depth, mut k, mut arg_start) = (1, j + 1, j + 1);
                    while k < bytes.len() && depth > 0 {
                        match bytes[k] {
                            b'(' | b'[' => depth += 1,
                            b')' | b']' => depth -= 1,
                            b'"' => {
                                k += 1;
                                while k < bytes.len() && bytes[k] != b'"' {
                                    k += 1;
                                }
                            }
                            _ => {}
                        }
                        if (depth == 1 && bytes[k] == b',') || depth == 0 {
                            let arg = text[arg_start..k].trim();
                            if let Some((name, value)) = arg.split_once(':') {
                                let name = name.trim();
                                if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') && !value.starts_with(':') {
                                    names.entry(name.to_string()).or_default().insert(value.trim().to_string());
                                }
                            }
                            arg_start = k + 1;
                        }
                        k += 1;
                    }
                } else if text[j..].trim_start().starts_with('{') && twinui_dsl::ELEMENTS.contains(&&text[i..j]) {
                    // An element with children and no arguments: `Tabs { … }`.
                    out.entry(text[i..j].to_string()).or_default();
                }
                i = j;
            } else {
                i += 1;
            }
        }
    }
    out
}

#[test]
fn the_gallery_uses_every_element_attribute_and_keyword() {
    let accepted = accepted();
    assert!(accepted.own.len() >= 19 && accepted.own["Image"].0.contains("asset"), "the table wasn't read right");
    let used = used();
    let mut missing = Vec::new();
    for (element, (attributes, keywords)) in &accepted.own {
        let Some(uses) = used.get(element) else {
            missing.push(format!("{element} (not used at all)"));
            continue;
        };
        for attribute in attributes {
            if !uses.contains_key(attribute) {
                missing.push(format!("{element}({attribute}: …)"));
            }
        }
        for (attribute, values) in keywords {
            for value in values {
                if !uses.get(attribute).is_some_and(|v| v.contains(value)) {
                    missing.push(format!("{element}({attribute}: {value})"));
                }
            }
        }
    }
    let given = |element: &str, attribute: &str| used.get(element).and_then(|uses| uses.get(attribute));
    for (attribute, elements, values) in &accepted.shared {
        if !elements.iter().any(|e| given(e, attribute).is_some()) {
            missing.push(format!("{attribute}: … on one of {}", elements.join(", ")));
        }
        for value in values {
            if !elements.iter().any(|e| given(e, attribute).is_some_and(|v| v.contains(*value))) {
                missing.push(format!("{attribute}: {value} on one of {}", elements.join(", ")));
            }
        }
    }
    for element in accepted.own.keys() {
        let chain = accepted.shared.iter().any(|(attribute, elements, _)| elements.contains(&element.as_str()) && given(element, attribute).is_some());
        if !chain && accepted.shared.iter().any(|(_, elements, _)| elements.contains(&element.as_str())) {
            missing.push(format!("{element} with a shared attribute (margin…)"));
        }
    }
    assert!(
        missing.is_empty(),
        "examples/gallery doesn't use these, so no build compiles what the emitters write for them; add each to examples/gallery/src/lib.rs:\n  {}",
        missing.join("\n  ")
    );
}

/// The view's own arguments (the lifecycle hooks, `every_second`, `on_back`) are emitted per
/// screen, not per element: the gallery's `view(…)`s have to name each of `Hooks::NAMES` too.
#[test]
fn the_gallery_uses_every_view_hook() {
    let source = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/check.rs")).unwrap();
    let names = source.split_once("pub const NAMES: [&str; ").and_then(|(_, rest)| rest.split_once("= [")).and_then(|(_, rest)| rest.split_once(']')).expect("Hooks::NAMES in check.rs").0;
    let names: Vec<&str> = names.split(',').map(|n| n.trim().trim_matches('"')).filter(|n| !n.is_empty()).collect();
    assert!(names.contains(&"on_enter"), "Hooks::NAMES wasn't read right: {names:?}");
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/gallery/src");
    let mut given = BTreeSet::new();
    for entry in std::fs::read_dir(&src).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for (_, rest) in text.match_indices("view(").map(|(at, _)| text.split_at(at + 5)) {
            let args = rest.split(')').next().unwrap_or_default();
            given.extend(args.split(',').filter_map(|a| a.split_once(':')).map(|(n, _)| n.trim().to_string()));
        }
    }
    let missing: Vec<_> = names.iter().filter(|n| !given.contains(**n)).collect();
    assert!(missing.is_empty(), "examples/gallery's views don't use these hooks: {missing:?}");
}

/// What the attribute scan can't see: theme.toml's `[defaults.X]`, `[look.name]` (merged into an
/// element before its attributes are read), its palette, roles and platform section (each
/// changes what Tokens.kt and Tokens.swift hold) and Rust expressions (a kind of value, not an
/// attribute). The gallery has to use each, and each place an expression goes has to show in
/// its generated Compose (tests/examples.rs keeps those goldens current), so the gallery's build
/// compiles the code each emits.
#[test]
fn the_gallery_uses_looks_defaults_and_every_place_an_expression_goes() {
    let gallery = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/gallery");
    let theme = std::fs::read_to_string(gallery.join("theme.toml")).unwrap();
    let source = std::fs::read_to_string(gallery.join("src/lib.rs")).unwrap();
    let mut missing = Vec::new();
    for (what, ok) in [
        ("a [defaults.Element] in theme.toml", theme.contains("\n[defaults.")),
        ("a [look.name] in theme.toml", theme.contains("\n[look.")),
        ("`look:` on an element", source.contains("look: ")),
        ("several looks, `look: [a, b]`", source.contains("look: [")),
        ("a [palette] in theme.toml", theme.contains("\n[palette]")),
        ("a role naming the palette with an alpha (\"black@40%\")", theme.contains("@")),
        ("a role's content color, `on = \"role\"`", theme.contains("on = \"")),
        ("a look naming the palette", theme.split("\n[look.").skip(1).any(|look| look.lines().any(|l| l.contains('.') && l.contains('"')))),
        ("a text style's `max_scale` (Compose's capped style)", theme.contains("max_scale")),
        ("a core role (`primary`: Material's color scheme, iOS's tint)", theme.contains("\nprimary =")),
        ("a core type role (`label`: Material's typography)", theme.contains("\nlabel =")),
        ("[platform] dynamic_color", theme.contains("\n[platform]")),
        ("the `card` look on a Row", source.contains("Row(look: card")),
        ("the `card` look on a leaf", source.contains("Text(\"A Text in it\", look: card")),
        ("a childless Box", source.contains("Box(frame: 8")),
        ("a shared attribute at a component's use", source.contains("Caption(words: \"Shared attributes at a component's use\", margin_top:")),
        ("a Spacer in a Box", source.contains("Box { Spacer() }")),
        ("a Spacer in a Flow", source.contains("Text(\"A fixed width\") Spacer() }")),
        ("two fields with `on_change:` on one binding", source.matches("on_change: reformat").count() >= 2),
        ("a control character in a literal", source.contains("Text(\"A\\rcarriage")),
        ("comment text in a split piece's id", source.contains("id: \"gallery/*a*/comment\"")),
        ("a row named like the generated code's local", source.contains("for store in words")),
        ("a row named like a keyword", source.contains("for object, when in tiles")),
        ("a raw identifier", source.contains("Text(r#type)")),
        ("names UniFFI re-cases", source.contains("pub struct FAQ") && source.contains("pub struct URLItem")),
        ("a Modal under an `if`", source.contains("id: \"gallery-modal-in-if\"")),
    ] {
        if !ok {
            missing.push(what.to_string());
        }
    }
    let goldens = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/examples/gallery");
    let kotlin: Vec<String> = std::fs::read_dir(&goldens)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "kt") && !p.ends_with("Tokens.kt"))
        .map(|p| std::fs::read_to_string(p).unwrap())
        .collect();
    let lists: Vec<&String> = kotlin.iter().filter(|k| k.contains("LazyColumn(")).collect();
    // `prefix` then a row item's (not the store's) `.expr…`: a row expression's value, a field of
    // its list's row record.
    let row = |k: &String, prefix: &str| {
        k.match_indices(prefix).any(|(at, _)| {
            let rest = &k[at + prefix.len()..];
            let item: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
            !item.is_empty() && item != "store" && rest[item.len()..].starts_with(".expr")
        })
    };
    // (where, whether it's there)
    let places: Vec<(&str, bool)> = vec![
        ("`if` on the state", kotlin.iter().any(|k| k.contains("if (store.expr"))),
        ("Text of the state", kotlin.iter().any(|k| k.contains("text = store.expr"))),
        ("`id:` of the state", kotlin.iter().any(|k| k.contains("testTag(store.expr"))),
        ("`enabled:`", kotlin.iter().any(|k| k.contains("clickable(enabled = store.expr"))),
        ("`dimmed:`", kotlin.iter().any(|k| k.contains("alpha(if (store.expr"))),
        ("`if` in a for row", kotlin.iter().any(|k| row(k, "if ("))),
        ("Text in a for row", kotlin.iter().any(|k| row(k, "text = "))),
        ("a t() of a row, in a for row", kotlin.iter().any(|k| k.contains("text = tile.tGalleryRow,"))),
        ("`id:` in a for row", kotlin.iter().any(|k| row(k, ".testTag("))),
        ("a String list's row record", kotlin.iter().any(|k| k.contains("text = word.value"))),
        ("`if` in a List row", lists.iter().any(|k| row(k, "if ("))),
        ("Text in a List row", lists.iter().any(|k| row(k, "text = "))),
        ("`id:` in a List row", lists.iter().any(|k| row(k, ".testTag("))),
        ("a gap chosen by the state", kotlin.iter().any(|k| k.contains("spacedBy((if ("))),
        ("a gap from an expression", kotlin.iter().any(|k| k.contains("spacedBy(store.expr"))),
        ("a radius chosen by the state", kotlin.iter().any(|k| k.contains("RoundedCornerShape((if ("))),
        ("a radius from an expression", kotlin.iter().any(|k| k.contains("RoundedCornerShape(store.expr"))),
        ("a color chosen by the state", kotlin.iter().any(|k| k.contains(") Tokens.") && k.contains("(if (store."))),
        ("a color chosen in a row", kotlin.iter().any(|k| row(k, "(if ("))),
        ("a length chosen by the state", kotlin.iter().any(|k| k.contains(".dp else "))),
        ("an alpha chosen by the state", kotlin.iter().any(|k| k.contains("f else ") && k.contains(".alpha((if ("))),
        ("a weight chosen by the state", kotlin.iter().any(|k| k.contains("else FontWeight."))),
        ("an Icon chosen by the state", kotlin.iter().any(|k| k.contains("else Icons."))),
        ("a length from an expression", kotlin.iter().any(|k| k.contains(".width(store.expr"))),
        ("Progress of an expression", kotlin.iter().any(|k| k.contains("fillMaxWidth(store.expr"))),
    ];
    for (place, found) in places {
        if !found {
            missing.push(format!("an expression in {place}"));
        }
    }
    // A Modal's `shown:`: a Dialog right after an `if (store.expr…) {`.
    let modal = kotlin.iter().any(|k| k.split("if (store.expr").skip(1).any(|rest| rest.split_once('\n').is_some_and(|(_, next)| next.trim_start().starts_with("Dialog("))));
    if !modal {
        missing.push("an expression in Modal `shown:`".to_string());
    }
    assert!(missing.is_empty(), "examples/gallery doesn't use these; add each to examples/gallery:\n  {}", missing.join("\n  "));
}

/// Components with children: the gallery has one with `children`, a named slot filled and one
/// left out, a use in a `for` row, and one that's a Modal; and each is a function of its own in
/// the generated Compose and SwiftUI, so the gallery's build compiles what they're emitted as.
#[test]
fn the_gallery_uses_components_with_children() {
    let gallery = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/gallery");
    let source = std::fs::read_to_string(gallery.join("src/lib.rs")).unwrap() + &std::fs::read_to_string(gallery.join("src/components.rs")).unwrap();
    let goldens = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/examples/gallery");
    let kotlin = std::fs::read_to_string(goldens.join("GalleryScreen.kt")).unwrap();
    let swift = std::fs::read_to_string(goldens.join("GalleryScreen.swift")).unwrap();
    let mut missing = Vec::new();
    for (what, ok) in [
        ("`children` in a component's body", source.contains(" children }") || source.contains(" children\n")),
        ("a named slot, optional (`aside?`)", source.contains("aside?)")),
        ("a named slot filled at a use (`aside { … }`)", source.contains("aside { ")),
        ("a component with children in a `for` row", kotlin.split("forEachIndexed { index, word ->\n").skip(1).any(|after| after.trim_start().starts_with("GalleryPanel"))),
        ("a Compose function with a content lambda", kotlin.contains("content: @Composable ColumnScope.() -> Unit,")),
        ("a Compose function passed an icon", kotlin.contains("symbol: androidx.compose.ui.graphics.vector.ImageVector,")),
        ("a String row's item passed to a component, its list shown as records", kotlin.contains("heading = word.value,")),
        ("a SwiftUI View generic over two slots", swift.contains("<AsideContent: View, Content: View>: View {")),
        ("a Modal-rooted component in SwiftUI's overlay", swift[swift.find(".overlay {").unwrap_or(0)..].contains("GallerySheet(")),
        ("uses on different fills, each a function", kotlin.contains("fun ColumnScope.GalleryPlain2(")),
    ] {
        if !ok {
            missing.push(what);
        }
    }
    assert!(missing.is_empty(), "examples/gallery doesn't use these: {missing:?}");
}


/// The gallery's Scroll is a long run of small elements, none a 40-line piece, so Compose cuts it
/// into runs by weight (`lower::PART_BUDGET`): the gallery's build compiles them.
#[test]
fn the_gallery_is_cut_into_runs() {
    let goldens = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/examples/gallery");
    let kotlin = std::fs::read_to_string(goldens.join("GalleryScreen.kt")).unwrap();
    let screen = kotlin.split("fun GalleryScreen(").nth(1).unwrap().split("\n}\n").next().unwrap();
    let runs = screen.lines().filter(|l| l.trim().starts_with("GalleryPart") && l.trim().ends_with("(store)")).count();
    assert!(runs >= 3, "examples/gallery's Scroll isn't cut into runs any more: make it longer than lower::PART_BUDGET");
}
