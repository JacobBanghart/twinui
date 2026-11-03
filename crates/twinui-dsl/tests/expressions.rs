//! Rust expressions in the view: what the checker resolves, what it leaves to rustc, and what
//! the three emitters make of them.

use quote::quote;

fn screen() -> proc_macro2::TokenStream {
    quote! {
        struct Steps {
            name: String,
            contacts: Vec<String>,
            seconds_left: i32,
            steps: Vec<Step>,
        }
        struct Step { title: String, hint: String, urgent: bool, checked: bool }
        impl Steps {
            fn toggle(&mut self, index: u32) {}
            fn expired(&self) -> bool { self.seconds_left <= 0 }
        }
        view {
            Column {
                if !contacts.is_empty() {
                    Text(format!("{} contacts", contacts.len()))
                }
                if contacts.is_empty() { Text("none") }
                Text(name.len())
                if seconds_left <= 0 && !self.expired() { Text("odd") }
                for step, index in steps {
                    Card(action: toggle(index), id: format!("step-{index}")) {
                        Text(step.title)
                        if step.urgent && !step.checked { Text("PRIORITY") }
                        if !step.hint.is_empty() { Text(step.hint) }
                    }
                }
                for step in steps {
                    Text(format!("{}: {}", step.title, name))
                }
            }
        }
    }
}

fn errors(tokens: proc_macro2::TokenStream) -> String {
    match twinui_dsl::parse_screen(tokens, None) {
        Ok(_) => panic!("expected an error"),
        Err(error) => error.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"),
    }
}

#[test]
fn expressions_become_getters_the_stores_read() {
    let screen = twinui_dsl::parse_screen(screen(), None).unwrap_or_else(|e| panic!("{e}"));
    let getters: Vec<String> = screen.getters.iter().map(|g| g.name.to_string()).collect();
    // `if x` and `if !x` share one method; the outer `!` stays the view's.
    assert!(getters.contains(&"expr_contacts_is_empty".to_string()), "{getters:?}");
    assert_eq!(getters.iter().filter(|g| g.starts_with("expr_contacts_is_empty")).count(), 1, "{getters:?}");
    let kotlin = twinui_dsl::kotlin::emit(&screen, &twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() });
    assert!(kotlin.contains("if (!store.exprContactsIsEmpty) {"), "{kotlin}");
    assert!(kotlin.contains("var exprNameLen: String by mutableStateOf(model.exprNameLen())"), "{kotlin}");
    // A row expression is a list, read at the row's index; a `for` without one gets one.
    assert!(kotlin.contains("if (store.exprStepUrgentStepChecked.getOrElse(index) { false }) {"), "{kotlin}");
    assert!(kotlin.contains(".testTag(store.exprFormatStepIndex.getOrElse(index) { \"\" })"), "{kotlin}");
    assert!(kotlin.contains("store.steps.forEachIndexed { twinRow, step ->"), "{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    assert!(swift.contains("if !store.exprContactsIsEmpty {"), "{swift}");
    assert!(swift.contains("(store.exprStepHintIsEmpty.indices.contains(index) ? store.exprStepHintIsEmpty[index] : false)"), "{swift}");
    // The Rust: methods of the state, the fields they read bound by name (Copy ones by value).
    let rust = twinui_dsl::rust::emit(&screen).to_string();
    assert!(rust.contains("fn expr_contacts_is_empty (& self) -> bool { let contacts = & self . contacts ; contacts . is_empty () }"), "{rust}");
    assert!(rust.contains("let seconds_left = self . seconds_left ;"), "{rust}");
    assert!(rust.contains("self . steps . iter () . enumerate () . map (| (index , step) | -> bool { step . urgent && ! step . checked }) . collect ()"), "{rust}");
    assert!(rust.contains(":: twinui :: __private :: view_text (& (name . len ()))"), "{rust}");
}

#[test]
fn an_unknown_name_in_an_expression_is_the_views_error() {
    let message = errors(quote! {
        struct S { contacts: Vec<String> }
        view { if !contcts.is_empty() { Text("x") } }
    });
    assert!(message.contains("no field `contcts` on S; did you mean `contacts`?"), "{message}");
}

#[test]
fn a_method_named_bare_says_how_to_call_it() {
    let message = errors(quote! {
        struct S { n: i32 }
        impl S { fn ready(&self) -> bool { true } }
        view { if ready && n > 0 { Text("x") } }
    });
    assert!(message.contains("`ready` is a method of S: call it as `self.ready()`"), "{message}");
}

#[test]
fn a_row_expression_reads_one_list() {
    let message = errors(quote! {
        struct S { a: Vec<String>, b: Vec<String> }
        view { Column { for x in a { for y in b { Text(format!("{x}{y}")) } } } }
    });
    assert!(message.contains("an expression reads one list's rows; `y` is another list's"), "{message}");
}

#[test]
fn the_views_own_forms_are_unchanged() {
    // `role == "family"` is still the view's comparison (a `role_is_family` getter).
    let screen = twinui_dsl::parse_screen(
        quote! {
            struct S { role: String, shown: bool }
            view { Column { if role == "family" { Text("f") } if !shown { Text("n") } } }
        },
        None,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let getters: Vec<String> = screen.getters.iter().map(|g| g.name.to_string()).collect();
    assert_eq!(getters, ["role_is_family"]);
}
