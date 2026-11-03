//! The SwiftUI and Compose generated for the Notes example, held to golden files.
//! `TWINUI_BLESS=1 cargo test -p twinui-dsl` rewrites them after an intended change.

use std::path::{Path, PathBuf};

use syn::visit::Visit;

fn notes_screen() -> twinui_dsl::Screen {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/notes");
    let source = std::fs::read_to_string(root.join("src/lib.rs")).unwrap();
    let file = syn::parse_file(&source).unwrap();
    struct Find(Option<proc_macro2::TokenStream>);
    impl<'a> Visit<'a> for Find {
        fn visit_item_macro(&mut self, item: &'a syn::ItemMacro) {
            // The first: Notes (the file also has NoteDetail).
            if self.0.is_none() && item.mac.path.segments.last().is_some_and(|s| s.ident == "screen") {
                self.0 = Some(item.mac.tokens.clone());
            }
        }
    }
    let mut find = Find(None);
    find.visit_file(&file);
    // With the manifest directory, so the shader is validated as the proc macro does.
    twinui_dsl::parse_screen(find.0.expect("a screen! in the example"), Some(&root)).unwrap()
}

fn golden(name: &str, actual: &str) {
    let path: PathBuf = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden").join(name);
    if std::env::var_os("TWINUI_BLESS").is_some() {
        std::fs::write(&path, actual).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&path).unwrap_or_default();
    assert!(expected == actual, "{name} differs from the golden file; rerun with TWINUI_BLESS=1 if intended\n\n{actual}");
}

#[test]
fn notes_swiftui() {
    golden("NotesScreen.swift", &twinui_dsl::swift::emit(&notes_screen()));
}

#[test]
fn notes_compose() {
    let options = twinui_dsl::KotlinOptions {
        package: "dev.twinui.notes".into(),
        bindings_package: "dev.twinui.notes.core".into(),
        library: "notes_core".into(),
    };
    golden("NotesScreen.kt", &twinui_dsl::kotlin::emit(&notes_screen(), &options));
}

#[test]
fn notes_model_exports_only_what_the_view_uses() {
    let screen = notes_screen();
    let fields: Vec<_> = screen.fields.iter().map(|f| (f.name.to_string(), f.writable)).collect();
    assert_eq!(fields, [("draft".into(), true), ("notes".into(), false), ("paused".into(), true)]);
    let getters: Vec<_> = screen.getters.iter().map(|g| g.name.to_string()).collect();
    assert_eq!(getters, ["has_notes", "summary", "latest", "status_line"]);
    let actions: Vec<_> = screen.actions.iter().map(|a| (a.name.to_string(), a.with_index)).collect();
    let expected = [("add", false), ("remove", true), ("open_latest", false), ("open", true), ("clear", false), ("appeared", false), ("remind", false), ("focus", false), ("stop_focus", false), ("call", false)];
    assert_eq!(actions, expected.map(|(n, i)| (n.to_string(), i)));
    assert_eq!(screen.canvases.len(), 1);
}

#[test]
fn options_and_numbers_show_as_text() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { nickname: Option<String>, count: i32, ratio: f64, rows: Vec<Row> }
            struct Row { label: String, hint: Option<String>, score: i32 }
            view {
                Column {
                    Text(nickname) Text(count) Text(ratio)
                    List(rows) |row| { Text(row.label) Text(row.hint) Text(row.score) }
                }
            }
        },
        None,
    )
    .unwrap();
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    for expected in ["text = (store.nickname ?: \"\")", "text = store.count.toString()", "text = store.ratio.toString()", "text = row.label", "text = (row.hint ?: \"\")", "text = row.score.toString()", "import b.Row", "var rows: List<Row>"] {
        assert!(kotlin.contains(expected), "Kotlin lacks {expected}:\n{kotlin}");
    }
    let swift = twinui_dsl::swift::emit(&screen);
    for expected in ["Text(store.nickname ?? \"\")", "Text(String(store.count))", "Text(row.label)", "Text(row.hint ?? \"\")", "Text(String(row.score))", "private(set) var rows: [Row]"] {
        assert!(swift.contains(expected), "Swift lacks {expected}:\n{swift}");
    }
}

#[test]
fn an_optional_component_parameter_left_out_drops_its_attribute() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { name: String, bio: String }
            component Line(words, lines?) {
                Text(words, lines: lines)
            }
            view {
                Column {
                    Line(words: name)
                    Line(words: bio, lines: 3)
                }
            }
        },
        None,
    )
    .unwrap();
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    assert_eq!(kotlin.matches("maxLines = 3").count(), 1, "{kotlin}");
    assert_eq!(kotlin.matches("maxLines").count(), 1, "{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    assert_eq!(swift.matches(".lineLimit(3)").count(), 1, "{swift}");
}

#[test]
fn a_card_draws_a_dashed_border_and_a_progress_sweep() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { started: bool }
            impl S { fn elapsed(&self) -> f64 { 0.25 } }
            view {
                Column {
                    Card(size: 120, radius: 60, border_width: 2, border_style: dashed, padding: 0) { Text("📷") }
                    Card(progress: elapsed, padding: 8) { Text("Searching") }
                }
            }
        },
        None,
    )
    .unwrap();
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    for expected in [
        ".then(dev.twinui.runtime.TwinDraw.dashedBorder(2.dp, MaterialTheme.colorScheme.outlineVariant, RoundedCornerShape(60.dp)))",
        ".then(dev.twinui.runtime.TwinDraw.sweep(store.elapsed.toFloat(), MaterialTheme.colorScheme.primary))",
    ] {
        assert!(kotlin.contains(expected), "Kotlin lacks {expected}:\n{kotlin}");
    }
    // The dashed card has no solid border; the other keeps its own.
    assert_eq!(kotlin.matches(".border(").count(), 1, "{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    for expected in [
        ".overlay(RoundedRectangle(cornerRadius: 60).strokeBorder(Color(.separator), style: StrokeStyle(lineWidth: 2, dash: [6, 6])))",
        "GeometryReader { g in Color.accentColor.frame(width: g.size.width * min(max(store.elapsed, 0), 1)) }",
    ] {
        assert!(swift.contains(expected), "Swift lacks {expected}:\n{swift}");
    }
    assert_eq!(swift.matches("lineWidth: 1))").count(), 1, "{swift}");
}

#[test]
fn a_scroll_sets_a_field_while_scrolled() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { scrolled: bool }
            view {
                Column {
                    Scroll { Text("Long") }
                    if !scrolled { Text("Scroll for more") }
                }
            }
        },
        None,
    );
    // Without `scrolled:`, nothing binds it.
    assert!(screen.is_ok());
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { scrolled: bool }
            view {
                Column {
                    Scroll(scrolled: scrolled) { Text("Long") }
                    if !scrolled { Text("Scroll for more") }
                }
            }
        },
        None,
    )
    .unwrap();
    assert_eq!(screen.fields.iter().map(|f| (f.name.to_string(), f.writable)).collect::<Vec<_>>(), [("scrolled".to_string(), true)]);
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    for expected in [
        "val scrolledScroll = rememberScrollState()",
        "LaunchedEffect(scrolledScroll) { androidx.compose.runtime.snapshotFlow { scrolledScroll.value > 10 }.collect { store.model.setScrolled(it) } }",
        ".verticalScroll(scrolledScroll)",
    ] {
        assert!(kotlin.contains(expected), "Kotlin lacks {expected}:\n{kotlin}");
    }
    let swift = twinui_dsl::swift::emit(&screen);
    for expected in [
        ".twinScrolled(Binding(get: { store.scrolled }, set: { store.model.setScrolled(value: $0) }), in: \"scrolled\")",
        ".coordinateSpace(name: \"scrolled\")",
    ] {
        assert!(swift.contains(expected), "Swift lacks {expected}:\n{swift}");
    }
}

#[test]
fn comparisons_and_assignments_become_model_methods() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { role: String, notes: String }
            component Chip(words, chosen, tap) {
                if chosen {
                    Button(words, action: tap, style: prominent)
                } else {
                    Button(words, action: tap, style: plain)
                }
            }
            view {
                Column {
                    Chip(words: "Family", chosen: role == "family", tap: set(role, "family"))
                    Chip(words: "Primary", chosen: role == "primary_caregiver", tap: set(role, "primary_caregiver"))
                    // The same comparison again is the same method.
                    if role == "family" { Text("Family") }
                    Card(enabled: role == "family", action: set(role, "")) { Text(notes) }
                }
            }
        },
        None,
    )
    .unwrap();
    let getters: Vec<_> = screen.getters.iter().map(|g| g.name.to_string()).collect();
    assert_eq!(getters, ["role_is_family", "role_is_primary_caregiver"]);
    let actions: Vec<_> = screen.actions.iter().map(|a| a.name.to_string()).collect();
    assert_eq!(actions, ["set_role_to_family", "set_role_to_primary_caregiver", "set_role_to_empty"]);
    // `role` itself isn't shown, so it isn't exported.
    let fields: Vec<_> = screen.fields.iter().map(|f| f.name.to_string()).collect();
    assert_eq!(fields, ["notes"]);

    // Rust compares and assigns; the platforms only call.
    let rust = twinui_dsl::rust::emit(&screen).to_string();
    for expected in [
        "pub fn role_is_family (& self) -> bool { self . read (| state | state . role == \"family\") }",
        "pub fn set_role_to_family (& self) { self . write (| state | state . role = :: std :: string :: String :: from (\"family\")) ; }",
        "role_is_family : state . role == \"family\" ,",
    ] {
        assert!(rust.contains(expected), "Rust lacks {expected}:\n{rust}");
    }
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    for expected in ["var roleIsFamily: Boolean by mutableStateOf(model.roleIsFamily())", "if (store.roleIsFamily)", "store.model.setRoleToFamily()", "store.model.setRoleToEmpty()"] {
        assert!(kotlin.contains(expected), "Kotlin lacks {expected}:\n{kotlin}");
    }
    let swift = twinui_dsl::swift::emit(&screen);
    for expected in ["private(set) var roleIsFamily: Bool", "if store.roleIsFamily", "store.model.setRoleToFamily()"] {
        assert!(swift.contains(expected), "Swift lacks {expected}:\n{swift}");
    }
}

#[test]
fn a_held_record_is_bound_field_by_field() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { form: Form, opened_as: Form, rows: Vec<Row> }
            struct Form { name: String, notify: bool, role: String }
            struct Row { label: String }
            view {
                Column {
                    TextField(form.name)
                    Text(form.name)
                    Toggle("Notify", bind: form.notify)
                    if form.notify { Text("On") }
                    Button("Family", action: set(form.role, "family"))
                    if form.role == "family" { Text("Family") }
                    List(rows) |row| { Text(row.label) }
                }
            }
        },
        None,
    )
    .unwrap();
    let fields: Vec<_> = screen.fields.iter().map(|f| (f.name.to_string(), f.writable)).collect();
    assert_eq!(fields, [("form_name".into(), true), ("form_notify".into(), true), ("rows".into(), false)]);
    assert_eq!(screen.getters.iter().map(|g| g.name.to_string()).collect::<Vec<_>>(), ["form_role_is_family"]);
    assert_eq!(screen.actions.iter().map(|a| a.name.to_string()).collect::<Vec<_>>(), ["set_form_role_to_family"]);

    let rust = twinui_dsl::rust::emit(&screen).to_string();
    for expected in [
        // The form stays in Rust, comparable with `==`; a listed record is still a UniFFI one.
        "# [derive (Clone , PartialEq , Debug , Default)] struct Form",
        "# [derive (:: uniffi :: Record , Clone , PartialEq , Debug)] struct Row",
        "pub fn form_name (& self) -> :: std :: string :: String { self . read (| state | :: std :: clone :: Clone :: clone (& state . form . name)) }",
        "pub fn set_form_name (& self , value : :: std :: string :: String) { self . write (| state | state . form . name = value) ; }",
        "form_role_is_family : state . form . role == \"family\" ,",
        "state . form . role = :: std :: string :: String :: from (\"family\")",
    ] {
        assert!(rust.contains(expected), "Rust lacks {expected}:\n{rust}");
    }
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    assert!(kotlin.contains("import b.Row") && !kotlin.contains("import b.Form"), "{kotlin}");
    for expected in ["store.model.setFormName(", "store.formNotify", "store.model.setFormRoleToFamily()"] {
        assert!(kotlin.contains(expected), "Kotlin lacks {expected}:\n{kotlin}");
    }
}

#[test]
fn a_modal_can_keep_taps_outside() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { open: bool }
            impl S { fn close(&mut self) {} }
            view {
                Column {
                    Modal(shown: open, on_dismiss: close, scrim: card, dismiss_outside: false) { Text("Kept") }
                    Modal(shown: open, on_dismiss: close, dismiss_outside: false) { Text("Plain") }
                }
            }
        },
        // Notes' theme.toml, for the scrim's color.
        Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/notes")),
    )
    .unwrap();
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    assert!(kotlin.contains("background(Tokens.card).pointerInput(Unit) { detectTapGestures { } }"), "{kotlin}");
    assert!(!kotlin.contains("indication = null) { store.model.close() }"), "{kotlin}");
    assert!(kotlin.contains("DialogProperties(usePlatformDefaultWidth = false, dismissOnClickOutside = false)"), "{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    assert!(swift.contains(".onTapGesture {  }") && !swift.contains(".onTapGesture { store.model.close() }"), "{swift}");
}

#[test]
fn lifecycle_hooks_go_to_the_runtime_in_one_call() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { n: i32 }
            impl S { fn load(&mut self) {} fn shown(&mut self) {} fn hidden(&mut self) {} fn tick(&mut self) {} }
            view(on_enter: load, on_start: shown, on_stop: hidden, every_second: tick) { Text(n) }
        },
        None,
    )
    .unwrap();
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    let call = "TwinScreenLifecycle(\n        route = \"S\",\n        onEnter = { store.model.load() },\n        onStart = { store.model.shown() },\n        onStop = { store.model.hidden() },\n        onTick = { store.model.tick() },\n    )";
    assert!(kotlin.contains(call), "{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    let modifier = ".twinLifecycle(\n                route: \"S\",\n                onEnter: { store.model.load() },\n                onStart: { store.model.shown() },\n                onStop: { store.model.hidden() },\n                onTick: { store.model.tick() }\n            )";
    assert!(swift.contains(modifier), "{swift}");
}
