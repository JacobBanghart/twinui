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

const FILLS: &str = "[colors]\ntext = \"#111111\"\non_primary = \"#EEEEEE\"\nprimary = { light = \"#222222\", on = \"on_primary\" }\n";

fn themed_kotlin(name: &str, theme: &str, tokens: proc_macro2::TokenStream) -> String {
    let options = twinui_dsl::KotlinOptions { package: "app".into(), bindings_package: "uniffi.app".into(), library: "app".into() };
    let screen = twinui_dsl::parse_screen(tokens, Some(&crate_with_theme(name, theme))).unwrap_or_else(|e| panic!("expected it to check: {e}"));
    twinui_dsl::kotlin::emit(&screen, &options)
}

#[test]
fn a_slots_children_sit_on_the_fill_in_the_body() {
    let kotlin = themed_kotlin("slot-fill", FILLS, quote! {
        struct S { n: i32 }
        component Panel() { Column(background: primary) { children } }
        view { Column { Panel() { Text("hi") } } }
    });
    assert!(kotlin.contains("private fun ColumnScope.SPanel("), "it's a function: {kotlin}");
    assert!(kotlin.contains("text = \"hi\",") && kotlin.contains("color = Tokens.onPrimary,"), "{kotlin}");
    assert!(!kotlin.contains("color = Tokens.text,"), "{kotlin}");
}

#[test]
fn a_fill_chosen_by_a_parameter_is_written_into_the_function() {
    let kotlin = themed_kotlin("slot-chosen-fill", FILLS, quote! {
        struct S { on: bool }
        component Panel(lit) { Column(background: if lit { primary } else { text }) { children } }
        view { Column { Panel(lit: on) { Text("hi") } } }
    });
    assert!(kotlin.contains("Tokens.onPrimary") && !kotlin.contains("lit:"), "the child's color can't read the function's parameter: {kotlin}");
}

#[test]
fn uses_on_different_fills_are_different_functions() {
    let kotlin = themed_kotlin("use-key", FILLS, quote! {
        struct S { n: i32 }
        component Panel() { Column { Text("own") children } }
        view { Column { Panel() { Text("a") } Column(background: primary) { Panel() { Text("b") } } } }
    });
    assert!(kotlin.contains("SPanel2("), "{kotlin}");
    assert!(kotlin.contains("color = Tokens.text,") && kotlin.contains("color = Tokens.onPrimary,"), "{kotlin}");
}

#[test]
fn a_fill_chosen_by_a_row_stays_in_the_row() {
    let kotlin = themed_kotlin("use-in-row-fill", FILLS, quote! {
        struct S { xs: Vec<X> }
        struct X { on: bool }
        component Panel() { Column { Text("own") children } }
        view { Column { for x in xs { Column(background: if x.on { primary } else { text }) { Panel() { Text("a") } } } } }
    });
    assert!(!kotlin.contains("fun ColumnScope.SPanel("), "a function can't read the row: {kotlin}");
}

/// The Rust the macro expands a screen to, as text.
fn rust(tokens: proc_macro2::TokenStream) -> String {
    twinui_dsl::rust::emit(&screen(tokens)).to_string()
}

#[test]
fn a_parameter_in_a_format_capture_is_its_argument() {
    let rust = rust(quote! {
        struct S { name: String, other: String }
        component Greet(name) { Text(format!("hi {name}")) }
        view { Column { Text(name) Greet(name: other) } }
    });
    assert!(rust.contains("name = other"), "the capture reads the argument: {rust}");
}

#[test]
fn a_named_argument_of_a_format_keeps_its_name() {
    let rust = rust(quote! {
        struct S { name: String, other: String }
        component Greet(name) { Text(format!("hi {name}", name = name)) }
        view { Column { Text(name) Greet(name: other) } }
    });
    assert!(rust.contains("name = other") && !rust.contains("other = other"), "{rust}");
}

#[test]
fn a_parameter_after_a_range_is_its_argument() {
    let rust = rust(quote! {
        struct S { n: i32, other: i32 }
        component Count(n) { Text((0..n).sum::<i32>()) }
        view { Column { Text(n) Count(n: other) } }
    });
    assert!(rust.contains("0 .. other"), "{rust}");
}

#[test]
fn a_whole_number_stays_whole_in_an_expression() {
    let rust = rust(quote! {
        struct S { n: i32 }
        component Plus(k) { Text(n + k) }
        view { Column { Plus(k: 3) } }
    });
    assert!(rust.contains("n + 3") && !rust.contains("3.0"), "{rust}");
    let rust = self::rust(quote! {
        struct S { n: f64 }
        component Plus(k) { Text(n + k) }
        view { Column { Plus(k: 1.5) } }
    });
    assert!(rust.contains("n + 1.5"), "{rust}");
}

#[test]
fn an_argument_an_expression_cant_read_is_an_error() {
    let message = errors(quote! {
        struct S { title: String }
        component Heading(title) { Text(title.len()) }
        view { Column { Heading(title: t("a:plain")) } }
    });
    assert!(message.contains("Heading's `title`") && message.contains("in an expression"), "{message}");
    let message = errors(quote! {
        struct S { n: i32 }
        impl S { fn go(&mut self) {} }
        component Tap(on) { Text(on.len()) }
        view { Column { Tap(on: set(n, "x")) } }
    });
    assert!(message.contains("Tap's `on`"), "{message}");
}

#[test]
fn a_parameter_left_out_where_nothing_can_go_is_an_error() {
    let message = errors(quote! {
        struct S { n: i32 }
        component Count(k?) { Text(t("a:b", n: k)) }
        view { Column { Count() } }
    });
    assert!(message.contains("Count's `k` is left out") && !message.contains("__twinui"), "{message}");
    let message = errors(quote! {
        struct S { n: i32 }
        component Count(k?) { Text(k) }
        view { Column { Count() } }
    });
    assert!(message.contains("Count's `k` is left out") && !message.contains("__twinui"), "{message}");
    let message = errors(quote! {
        struct S { n: i32 }
        component Count(k?) { if k { Text("x") } }
        view { Column { Count() } }
    });
    assert!(message.contains("Count's `k` is left out") && !message.contains("__twinui"), "{message}");
    let message = errors(quote! {
        struct S { n: i32 }
        component Count(k?) { Text(format!("{k}")) }
        view { Column { Count() } }
    });
    assert!(message.contains("Count's `k` is left out") && !message.contains("__twinui"), "{message}");
}

#[test]
fn a_parameter_in_a_call_is_its_argument() {
    let kotlin = kotlin(quote! {
        struct S { xs: Vec<String> }
        impl S { fn remove(&mut self, index: u32) {} }
        component Close(at) { Button("x", action: remove(at)) }
        view { Column { for x, i in xs { Close(at: i) } } }
    });
    assert!(kotlin.contains("store.model.remove(i.toUInt())"), "{kotlin}");
}

#[test]
fn a_block_in_a_macro_is_a_block() {
    for (name, tokens) in [
        ("a guard's block", quote! { struct S { count: i32 } view { if matches!(count, n if { let y = n; y > 0 }) { Text("x") } } }),
        ("a guard's closure", quote! { struct S { count: i32 } view { if matches!(count, n if (|| n > 0)()) { Text("x") } } }),
        ("a vec's length", quote! { struct S { count: i32 } view { Text(vec![count; { let a = 1; a }].len()) } }),
    ] {
        let message = errors(tokens);
        assert!(message.contains("can't go in a view expression"), "{name}: {message}");
    }
}

#[test]
fn what_a_macro_holds_that_isnt_a_block_goes() {
    screen(quote! { struct S { count: i32 } view { Text(format!("{x}", x = count)) } });
    screen(quote! { struct S { count: i32 } view { Text(format!("{x:>y$}", x = count, y = 3)) } });
    screen(quote! { struct S { count: i32 } view { if matches!(count, 1 | 2) { Text("x") } } });
    screen(quote! { struct S { count: i32 } view { if matches!(count, n if n > 0) { Text("x") } } });
    screen(quote! { struct S { count: i32 } view { Text(vec![count; 3].len()) } });
}
