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
    // A row expression is a field of the list's row record (decision D10d): the rows arrive
    // with their values, and no index is needed to read them.
    assert!(kotlin.contains("var steps: List<StepsStepsRow> by mutableStateOf(emptyList())"), "{kotlin}");
    assert!(kotlin.contains("if (step.exprStepUrgentAndNotStepChecked) {"), "{kotlin}");
    assert!(kotlin.contains(".testTag(step.exprFormatStepIndex)"), "{kotlin}");
    assert!(kotlin.contains("store.steps.forEach { step ->"), "{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    assert!(swift.contains("if !store.exprContactsIsEmpty {"), "{swift}");
    assert!(swift.contains("if !step.exprStepHintIsEmpty {"), "{swift}");
    assert!(swift.contains("private(set) var steps: [StepsStepsRow]"), "{swift}");
    // The Rust: methods of the state, the fields they read bound by name (Copy ones by value);
    // a row's take the row's item and index.
    let rust = twinui_dsl::rust::emit(&screen).to_string();
    assert!(rust.contains("fn expr_contacts_is_empty (& self) -> bool {"), "{rust}");
    assert!(rust.contains("let contacts = & self . contacts ; if contacts . is_empty () { true } else { false } }"), "{rust}");
    assert!(rust.contains("let seconds_left = self . seconds_left ;"), "{rust}");
    assert!(rust.contains("fn expr_step_urgent_and_not_step_checked (& self , step : & Step , index : usize) -> bool {"), "{rust}");
    assert!(rust.contains("if step . urgent && ! step . checked { true } else { false }"), "{rust}");
    assert!(rust.contains(":: twinui :: __private :: ViewText :: view_text (& (name . len ()))"), "{rust}");
    assert!(rust.contains("fn expr_rows_steps (& self) -> :: std :: vec :: Vec < StepsStepsRow >"), "{rust}");
    assert!(rust.contains("expr_step_hint_is_empty : self . expr_step_hint_is_empty (item , index)"), "{rust}");
    assert!(rust.contains("lists . steps . sync (& state . expr_rows_steps ())"), "{rust}");
    // What a panic in one says: the screen, the expression as written, the view's line.
    assert!(rust.contains("screen : \"Steps\" , kind : \"view expression\" , code : \"step.hint.is_empty()\""), "{rust}");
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

/// Decision D10a: one Rust expression, no closures, blocks or statements, wherever the view
/// writes it (an attribute, an `if`, a macro's arguments); the error says where the logic goes.
#[test]
fn a_closure_block_or_statement_is_the_views_error() {
    let move_it = "can't go in a view expression: a view holds one Rust expression; move the logic into a `fn` on S's impl (`fn …(&self) -> T`) and call it here as `self.…()`";
    for (view, found) in [
        (quote! { Text(format!("{}", steps.iter().filter(|s| s.done).count())) }, "a closure (`|x| …`)"),
        (quote! { if steps.iter().any(|s| s.done) { Text("x") } }, "a closure (`|x| …`)"),
        (quote! { Text({ let n = steps.len(); n }) }, "a block (`{ … }`)"),
        (quote! { Text(if steps.is_empty() { let a = 1; a } else { 2 }) }, "a block with statements (`{ let …; … }`)"),
        (quote! { Text(loop { break 1 }) }, "a loop"),
        (quote! { Card(id: format!("{}", unsafe { 1 })) { Text("x") } }, "a block (`{ … }`)"),
    ] {
        let message = errors(quote! {
            struct S { steps: Vec<Step> }
            struct Step { done: bool }
            view { Column { #view } }
        });
        assert!(message.contains(&format!("{found} {move_it}")), "{view}: {message}");
    }
}

/// An `if`/`else` or `match` choosing between expressions is one expression.
#[test]
fn a_choice_between_expressions_is_one_expression() {
    twinui_dsl::parse_screen(
        quote! {
            struct S { editing: Option<String>, count: i32 }
            view {
                Column {
                    Text(if editing.is_some() { "Update" } else { "Add" })
                    Text(match count { 0 => "none".to_string(), n => format!("{n}") })
                }
            }
        },
        None,
    )
    .unwrap_or_else(|e| panic!("{e}"));
}

fn kotlin(screen: &twinui_dsl::Screen) -> String {
    twinui_dsl::kotlin::emit(screen, &twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() })
}

/// A value chosen by the state (`background: if expired { error } else { primary }`): colors,
/// numbers, keywords and icons, tested like an `if` (a field, a row's field, a comparison, a
/// Rust expression), and chosen natively, so the element stays the same element.
#[test]
fn attributes_take_values_chosen_by_the_state() {
    let theme_dir = std::env::temp_dir().join(format!("twinui-chosen-{}", std::process::id()));
    std::fs::create_dir_all(&theme_dir).unwrap();
    std::fs::write(
        theme_dir.join("theme.toml"),
        "[spacing]\nsm = 8\nlg = 16\n[colors]\nerror = \"#FF0000\"\nprimary = \"#0000FF\"\nclear = \"#00000000\"\nwarning = \"#FFAA00\"\n",
    )
    .unwrap();
    let screen = twinui_dsl::parse_screen(
        quote! {
            struct S { expired: bool, modal: String, seconds: i32, open: bool, chips: Vec<Chip> }
            struct Chip { label: String, chosen: bool, water: bool }
            view {
                Column {
                    Card(background: if expired { error } else { primary }, border_width: if !expired { 2 } else { 1 },
                         padding_y: if modal == "x" { lg } else { 18 }, shadow: if seconds <= 0 { 2 } else { 0 }) {
                        Text("t", weight: if expired { bold } else { regular })
                    }
                    Icon(if open { "chevron.up" } else { "chevron.down" }, size: if open { 16 } else { 14 }, decorative: true)
                    Progress(seconds as f64 / 900.0)
                    for chip in chips {
                        Card(background: if !chip.chosen { clear } else if chip.water { warning } else { primary }) {
                            Text(chip.label)
                        }
                    }
                }
            }
        },
        Some(&theme_dir),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let kotlin = kotlin(&screen);
    for expected in [
        "(if (store.expired) Tokens.error else Tokens.primary)",
        ".border((if (!store.expired) 2.dp else 1.dp),",
        "vertical = (if (store.modalIsX) 16.dp else 18.dp)",
        ".shadow((if (store.exprSecondsLe0) 2.dp else 0.dp),",
        "fontWeight = (if (store.expired) FontWeight.Bold else FontWeight.Normal),",
        "imageVector = (if (store.open) Icons.Filled.KeyboardArrowUp else Icons.Filled.KeyboardArrowDown),",
        "Modifier.size((if (store.open) 16.dp else 14.dp))",
        "(if (!chip.chosen) Tokens.clear else (if (chip.water) Tokens.warning else Tokens.primary))",
        "store.exprSecondsAsF64Over900",
    ] {
        assert!(kotlin.contains(expected), "Kotlin lacks {expected}:\n{kotlin}");
    }
    let swift = twinui_dsl::swift::emit(&screen);
    for expected in [
        "(store.expired ? Tokens.error : Tokens.primary)",
        ".fontWeight((store.expired ? Font.Weight.bold : Font.Weight.regular))",
        "Image(systemName: (store.open ? \"chevron.up\" : \"chevron.down\"))",
        ".frame(width: (store.open ? 16 : 14), height: (store.open ? 16 : 14))",
        "(!chip.chosen ? Tokens.clear : (chip.water ? Tokens.warning : Tokens.primary))",
    ] {
        assert!(swift.contains(expected), "Swift lacks {expected}:\n{swift}");
    }
    let rust = twinui_dsl::rust::emit(&screen).to_string();
    assert!(rust.contains("fn expr_seconds_as_f64_over_900 (& self) -> f64"), "{rust}");
    assert!(rust.contains(":: twinui :: __private :: ViewNumber :: view_number (& (seconds as f64 / 900.0))"), "{rust}");
    let _ = std::fs::remove_dir_all(theme_dir);
}

/// Each branch is checked as the attribute's own value.
#[test]
fn a_chosen_values_branches_are_checked() {
    let message = errors(quote! {
        struct S { late: bool }
        view { Text("x", weight: if late { heavy } else { bold }) }
    });
    assert!(message.contains("`weight:` is one of: regular, medium, semibold, bold"), "{message}");
    let message = errors(quote! {
        struct S { late: bool }
        view { Icon(if late { "chevron.up" } else { "chevron.sideways" }, decorative: true) }
    });
    assert!(message.contains("no icon \"chevron.sideways\""), "{message}");
    let message = errors(quote! {
        struct S { late: bool }
        view { Text("x", weight: if lat { bold } else { regular }) }
    });
    assert!(message.contains("no bool field or method `lat`; did you mean `late`?"), "{message}");
}

/// A String list's row expressions: its rows become records, the item their `value`.
#[test]
fn a_string_lists_row_expressions_make_its_rows_records() {
    let screen = twinui_dsl::parse_screen(
        quote! {
            struct S { words: Vec<String> }
            view { Column { for word in words { Text(word) Text(word.len()) } } }
        },
        None,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let kotlin = kotlin(&screen);
    assert!(kotlin.contains("text = word.value"), "{kotlin}");
    assert!(kotlin.contains("text = word.exprWordLen"), "{kotlin}");
    let rust = twinui_dsl::rust::emit(&screen).to_string();
    assert!(rust.contains("SWordsRow { value : :: std :: clone :: Clone :: clone (item) , expr_word_len : self . expr_word_len (item , index) , }"), "{rust}");
}
