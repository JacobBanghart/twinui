//! The reference docs and `twinui::view` come from the attribute table: every attribute has
//! words, and the generated files are current.

use std::path::Path;

fn current(path: &Path, generated: &str) {
    if std::env::var_os("TWINUI_BLESS").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, generated).unwrap();
        return;
    }
    let written = std::fs::read_to_string(path).unwrap_or_default();
    assert!(written == generated, "{} is stale: TWINUI_BLESS=1 cargo test -p twinui-dsl --test reference", path.display());
}

#[test]
fn every_attribute_has_words() {
    let undocumented = twinui_dsl::reference::undocumented(&twinui_dsl::vocabulary());
    assert!(undocumented.is_empty(), "attributes with no words in attributes.rs: {undocumented:?}");
}

#[test]
fn generated_reference_is_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let vocabulary = twinui_dsl::vocabulary();
    current(&root.join("docs/reference/elements.md"), &twinui_dsl::reference::markdown(&vocabulary));
    current(&root.join("crates/twinui/src/view.rs"), &twinui_dsl::reference::rust(&vocabulary));
}

#[test]
fn every_view_argument_has_words() {
    let documented: Vec<&str> = twinui_dsl::reference::HOOKS.iter().map(|(name, _)| *name).collect();
    assert_eq!(documented, twinui_dsl::Hooks::NAMES, "reference.rs's HOOKS and check.rs's Hooks::NAMES differ");
}

/// The theme section's lists are the checker's: each type role elements.md says a view names
/// without the app's style checks with no theme, each it says needs theme.toml's `[text]` is an
/// error (listing the same platform styles) until the theme has it, and each `radius: name`
/// the reference writes is a token of the theme it names (`twinui new`'s), not a built-in.
#[test]
fn the_references_theme_lists_are_the_checkers() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let reference = std::fs::read_to_string(root.join("docs/reference/elements.md")).unwrap();
    let table = &reference[reference.find("| style | for | Material | without the app's style |").expect("the type roles' table")..];
    let rows: Vec<(String, bool)> = table
        .lines()
        .skip(2)
        .take_while(|l| l.starts_with("| `"))
        .map(|l| {
            let cells: Vec<&str> = l.split(" | ").collect();
            (cells[0].trim_start_matches("| ").trim_matches('`').to_string(), cells[3].starts_with("SwiftUI's"))
        })
        .collect();
    let roles: Vec<&str> = twinui_dsl::theme::TEXT_ROLES.iter().map(|(r, _, _)| *r).collect();
    assert_eq!(rows.iter().map(|(s, _)| s.as_str()).collect::<Vec<_>>(), roles, "elements.md's type roles");
    let platform: Vec<&str> = rows.iter().filter(|(_, p)| *p).map(|(s, _)| s.as_str()).collect();

    let dir = std::env::temp_dir().join(format!("twinui-reference-theme-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let check = |view: proc_macro2::TokenStream, theme: &str| {
        std::fs::write(dir.join("theme.toml"), theme).unwrap();
        twinui_dsl::parse_screen(quote::quote! { struct S { n: i32 } view { #view } }, Some(&dir))
            .map(drop)
            .map_err(|e| e.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"))
    };
    for (style, named) in &rows {
        let ident = syn::Ident::new(style, proc_macro2::Span::call_site());
        let result = check(quote::quote! { Text("x", style: #ident) }, "");
        if *named {
            assert!(result.is_ok(), "elements.md: `style: {style}` without the app's style; the checker: {result:?}");
        } else {
            let message = result.expect_err(&format!("elements.md: `style: {style}` is an error without theme.toml's [text]; the checker took it"));
            assert!(message.contains(&format!("no text style `{style}` ({}, or theme.toml [text]: )", platform.join(", "))), "{message}");
            let defined = check(quote::quote! { Text("x", style: #ident) }, &format!("[text]\n{style} = {{ size = 12 }}\n"));
            assert!(defined.is_ok(), "`style: {style}` with theme.toml's [text] {style}: {defined:?}");
        }
    }

    let template = std::fs::read_to_string(root.join("crates/twinui-cli/templates/new/theme.toml")).unwrap();
    let mut radii: Vec<&str> = reference.match_indices("radius: ").filter_map(|(at, _)| reference[at + 8..].split(|c: char| !c.is_alphanumeric() && c != '_').next()).collect();
    radii.retain(|r| r.starts_with(|c: char| c.is_ascii_alphabetic()));
    radii.dedup();
    assert!(radii.contains(&"round"), "{radii:?}");
    for radius in radii {
        let ident = syn::Ident::new(radius, proc_macro2::Span::call_site());
        let view = quote::quote! { Box(frame: 8, radius: #ident) };
        assert!(check(view.clone(), "").is_err(), "`radius: {radius}` checks without a theme: elements.md should say it's built in");
        assert!(check(view, &template).is_ok(), "elements.md's `radius: {radius}` isn't a token of twinui new's theme.toml");
    }
    let _ = std::fs::remove_dir_all(&dir);
}
