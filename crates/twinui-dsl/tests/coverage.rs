//! examples/gallery uses every element, every attribute and every keyword value the checker
//! accepts. Building it (Gradle on Linux, xcodebuild on a Mac) is then what compiles each
//! construct the Kotlin and Swift emitters can write; the substring tests in emit.rs only say
//! the text is there.
//!
//! The checker has no table of its attributes: they're the `args.…(self, "name")` calls in each
//! element's arm of `Checker::element`, so this reads check.rs for them. A new attribute fails
//! here until the gallery uses it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// Element → (attributes, keyword attribute → its values), from check.rs.
fn accepted() -> BTreeMap<String, (BTreeSet<String>, BTreeMap<String, Vec<String>>)> {
    let source = std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/check.rs")).unwrap();
    let start = source.find("fn element(&mut self, node: &Node)").expect("Checker::element in check.rs");
    let end = start + source[start..].find("fn look(&mut self").expect("Checker::look after it");
    let body = &source[start..end];
    let mut out = BTreeMap::new();
    let mut arm: Option<String> = None;
    for line in body.lines() {
        // An element's arm: `            "Card" => {` (the element match, 12 spaces in).
        if let Some(rest) = line.strip_prefix("            \"") {
            if let Some((name, tail)) = rest.split_once('"') {
                if tail.trim() == "=> {" && name.chars().next().is_some_and(|c| c.is_ascii_uppercase()) {
                    arm = Some(name.to_string());
                    out.entry(name.to_string()).or_insert_with(|| (BTreeSet::from(["id".to_string()]), BTreeMap::new()));
                    continue;
                }
            }
        }
        let Some(element) = &arm else { continue };
        let (attributes, keywords) = out.get_mut(element).unwrap();
        if line.contains("self.look(&mut args)") {
            attributes.extend(["align".to_string(), "background".to_string()]);
            keywords.insert("align".into(), vec!["start".into(), "center".into()]);
        }
        let mut rest = line;
        while let Some(at) = rest.find("args.") {
            // `args.` itself, not `header_args.` (a List header's own arguments).
            let own = at == 0 || !rest.as_bytes()[at - 1].is_ascii_alphanumeric() && rest.as_bytes()[at - 1] != b'_';
            let call = &rest[at + 5..];
            rest = call;
            if !own {
                continue;
            }
            let Some(open) = call.find('(') else { continue };
            let method = &call[..open];
            let args = call[open + 1..].trim_start_matches("self, ");
            let Some(name) = args.strip_prefix('"').and_then(|a| a.split('"').next()) else { continue };
            // `args.positional(self, "the text")`: a description, not a name.
            if !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                continue;
            }
            attributes.insert(name.to_string());
            if method == "keyword" || method == "chosen_keyword" {
                let list = args.split_once("&[").map(|(_, l)| l.split(']').next().unwrap_or_default()).unwrap_or_default();
                let values = list.split(',').map(|v| v.trim().trim_matches('"').to_string()).filter(|v| !v.is_empty()).collect();
                keywords.insert(name.to_string(), values);
            }
        }
    }
    out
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
    assert!(accepted.len() >= 19 && accepted["Card"].0.contains("progress"), "check.rs wasn't read right: {accepted:?}");
    let used = used();
    let mut missing = Vec::new();
    for (element, (attributes, keywords)) in &accepted {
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
        ("`id:` in a for row", kotlin.iter().any(|k| row(k, ".testTag("))),
        ("a String list's row record", kotlin.iter().any(|k| k.contains("text = word.value"))),
        ("`if` in a List row", lists.iter().any(|k| row(k, "if ("))),
        ("Text in a List row", lists.iter().any(|k| row(k, "text = "))),
        ("`id:` in a List row", lists.iter().any(|k| row(k, ".testTag("))),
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
    ] {
        if !ok {
            missing.push(what);
        }
    }
    assert!(missing.is_empty(), "examples/gallery doesn't use these: {missing:?}");
}

