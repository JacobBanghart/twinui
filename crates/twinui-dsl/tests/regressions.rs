//! What the adversarial review of the compiler found, each held by what went wrong: a check
//! that says so, or the generated code that used to be wrong (Gradle fails on what emit.rs's
//! substrings pass, so what's about Kotlin compiling is in the gallery too).

use quote::quote;

fn screen(tokens: proc_macro2::TokenStream) -> twinui_dsl::Screen {
    twinui_dsl::parse_screen(tokens, None).unwrap_or_else(|e| panic!("expected it to check: {e}"))
}

fn kotlin(tokens: proc_macro2::TokenStream) -> String {
    let options = twinui_dsl::KotlinOptions { package: "app".into(), bindings_package: "uniffi.app".into(), library: "app".into() };
    twinui_dsl::kotlin::emit(&screen(tokens), &options)
}

fn swift(tokens: proc_macro2::TokenStream) -> String {
    twinui_dsl::swift::emit(&screen(tokens))
}

fn errors(tokens: proc_macro2::TokenStream) -> String {
    match twinui_dsl::parse_screen(tokens, None) {
        Ok(_) => panic!("expected an error"),
        Err(error) => error.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"),
    }
}

/// A crate directory with this theme, as the proc macro sees CARGO_MANIFEST_DIR.
fn crate_with_theme(name: &str, theme: &str) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("regressions").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("theme.toml"), theme).unwrap();
    dir
}

fn themed_errors(name: &str, theme: &str, tokens: proc_macro2::TokenStream) -> String {
    match twinui_dsl::parse_screen(tokens, Some(&crate_with_theme(name, theme))) {
        Ok(_) => panic!("expected an error"),
        Err(error) => error.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"),
    }
}

#[test]
fn a_translation_with_a_row_argument_is_the_rows() {
    let tokens = quote! {
        struct S { steps: Vec<Step> }
        struct Step { name: String }
        view { Column { for step in steps { Text(t("a:b", n: step.name)) } } }
    };
    let (kotlin, swift) = (kotlin(tokens.clone()), swift(tokens));
    assert!(kotlin.contains("text = step.tAB,"), "{kotlin}");
    assert!(swift.contains("Text(step.tAB)"), "{swift}");
}

/// The overlay's part of a screen's SwiftUI.
fn overlay(swift: &str) -> String {
    swift.split(".overlay {").nth(1).expect("an overlay").to_string()
}

#[test]
fn a_modal_keeps_the_ifs_around_it_on_ios() {
    let swift = swift(quote! {
        struct S { a: bool, b: bool }
        view { Column { if a { Text("x") Modal(shown: b) { Text("y") } } } }
    });
    let overlay = overlay(&swift);
    let (test, shown) = (overlay.find("if store.a {").expect("the `if`"), overlay.find("if store.b {").expect("the Modal"));
    assert!(test < shown, "{overlay}");
    let swift = self::swift(quote! {
        struct S { a: bool, b: bool }
        view { Column { if a { Text("x") } else { Modal(shown: b) { Text("y") } } } }
    });
    assert!(self::overlay(&swift).contains("} else {"), "{swift}");
}

#[test]
fn a_modal_in_a_row_is_an_error() {
    let message = errors(quote! {
        struct S { xs: Vec<String>, b: bool }
        view { Column { for x in xs { Modal(shown: b) { Text(x) } } } }
    });
    assert!(message.contains("a Modal can't be in a `for`"), "{message}");
    let message = errors(quote! {
        struct S { xs: Vec<String>, b: bool }
        view { List(xs) |x| { Modal(shown: b) { Text(x) } } }
    });
    assert!(message.contains("a Modal can't be in a `for`"), "{message}");
    // Through a component, and through a slot of one.
    let message = errors(quote! {
        struct S { xs: Vec<String>, b: bool }
        component Sheet(open) { Modal(shown: open) { children } }
        view { Column { for x in xs { Sheet(open: b) { Text(x) } } } }
    });
    assert!(message.contains("a Modal can't be in a `for`"), "{message}");
    let message = errors(quote! {
        struct S { xs: Vec<String>, b: bool }
        component Panel() { Column { children } }
        view { Column { for x in xs { Panel() { Modal(shown: b) { Text(x) } } } } }
    });
    assert!(message.contains("a Modal can't be in a `for`"), "{message}");
}

#[test]
fn a_nested_modal_is_drawn_once_while_its_parent_shows() {
    let swift = swift(quote! {
        struct S { a: bool, b: bool }
        view { Column { Modal(shown: a) { Text("outer") Modal(shown: b) { Text("inner") } } } }
    });
    let overlay = overlay(&swift);
    assert_eq!(overlay.matches("Text(\"inner\")").count(), 1, "{overlay}");
    assert_eq!(overlay.matches("Text(\"outer\")").count(), 1, "{overlay}");
    let outer = overlay.find("Text(\"outer\")").unwrap();
    assert!(overlay[outer..].contains("if store.a {"), "the inner one is shown while the outer one is: {overlay}");
}

#[test]
fn a_modal_keeps_its_id_on_ios() {
    let swift = swift(quote! {
        struct S { a: bool }
        view { Column { Modal(shown: a, id: "sheet") { Text("y") } } }
    });
    assert!(overlay(&swift).contains(".accessibilityIdentifier(\"sheet\")"), "{swift}");
}
