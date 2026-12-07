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
        ("a closure with two parameters", quote! { struct S { count: i32 } view { Text(vec![|a: i32, b: i32| a + b].len()) } }),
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

#[test]
fn a_row_cant_shadow_what_the_emitted_code_names() {
    let tokens = quote! {
        struct S { name: String, stores: Vec<String> }
        view { Column { for store in stores { Text(name) Text(store) } } }
    };
    let (kotlin, swift) = (kotlin(tokens.clone()), swift(tokens));
    assert!(kotlin.contains("store.stores.forEach { store_ ->") && kotlin.contains("text = store.name,") && kotlin.contains("text = store_,"), "{kotlin}");
    assert!(swift.contains("_, store_ in") && swift.contains("Text(store.name)") && swift.contains("Text(store_)"), "{swift}");
}

#[test]
fn a_row_can_be_named_like_a_keyword() {
    let tokens = quote! {
        struct S { rows: Vec<Row1>, objects: Vec<String> }
        struct Row1 { title: String, done: bool }
        impl S { fn pick(&mut self, index: u32) {} }
        view { Column {
            for object, when in rows { Text(object.title) if object.done { Button("x", action: pick(when)) } }
            for r#in in objects { Text(r#in) }
        } }
    };
    let (kotlin, swift) = (kotlin(tokens.clone()), swift(tokens));
    assert!(kotlin.contains("forEachIndexed { when_, object_ ->") && kotlin.contains("object_.title") && kotlin.contains("if (object_.done)") && kotlin.contains("pick(when_.toUInt())"), "{kotlin}");
    assert!(kotlin.contains("forEach { in_ ->") && kotlin.contains("text = in_,"), "{kotlin}");
    assert!(swift.contains("when_, object_ in") && swift.contains("object_.title") && swift.contains("if object_.done") && swift.contains("UInt32(when_)"), "{swift}");
}

#[test]
fn a_field_or_action_cant_be_a_keyword() {
    for (name, tokens) in [
        ("when", quote! { struct S { when: String } view { Text(when) } }),
        ("val", quote! { struct S { val: bool } view { if val { Text("x") } } }),
        ("object", quote! { struct S { n: i32 } impl S { fn object(&mut self) {} } view { Button("x", action: object) } }),
        ("default", quote! { struct S { n: i32 } impl S { fn default(&self) -> String { String::new() } } view { Text(default) } }),
        ("when", quote! { struct S { rows: Vec<R> } struct R { when: String } view { Column { for r in rows { Text(r.when) } } } }),
    ] {
        let message = errors(tokens);
        assert!(message.contains(&format!("`{name}` is a keyword")), "{message}");
    }
    // Unused, it's only Rust.
    screen(quote! { struct S { when: String, n: String } view { Text(n) } });
    // UniFFI strips the `r#`, and `type` is a word to Kotlin and Swift.
    let kotlin = kotlin(quote! { struct S { r#type: String, form: F } struct F { r#type: String } view { Column { Text(r#type) TextField(form.r#type) } } });
    assert!(kotlin.contains("text = store.type,") && kotlin.contains("store.model.setFormType(it)"), "{kotlin}");
}

#[test]
fn a_theme_token_cant_be_a_keyword() {
    let dir = crate_with_theme("keyword-token", "[colors]\nobject = \"#112233\"\n");
    let message = twinui_dsl::theme::Theme::load(&dir).err().expect("an error");
    assert!(message.contains("`object` is a keyword"), "{message}");
    let dir = crate_with_theme("keyword-text", "[text]\nval = { size = 12 }\n");
    let message = twinui_dsl::theme::Theme::load(&dir).err().expect("an error");
    assert!(message.contains("`val` is a keyword"), "{message}");
    let dir = crate_with_theme("same-token", "[colors]\nlabel = \"#112233\"\n[text]\nlabel = { size = 12 }\n");
    let message = twinui_dsl::theme::Theme::load(&dir).err().expect("an error");
    assert!(message.contains("`label`"), "{message}");
}

#[test]
fn bindings_are_named_as_uniffi_names_them() {
    let tokens = quote! {
        struct FAQ { questions: Vec<URLItem>, a: Vec<String> }
        struct URLItem { title: String }
        view { Column { for q in questions { Text(q.title) } for x in a { Text(x.len()) } } }
    };
    let (kotlin, swift) = (kotlin(tokens.clone()), swift(tokens));
    for (screen_type, kind) in [("FaqModel", "model"), ("FaqObserver", "observer"), ("UrlItem", "record"), ("FaqaRow", "row record")] {
        assert!(kotlin.contains(&format!("import uniffi.app.{screen_type}\n")), "{kind}: {kotlin}");
    }
    assert!(kotlin.contains("class FAQStore(val model: FaqModel) : FaqObserver"), "{kotlin}");
    assert!(kotlin.contains("List<UrlItem>") && !kotlin.contains("URLItem"), "{kotlin}");
    assert!(swift.contains("let model: FaqModel") && swift.contains("FAQObserverRelay: FaqObserver") && swift.contains("[UrlItem]"), "{swift}");
}

#[test]
fn exported_names_are_compared_as_uniffi_names_them() {
    for (tokens, name) in [
        (quote! { struct S { item_1: String, item1: String } view { Column { Text(item_1) Text(item1) } } }, "item1"),
        (quote! { struct S { role: String } impl S { fn a(&mut self) {} } view { Column { if role == "a 1" { Text("x") } if role == "a1" { Text("y") } } } }, "role_is_a1"),
    ] {
        let message = errors(tokens);
        assert!(message.contains(&format!("two `{name}`")), "{message}");
    }
    let message = errors(quote! {
        struct S { rows: Vec<R> }
        struct R { item_1: String, item1: String }
        view { Column { for r in rows { Text(r.item1) } } }
    });
    assert!(message.contains("`item1`"), "{message}");
}

#[test]
fn what_the_generated_code_owns_is_reserved() {
    for (name, tokens) in [
        ("pending", quote! { struct S { pending: bool } view { if pending { Text("x") } } }),
        ("model", quote! { struct S { model: String } view { Text(model) } }),
        ("notify", quote! { struct S { n: i32 } impl S { fn notify(&mut self) {} } view { Button("x", action: notify) } }),
        ("wait", quote! { struct S { n: i32 } impl S { fn wait(&mut self) {} } view { Button("x", action: wait) } }),
        ("update", quote! { struct S { n: i32 } impl S { fn update(&mut self) {} } view { Button("x", action: update) } }),
        ("with_state", quote! { struct S { with_state: String } view { Text(with_state) } }),
        ("shared", quote! { struct S { shared: String } view { Text(shared) } }),
    ] {
        let message = errors(tokens);
        assert!(message.contains(&format!("`{name}` is a method")), "{message}");
    }
}

#[test]
fn the_models_own_helpers_cant_clash() {
    let rust = rust(quote! {
        struct S { read: bool, write: bool, lock: bool }
        view { Column { if read { Text("x") } if write { Text("y") } if lock { Text("z") } } }
    });
    assert!(rust.contains("pub fn read (& self)") && !rust.contains("fn read < R >"), "{rust}");
    assert!(!rust.contains("fn lock (& self) -> :: std :: sync"), "{rust}");
}

#[test]
fn a_natives_arguments_all_arrive_or_say_why() {
    let kotlin = kotlin(quote! {
        struct S { form: F }
        struct F { a: String }
        view { Native("Foo", value: form.a) }
    });
    assert!(kotlin.contains("value = store.formA,"), "{kotlin}");
    let message = errors(quote! {
        struct S { n: i32 }
        view { Native("Foo", typo: nothing.a) }
    });
    assert!(message.contains("`nothing`"), "{message}");
    let message = errors(quote! {
        struct S { xs: Vec<String> }
        view { Column { for x in xs { Native("Foo", value: x.a) } } }
    });
    assert!(message.contains("`x` is a String"), "{message}");
}

#[test]
fn a_natives_argument_has_a_name_kotlin_and_swift_can_say() {
    for (tokens, what) in [
        (quote! { struct S { a: String } view { Native("F", __: bind(a)) } }, "`__`"),
        (quote! { struct S { a: String } view { Native("F", _1: a) } }, "`_1`"),
        (quote! { struct S { a: String } view { Native("F", object: a) } }, "`object`"),
        (quote! { struct S { a: String } view { Native("F", modifier: a) } }, "`modifier`"),
        (quote! { struct S { a: String } view { Native("F", a_b: a, aB: a) } }, "twice"),
    ] {
        let message = errors(tokens);
        assert!(message.contains(what), "{what}: {message}");
    }
}

#[test]
fn a_loops_id_reaches_its_rows_on_both_platforms() {
    let tokens = quote! {
        struct S { xs: Vec<String>, on: bool }
        view { Column { for x in xs, id: "row" { Text(x) if on { Text("y", id: "own") Text("z") } else { Column { Text("w") } } } } }
    };
    let (kotlin, swift) = (kotlin(tokens.clone()), swift(tokens));
    assert_eq!(kotlin.matches(".testTag(\"row\")").count(), 3, "{kotlin}");
    assert!(kotlin.contains(".testTag(\"own\")"), "{kotlin}");
    assert_eq!(swift.matches(".accessibilityIdentifier(\"row\")").count(), 3, "{swift}");
}

#[test]
fn a_field_the_platform_draws_takes_only_what_it_honours() {
    for (tokens, name) in [
        (quote! { struct S { a: String } view { TextField(a, color: primary) } }, "`color:`"),
        (quote! { struct S { a: String } view { TextField(a, placeholder_color: primary) } }, "`placeholder_color:`"),
        (quote! { struct S { a: String } view { TextField(a, padding: 4) } }, "`padding"),
        (quote! { struct S { a: String } view { TextField(a, padding_x: 4) } }, "`padding"),
    ] {
        let dir = crate_with_theme("plain-field", "[colors]\nprimary = \"#112233\"\n");
        let message = match twinui_dsl::parse_screen(tokens, Some(&dir)) {
            Ok(_) => panic!("expected an error"),
            Err(error) => error.to_string(),
        };
        assert!(message.contains(name) && message.contains("styled field"), "{message}");
    }
}

#[test]
fn natural_size_means_it_on_ios() {
    let swift = swift(quote! {
        struct S { a: String, b: bool }
        view { Row { TextField(a, fill: false) Toggle("x", bind: b, fill: false) } }
    });
    assert_eq!(swift.matches(".fixedSize(horizontal: true, vertical: false)").count(), 2, "{swift}");
    let swift = self::swift(quote! {
        struct S { a: String, b: bool }
        view { Column { TextField(a) Toggle("x", bind: b) TextField(a, width: 100) } }
    });
    assert!(!swift.contains(".fixedSize"), "{swift}");
}

#[test]
fn a_flow_with_a_width_has_that_width() {
    let kotlin = kotlin(quote! {
        struct S { a: String }
        view { Column { Flow(width: 100) { Text(a) } } }
    });
    assert!(kotlin.contains(".width(100.dp)") && !kotlin.contains("fillMaxWidth().width(100.dp)"), "{kotlin}");
}

#[test]
fn fill_in_a_flow_is_an_error_however_it_gets_there() {
    for (tokens, what) in [
        (quote! { struct S { a: bool } view { Flow { if a { Text("x", fill: true) } } } }, "in an if"),
        (quote! { struct S { xs: Vec<String> } view { Flow { for x in xs { Text(x, fill: true) } } } }, "in a for"),
        (quote! { struct S { a: bool } view { Flow { Text("x", fill: true) } } }, "written on it"),
        (quote! { struct S { a: bool } component C() { Text("x", fill: true) } view { Flow { C() } } }, "a component's root"),
    ] {
        let message = errors(tokens);
        assert!(message.contains("a Flow's children keep their natural size"), "{what}: {message}");
    }
    let message = themed_errors("flow-look", "[look.wide]\nfill = true\n", quote! {
        struct S { a: bool }
        view { Flow { Text("x", look: wide) } }
    });
    assert!(message.contains("a Flow's children keep their natural size"), "{message}");
    // What's inside a child isn't its child; the `card` look's own fill isn't said by the view.
    screen(quote! { struct S { a: bool } view { Flow { Column { Text("x", fill: true) } Card { Text("y") } } } });
}

#[test]
fn fill_beside_a_fixed_width_is_an_error_however_it_gets_there() {
    let message = themed_errors("fixed-look", "[look.wide]\nfill = true\n", quote! {
        struct S { a: bool }
        view { Text("x", look: wide, width: 10) }
    });
    assert!(message.contains("say opposite things"), "{message}");
    // A Card's own look fills; its width says otherwise, and that's what a Card with one means.
    screen(quote! { struct S { a: bool } view { Column { Card(width: 10) { Text("x") } Column(look: card, frame: 10) { Text("y") } } } });
}

#[test]
fn enabled_is_about_its_own_action() {
    let message = errors(quote! {
        struct S { ok: bool }
        view { Column(enabled: ok) { Text("x") } }
    });
    assert!(message.contains("`enabled:` says whether its own `action:`"), "{message}");
    let message = errors(quote! {
        struct S { ok: bool }
        impl S { fn go(&mut self) {} }
        view { Column(enabled: ok, action: go) { Button("x", action: go) } }
    });
    assert!(message.contains("only on iOS"), "{message}");
    let message = errors(quote! {
        struct S { ok: bool, a: String }
        impl S { fn go(&mut self) {} }
        view { Column(enabled: ok, action: go) { Row { TextField(a) } } }
    });
    assert!(message.contains("only on iOS"), "{message}");
    screen(quote! {
        struct S { ok: bool }
        impl S { fn go(&mut self) {} }
        view { Column(enabled: ok, action: go) { Text("x") } }
    });
}

#[test]
fn lengths_are_lengths() {
    for (tokens, what) in [
        (quote! { struct S { n: i32 } view { Text("x", margin: -4) } }, "`margin:` can't be negative"),
        (quote! { struct S { n: i32 } view { Text("x", padding_top: -1.5) } }, "`padding_top:` can't be negative"),
        (quote! { struct S { n: i32 } view { Text("x", width: -1) } }, "`width:` can't be negative"),
        (quote! { struct S { n: i32 } view { Column(gap: 3000000000) { Text("x") } } }, "`gap: 3000000000` is too big"),
        (quote! { struct S { n: i32 } view { Text("x", tracking: 1e400) } }, "`tracking:"),
        (quote! { struct S { n: i32 } view { Text("x", opacity: 2) } }, "`opacity:` is 0 to 1"),
        (quote! { struct S { n: i32 } view { Text("x", lines: 0) } }, "`lines:` is at least 1"),
        (quote! { struct S { n: i32 } view { Native("F", a: 1e400) } }, "too big"),
    ] {
        let message = errors(tokens);
        assert!(message.contains(what), "{what}: {message}");
    }
    let kotlin = kotlin(quote! { struct S { n: i32 } view { Text("x", tracking: -0.5, margin: 0) } });
    assert!(kotlin.contains("letterSpacing = -0.5.sp,"), "{kotlin}");
}

#[test]
fn what_the_state_computes_stays_in_range_on_android() {
    let kotlin = kotlin(quote! {
        struct S { n: f64 }
        view { Text("x", lines: n + 1.0, margin: n - 4.0) }
    });
    assert!(kotlin.contains("maxLines = store.exprNPlus1.toInt().coerceAtLeast(1),"), "{kotlin}");
    assert!(kotlin.contains(".padding(store.exprNMinus4.coerceAtLeast(0.0).dp)"), "{kotlin}");
}

#[test]
fn a_scroll_cant_be_in_a_scroll() {
    for tokens in [
        quote! { struct S { n: i32 } view { Scroll { Scroll { Text("x") } } } },
        quote! { struct S { xs: Vec<String> } view { List(xs) |x| { Scroll { Text(x) } } } },
        quote! { struct S { xs: Vec<String> } view { List(xs) |x| { header { Scroll { Text("y") } } Text(x) } } },
    ] {
        let message = errors(tokens);
        assert!(message.contains("a Scroll can't be inside a Scroll or a List"), "{message}");
    }
    // A Modal is a window of its own.
    screen(quote! { struct S { b: bool, xs: Vec<String> } view { Scroll { Modal(shown: b) { Scroll { Text("x") } } Modal(shown: b) { List(xs) |x| { Text(x) } } } } });
}

#[test]
fn a_spacer_shares_space_only_where_space_is_shared() {
    let kotlin = kotlin(quote! {
        struct S { n: i32 }
        view { Column { Box { Spacer() } Flow { Spacer() } Row { Spacer() } Spacer() } }
    });
    assert_eq!(kotlin.matches("Spacer(Modifier.weight(1f))").count(), 2, "{kotlin}");
    assert_eq!(kotlin.matches("Spacer(Modifier)").count(), 2, "{kotlin}");
}

#[test]
fn literals_and_comments_hold_anything() {
    let kotlin_text = kotlin(quote! { struct S { n: i32 } view { Text("a\rb\tc") } });
    assert!(kotlin_text.contains(r#"text = "a\u000db\u0009c","#), "{kotlin_text}");
    let swift_text = swift(quote! { struct S { n: i32 } view { Text("a\rb") } });
    assert!(swift_text.contains(r#"Text("a\u{d}b")"#), "{swift_text}");
    let texts = (0..50).map(|i| format!("t{i}"));
    let big = quote! {
        struct S { n: i32 }
        view { Column { Column(id: "x/*y*/z") { #(Text(#texts))* } } }
    };
    let (kotlin, swift) = (kotlin(big.clone()), swift(big));
    assert!(kotlin.contains("/** SScreen's piece with `x/ *y* /z`. */"), "{kotlin}");
    assert!(swift.contains("/// SScreen's piece with `x/ *y* /z`."), "{swift}");
}

#[test]
fn two_fields_on_one_binding_each_keep_their_cursor() {
    let kotlin = kotlin(quote! {
        struct S { a: String, top: bool }
        impl S { fn go(&mut self) {} }
        view { Column {
            TextField(a, border_width: 1, on_change: go)
            TextField(a, border_width: 1, on_change: go)
        } }
    });
    assert!(kotlin.contains("var aField by") && kotlin.contains("var aField2 by"), "{kotlin}");
}

#[test]
fn a_for_over_what_isnt_a_list_is_an_error() {
    for tokens in [
        quote! { struct S { form: F } struct F { a: String } component Rows(items) { Column { for x in items { Text(x) } } } view { Rows(items: form.a) } },
        quote! { struct S { n: i32 } component Rows(items) { Column { for x in items { Text(x) } } } view { Rows(items: "x") } },
    ] {
        let message = errors(tokens);
        assert!(message.contains("`for` goes over"), "{message}");
    }
}

#[test]
fn twinuis_own_names_cant_be_written() {
    for tokens in [
        quote! { struct S { n: i32 } view { Column { __twinui_fill_a_b { Text("x") } } } },
        quote! { struct S { n: i32 } view { Column { __twinui_slot_0 } } },
        quote! { struct S { xs: Vec<String> } view { Column { for __twinui_x in xs { Text("x") } } } },
        quote! { struct S { n: i32 } component __twinui_c() { Text("x") } view { Text("y") } },
        quote! { struct S { n: i32 } component C(__twinui_param_p) { Text("x") } view { Text("y") } },
        quote! { struct S { __twinui_param_x: String } view { Text(__twinui_param_x) } },
        quote! { struct S { n: i32 } impl S { fn __twinui_param_x(&mut self) {} } view { Button("x", action: __twinui_param_x) } },
    ] {
        let message = errors(tokens);
        assert!(message.contains("`__twinui_` names are twinui's own"), "{message}");
    }
}

#[test]
fn an_attribute_given_twice_says_so() {
    let dir = crate_with_theme("twice", "[colors]\na = \"#112233\"\nb = \"#112233\"\n");
    let message = match twinui_dsl::parse_screen(quote! { struct S { n: i32 } view { Text("x", color: a, color: b) } }, Some(&dir)) {
        Ok(_) => panic!("expected an error"),
        Err(error) => error.to_string(),
    };
    assert!(message.contains("`color` is given twice") && !message.contains("did you mean"), "{message}");
}

#[test]
fn max_scale_caps_text_and_cant_turn_scaling_off() {
    let dir = crate_with_theme("max-scale", "[text]\nfixed = { size = 12, max_scale = 1 }\n");
    let message = twinui_dsl::theme::Theme::load(&dir).err().expect("an error");
    assert!(message.contains("max_scale is more than 1"), "{message}");
}

#[test]
fn a_raw_identifier_goes_everywhere_a_name_does() {
    let kotlin = kotlin(quote! {
        struct S { r#type: String }
        view { Column { if r#type == "a" { Text("x") } Text(r#type.to_uppercase()) Button("y", action: set(r#type, "b")) } }
    });
    assert!(kotlin.contains("store.typeIsA") && kotlin.contains("store.model.setTypeToB()"), "{kotlin}");
}

/// A shadow on a box with an opacity, dimmed or disabled: the shadow is outside the `alpha`,
/// whose layer is the box's size and cut off what the shadow drew below it (gallery's boxed
/// field: a flat bottom edge on Android).
#[test]
fn a_shadow_is_outside_the_opacity() {
    let kotlin = kotlin(quote! {
        pub struct S { name: String, on: bool }
        impl S { fn tap(&mut self) {} }
        view {
            Column {
                TextField(name, placeholder: "Boxed", shadow: 1, opacity: 0.9, radius: 12, height: 40, id: "boxed")
                Card(shadow: 2, dimmed: on, action: tap) { Text("Dimmed") }
            }
        }
    });
    assert!(kotlin.contains(".testTag(\"boxed\").shadow(1.dp, RoundedCornerShape(12.dp)).alpha(0.9f).clip("), "{kotlin}");
    assert!(kotlin.contains(".shadow(2.dp, RoundedCornerShape(") && !kotlin.contains(".alpha(if (store.on) 0.5f else 1f).shadow("), "{kotlin}");
}

/// Submitting a field puts the keyboard away on Android too, as iOS's onSubmit does: an
/// `onDone` of its own replaces Compose's default, which hides it, so it's called after the action.
#[test]
fn submitting_a_field_puts_the_keyboard_away() {
    let kotlin = kotlin(quote! {
        pub struct S { draft: String }
        impl S { fn add(&mut self) {} }
        view {
            Column {
                TextField(draft, placeholder: "Plain", on_submit: add)
                TextField(draft, placeholder: "Styled", on_submit: add, height: 40)
            }
        }
    });
    let done = "keyboardActions = KeyboardActions(onDone = { store.model.add(); defaultKeyboardAction(ImeAction.Done) }),";
    assert_eq!(kotlin.matches(done).count(), 2, "{kotlin}");
}
