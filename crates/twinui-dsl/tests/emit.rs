//! The SwiftUI and Compose generated for the Notes example, held to golden files.
//! `TWINUI_BLESS=1 cargo test -p twinui-dsl` rewrites them after an intended change.

mod common;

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
    assert_eq!(fields, [("draft".into(), true), ("notes".into(), false), ("paused".into(), true), ("focus_minutes".into(), true), ("alarms_off".into(), false)]);
    let getters: Vec<_> = screen.getters.iter().map(|g| g.name.to_string()).collect();
    assert_eq!(getters, ["has_notes", "summary", "latest", "status_line", "focus_words"]);
    let actions: Vec<_> = screen.actions.iter().map(|a| (a.name.to_string(), a.with_index)).collect();
    let expected = [("add", false), ("remove", true), ("open_latest", false), ("open", true), ("clear", false), ("check_alarms", false), ("allow_alarms", false), ("notification_settings", false), ("remind", false), ("focus", false), ("stop_focus", false), ("pick_number", false), ("call", false)];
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
    // Rust writes the numbers (decision D10c), as it does an expression's: a String getter, or
    // for a row, a field of the list's row record.
    for expected in ["text = (store.nickname ?: \"\")", "text = store.exprCount", "text = store.exprRatio", "text = row.label", "text = (row.hint ?: \"\")", "text = row.exprRowScore", "import b.SRowsRow", "var rows: List<SRowsRow> by mutableStateOf(emptyList())"] {
        assert!(kotlin.contains(expected), "Kotlin lacks {expected}:\n{kotlin}");
    }
    let swift = twinui_dsl::swift::emit(&screen);
    for expected in ["Text(store.nickname ?? \"\")", "Text(store.exprCount)", "Text(row.label)", "Text(row.hint ?? \"\")", "Text(row.exprRowScore)", "private(set) var rows: [SRowsRow]"] {
        assert!(swift.contains(expected), "Swift lacks {expected}:\n{swift}");
    }
    let rust = twinui_dsl::rust::emit(&screen).to_string();
    for expected in [
        "fn expr_count (& self) -> :: std :: string :: String",
        ":: twinui :: __private :: ViewText :: view_text (& (count))",
        "fn expr_row_score (& self , row : & Row , _ : usize) -> :: std :: string :: String",
        "pub struct SRowsRow { pub label : :: std :: string :: String , pub hint : :: std :: option :: Option < :: std :: string :: String > , pub score : i32 , pub expr_row_score : :: std :: string :: String , }",
    ] {
        assert!(rust.contains(expected), "Rust lacks {expected}:\n{rust}");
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
                    Card(frame: 120, radius: 60, border_width: 2, border_style: dashed, padding: 0) { Text("📷") }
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
                    Chip(words: "Editor", chosen: role == "editor", tap: set(role, "editor"))
                    Chip(words: "Owner", chosen: role == "owner", tap: set(role, "owner"))
                    // The same comparison again is the same method.
                    if role == "editor" { Text("Editor") }
                    Card(enabled: role == "editor", action: set(role, "")) { Text(notes) }
                }
            }
        },
        None,
    )
    .unwrap();
    let getters: Vec<_> = screen.getters.iter().map(|g| g.name.to_string()).collect();
    assert_eq!(getters, ["role_is_editor", "role_is_owner"]);
    let actions: Vec<_> = screen.actions.iter().map(|a| a.name.to_string()).collect();
    assert_eq!(actions, ["set_role_to_editor", "set_role_to_owner", "set_role_to_empty"]);
    // `role` itself isn't shown, so it isn't exported.
    let fields: Vec<_> = screen.fields.iter().map(|f| f.name.to_string()).collect();
    assert_eq!(fields, ["notes"]);

    // Rust compares and assigns; the platforms only call.
    let rust = twinui_dsl::rust::emit(&screen).to_string();
    for expected in [
        "self . __twinui_read (| state | state . role == \"editor\") }",
        "self . __twinui_write (| state | state . role = :: std :: string :: String :: from (\"editor\")) ; }",
        "state . role == \"editor\" } ,",
    ] {
        assert!(rust.contains(expected), "Rust lacks {expected}:\n{rust}");
    }
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    for expected in ["var roleIsEditor: Boolean by mutableStateOf(model.roleIsEditor())", "if (store.roleIsEditor)", "store.model.setRoleToEditor()", "store.model.setRoleToEmpty()"] {
        assert!(kotlin.contains(expected), "Kotlin lacks {expected}:\n{kotlin}");
    }
    let swift = twinui_dsl::swift::emit(&screen);
    for expected in ["private(set) var roleIsEditor: Bool", "if store.roleIsEditor", "store.model.setRoleToEditor()"] {
        assert!(swift.contains(expected), "Swift lacks {expected}:\n{swift}");
    }
}

#[test]
fn a_held_record_is_bound_field_by_field() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { form: Form, opened_as: Form, rows: Vec<Row> }
            struct Form { title: String, pinned: bool, tag: String }
            struct Row { label: String }
            view {
                Column {
                    TextField(form.title)
                    Text(form.title)
                    Toggle("Pinned", bind: form.pinned)
                    if form.pinned { Text("On") }
                    Button("Editor", action: set(form.tag, "editor"))
                    if form.tag == "editor" { Text("Editor") }
                    List(rows) |row| { Text(row.label) }
                }
            }
        },
        None,
    )
    .unwrap();
    let fields: Vec<_> = screen.fields.iter().map(|f| (f.name.to_string(), f.writable)).collect();
    assert_eq!(fields, [("form_title".into(), true), ("form_pinned".into(), true), ("rows".into(), false)]);
    assert_eq!(screen.getters.iter().map(|g| g.name.to_string()).collect::<Vec<_>>(), ["form_tag_is_editor"]);
    assert_eq!(screen.actions.iter().map(|a| a.name.to_string()).collect::<Vec<_>>(), ["set_form_tag_to_editor"]);

    let rust = twinui_dsl::rust::emit(&screen).to_string();
    for expected in [
        // The form stays in Rust, comparable with `==`; a listed record is still a UniFFI one.
        "# [derive (Clone , PartialEq , Debug , Default)] struct Form",
        "# [derive (:: uniffi :: Record , Clone , PartialEq , Debug)] struct Row",
        "pub fn form_title (& self) -> :: std :: string :: String { self . __twinui_read (| state | :: std :: clone :: Clone :: clone (& state . form . title)) }",
        "pub fn set_form_title (& self , value : :: std :: string :: String) { self . __twinui_write (| state | state . form . title = value) ; }",
        "state . form . tag == \"editor\" } ,",
        "state . form . tag = :: std :: string :: String :: from (\"editor\")",
    ] {
        assert!(rust.contains(expected), "Rust lacks {expected}:\n{rust}");
    }
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    assert!(kotlin.contains("import b.Row") && !kotlin.contains("import b.Form"), "{kotlin}");
    for expected in ["store.model.setFormTitle(", "store.formPinned", "store.model.setFormTagToEditor()"] {
        assert!(kotlin.contains(expected), "Kotlin lacks {expected}:\n{kotlin}");
    }
}

#[test]
fn a_modal_can_keep_taps_outside() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { open: bool }
            impl S { fn hide(&mut self) {} }
            view {
                Column {
                    Modal(shown: open, on_dismiss: hide, scrim: surface, dismiss_outside: false) { Text("Kept") }
                    Modal(shown: open, on_dismiss: hide, dismiss_outside: false) { Text("Plain") }
                }
            }
        },
        // Notes' theme.toml, for the scrim's color.
        Some(&std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples/notes")),
    )
    .unwrap();
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    assert!(kotlin.contains("background(Tokens.surface).pointerInput(Unit) { detectTapGestures { } }"), "{kotlin}");
    assert!(!kotlin.contains("indication = null) { store.model.hide() }"), "{kotlin}");
    assert!(kotlin.contains("DialogProperties(usePlatformDefaultWidth = false, dismissOnClickOutside = false)"), "{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    assert!(swift.contains(".onTapGesture {  }") && !swift.contains(".onTapGesture { store.model.hide() }"), "{swift}");
}

/// A WebP asset is a drawable on Android, as a PNG is; on iOS, which drops a WebP from an asset
/// catalog, UIKit loads it from the bundle (the CLI ships it there).
#[test]
fn a_webp_asset_loads_from_the_bundle_on_ios() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S {}
            view {
                Column {
                    Image(asset: "logo.webp", decorative: true, size: 180)
                    Image(asset: "badge.png", decorative: true)
                }
            }
        },
        None,
    )
    .unwrap();
    let (kotlin, swift) = emit_both(&screen);
    for drawable in ["painterResource(R.drawable.twin_asset_logo)", "painterResource(R.drawable.twin_asset_badge)"] {
        assert!(kotlin.contains(drawable), "{drawable} in {kotlin}");
    }
    assert!(swift.contains("Image(uiImage: UIImage(named: \"twin_asset_logo.webp\") ?? UIImage())\n"), "{swift}");
    assert!(swift.contains("Image(\"twin_asset_badge\")\n"), "{swift}");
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

/// Every screen of every example and of the test-only app (tests/big-app), checked as the CLI
/// does (with its theme and components).
fn every_screen() -> Vec<twinui_dsl::Screen> {
    common::apps().iter().flat_map(|app| common::screens(app)).collect()
}

/// The split pieces put back where they're called: `call` finds a call's name on a line, and
/// `piece` a piece's name and the lines of its body from its first line.
fn inline_pieces(source: &str, call: impl Fn(&str) -> Option<String>, piece: impl Fn(&str) -> Option<String>, body_indent: usize) -> String {
    let lines: Vec<&str> = source.lines().collect();
    // Each piece's body, without its own indentation.
    let mut bodies = std::collections::HashMap::new();
    let mut kept = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        if let Some(name) = piece(lines[i]) {
            // Its comment and annotations went into `kept` before it: drop them.
            while kept.last().is_some_and(|l: &&str| l.starts_with("/**") || l.starts_with("///") || l.starts_with('@')) {
                kept.pop();
            }
            if kept.last() == Some(&"") {
                kept.pop();
            }
            let pad = "    ".repeat(body_indent);
            let mut body = Vec::new();
            i += 1;
            while lines[i] != "}" {
                // (Swift's `    }` closing `var body` has less: it goes.)
                if let Some(line) = lines[i].strip_prefix(pad.as_str()) {
                    body.push(line.to_string());
                } else if lines[i].is_empty() {
                    body.push(String::new());
                }
                i += 1;
            }
            bodies.insert(name, body);
        } else {
            kept.push(lines[i]);
        }
        i += 1;
    }
    fn expand(line: &str, call: &dyn Fn(&str) -> Option<String>, bodies: &std::collections::HashMap<String, Vec<String>>, out: &mut String) {
        match call(line) {
            Some(name) => {
                let indent = &line[..line.len() - line.trim_start().len()];
                for body_line in &bodies[&name] {
                    if body_line.is_empty() {
                        out.push('\n');
                    } else {
                        expand(&format!("{indent}{body_line}"), call, bodies, out);
                    }
                }
            }
            None => {
                out.push_str(line);
                out.push('\n');
            }
        }
    }
    let mut out = String::new();
    for line in kept {
        expand(line, &call, &bodies, &mut out);
    }
    out
}

/// A screen in Compose and SwiftUI, a piece of it moved out from `lines` lines, and no runs cut.
fn split_from(screen: &twinui_dsl::Screen, lines: usize) -> (String, String) {
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let mut lowered = twinui_dsl::lower::lower(screen);
    lowered.split_at = lines;
    lowered.budget = usize::MAX;
    (twinui_dsl::kotlin::print(&lowered, &options), twinui_dsl::swift::print(&lowered))
}

/// Splitting a screen into pieces and runs changes only where its code is: with every piece put
/// back, it's the screen emitted whole, so the same UI and the same test IDs (Maestro's flows find
/// them). And no piece, nor what's left of the screen, is big. Every screen is cut where twinui
/// cuts it and at smaller sizes too, down to every element that may move, so each kind of
/// element, row and branch is a piece somewhere; and into runs alone, down to runs of one
/// element, in components' functions too.
#[test]
fn split_screens_are_the_whole_screens_cut_up() {
    use twinui_dsl::lower::{ART_LIMIT, PART_BUDGET, SPLIT_LINES};
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    // Where it's cut (lines, weight); then, for each, the pieces and (Compose's, SwiftUI's) pieces
    // out of rows.
    let cut_at = [(SPLIT_LINES, PART_BUDGET), (20, PART_BUDGET), (10, PART_BUDGET), (5, PART_BUDGET), (1, PART_BUDGET), (usize::MAX, 500), (usize::MAX, 1)];
    let mut cuts = [(0, (0, 0)); 7];
    let screens = every_screen();
    for (screen, cut) in screens.iter().flat_map(|screen| (0..cut_at.len()).map(move |cut| (screen, cut))) {
        let ((split_at, budget), (pieces, row_pieces)) = (cut_at[cut], &mut cuts[cut]);
        let name = screen.name.to_string();
        let mut lowered = twinui_dsl::lower::lower(screen);
        (lowered.split_at, lowered.budget) = (usize::MAX, usize::MAX);
        let (whole_kt, whole_swift) = (twinui_dsl::kotlin::print(&lowered, &options), twinui_dsl::swift::print(&lowered));
        (lowered.split_at, lowered.budget) = (split_at, budget);
        let (split_kt, split_swift) = (twinui_dsl::kotlin::print(&lowered, &options), twinui_dsl::swift::print(&lowered));
        let swift_with_parts = split_swift.clone();

        let part = format!("{name}Part");
        // A call on a line of its own: the piece's name, and the rest of its arguments (a row's
        // locals, or nothing).
        let called = |line: &str, store: &str| -> Option<(String, String)> {
            let (called, args) = line.trim().strip_suffix(')')?.split_once('(')?;
            let rest = args.strip_prefix(store)?;
            called.starts_with(&part).then(|| (called.to_string(), rest.to_string()))
        };
        let kt_call = |line: &str| called(line, "store").map(|(name, _)| name);
        let kt_piece = |line: &str| {
            let rest = line.strip_prefix("private fun ")?;
            let rest = rest.split_once('.').filter(|(receiver, _)| !receiver.contains('(')).map_or(rest, |(_, r)| r);
            let (piece, params) = rest.strip_suffix(") {")?.split_once('(')?;
            (piece.starts_with(&part) && params.starts_with(&format!("store: {name}Store"))).then(|| piece.to_string())
        };
        let inlined_kt = inline_pieces(&split_kt, kt_call, kt_piece, 1);
        if inlined_kt != whole_kt && std::env::var_os("SPLIT_DUMP").is_some() {
            std::fs::write("/tmp/split-inlined.kt", &inlined_kt).unwrap();
            std::fs::write("/tmp/split-whole.kt", &whole_kt).unwrap();
        }
        assert!(inlined_kt == whole_kt, "{name}, cut from {split_at} lines and {budget} code units: Compose");
        let swift_call = |line: &str| called(line, "store: store").map(|(name, _)| name);
        // (A component with children is a View of its own too, but not a piece: it stays.)
        let swift_piece = |line: &str| line.strip_prefix("private struct ")?.strip_suffix(": View {").filter(|n| n.starts_with(&part)).map(str::to_string);
        // Swift's piece starts with its properties and a blank line before its body.
        let mut properties = false;
        let split_swift: String = split_swift
            .lines()
            .filter(|line| {
                properties |= swift_piece(line).is_some();
                let keep = !properties || swift_piece(line).is_some();
                properties &= *line != "    var body: some View {";
                keep
            })
            .map(|line| format!("{line}\n"))
            .collect();
        let inlined = inline_pieces(&split_swift, swift_call, swift_piece, 2);
        if inlined != whole_swift && std::env::var_os("SPLIT_DUMP").is_some() {
            std::fs::write("/tmp/split-inlined.swift", &inlined).unwrap();
            std::fs::write("/tmp/split-whole.swift", &whole_swift).unwrap();
            std::fs::write("/tmp/split-split.swift", &split_swift).unwrap();
        }
        assert!(inlined == whole_swift, "{name}, cut from {split_at} lines and {budget} code units: SwiftUI");

        // What moved out of a row, on each platform (their lines differ, so their cuts do too).
        let row_calls = |code: &str, store: &str| code.lines().filter_map(|l| called(l, store)).filter(|(_, rest)| !rest.is_empty()).count();
        row_pieces.0 += row_calls(&split_kt, "store");
        row_pieces.1 += row_calls(&swift_with_parts, "store: store");

        *pieces += split_kt.lines().filter_map(kt_piece).count();
        // Where twinui cuts, no composable weighs more than the budget and an element's own
        // weight, and what's left of the screen's own composable is small too, the gallery's long
        // run of small elements (its Scroll holds some 200) cut into runs. Not Notes': its List
        // header holds some 20 small ones, which Compose compiles into a lambda of its own
        // (4,938 code units), under the budget.
        if (split_at, budget) == cut_at[0] {
            for (function, weight) in twinui_dsl::kotlin::print_weighed(&lowered, &options).1 {
                assert!(weight <= PART_BUDGET + 1_000 && weight < ART_LIMIT, "{name}: {function} weighs {weight}");
            }
        }
        if (split_at, budget) == cut_at[0] && name != "Notes" {
            let screen_fn = split_kt.split(&format!("fun {name}Screen(")).nth(1).unwrap().split("\n}\n").next().unwrap();
            assert!(screen_fn.lines().count() < 150, "{name}Screen is {} lines", screen_fn.lines().count());
        }
    }
    // Where twinui cuts: the big screens (tests/big-app's) into many pieces, and Event's big rows
    // (a session is over 200 lines) into pieces that take its locals.
    let (pieces, rows) = cuts[0];
    assert!(pieces >= 36 && rows.0 >= 6 && rows.1 >= 6, "cut from {:?}: {pieces} pieces, {rows:?} out of rows", cut_at[0]);
    // Cut into runs alone, down to runs of one element.
    assert!(cuts[5].0 >= 100 && cuts[6].0 >= 1000, "cut into runs: {} at 500 code units, {} at 1", cuts[5].0, cuts[6].0);
    // At a line, every element that may move is a piece, in every screen.
    let (pieces, rows) = cuts[4];
    assert!(pieces >= 900 && rows.0 >= 130 && rows.1 >= 130, "cut from 1 line: {pieces} pieces, {rows:?} out of rows");
}

/// A big row's pieces take what they read of its locals, nested rows' too, around a component
/// with children and its slot, and each has the scope it sits in (`weight` needs a RowScope).
#[test]
fn a_rows_pieces_take_its_locals() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { notes: Vec<Note>, tags: Vec<String>, moved: Vec<Note> }
            struct Note { words: String, done: bool }
            impl S {
                fn remove(&mut self, index: u32) {}
                fn drop_tag(&mut self, index: u32) {}
                fn shift(&mut self, from: u32, to: u32) {}
            }
            component Section(heading) { Card { Text(heading) children } }
            view {
                Column {
                    List(notes) |note, index| {
                        Row(fill: true) {
                            Text(note.words, fill: true)
                            if note.done {
                                Button("Remove", action: remove(index))
                            }
                        }
                    }
                    for tag, at in tags {
                        Section(heading: tag) {
                            Text(tag)
                            for other, place in tags {
                                Text(other, action: drop_tag(at))
                                Text(other, action: drop_tag(place))
                            }
                        }
                    }
                    for note, index in moved, reorder: shift {
                        Text(note.words, fill: true)
                    }
                }
            }
        },
        None,
    )
    .unwrap();
    let (kt, swift) = split_from(&screen, 1);
    for piece in [
        "private fun RowScope.SPart1(store: SStore, note: Note) {",
        "SPart1(store, note)",
        "private fun RowScope.SPart4(store: SStore, note: Note, index: Int) {",
        "SPart4(store, note, index)",
        "private fun ColumnScope.SPart9(store: SStore, at: Int, other: String) {",
        "SPart9(store, at, other)",
        "private fun ColumnScope.SPart10(store: SStore, other: String, place: Int) {",
        "SPart10(store, other, place)",
    ] {
        assert!(kt.contains(piece), "{piece} in\n{kt}");
    }
    assert!(kt.contains("private fun ColumnScope.SPart"), "{kt}");
    for piece in ["var note: Note", "var index: Int", "var tag: String", "var other: String", "(store: store, at: at, other: other)"] {
        assert!(swift.contains(piece), "{piece} in\n{swift}");
    }
}

/// A screen with one component that takes children, used twice and inside a row.
fn sections_screen() -> twinui_dsl::Screen {
    twinui_dsl::parse_screen(
        quote::quote! {
            struct S { open: String, name: String, notes: Vec<Note> }
            struct Note { words: String, done: bool }
            impl S {
                fn toggle_a(&mut self) {}
                fn toggle_b(&mut self) {}
                fn tick(&mut self, index: u32) {}
            }
            component Section(symbol, heading, tag, tap, shown) {
                Card(padding: 0, gap: 0) {
                    Card(action: tap, id: tag, padding: 16) {
                        Row(gap: 8) {
                            Icon(symbol, size: 16, decorative: true)
                            Text(heading, weight: bold)
                        }
                    }
                    if shown {
                        Column(padding: 16) { children }
                    }
                }
            }
            view {
                Column {
                    Section(symbol: "person.fill", heading: t("s:a"), tag: "section-a", tap: toggle_a, shown: open == "a") {
                        Text(name)
                    }
                    Section(symbol: "flag.fill", heading: "B", tag: "section-b", tap: toggle_b, shown: open == "b") {
                        Text("Bee")
                        for note, index in notes {
                            Section(symbol: "checkmark", heading: note.words, tag: "note", tap: tick(index), shown: note.done) {
                                Text(note.words)
                            }
                        }
                    }
                }
            }
        },
        None,
    )
    .unwrap()
}

fn screen_uses_extended_icons() -> bool {
    sections_screen().uses_extended_icons()
}

fn emit_both(screen: &twinui_dsl::Screen) -> (String, String) {
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    (twinui_dsl::kotlin::emit(screen, &options), twinui_dsl::swift::emit(screen))
}

#[test]
fn a_component_with_children_is_a_function_of_its_own() {
    let (kotlin, swift) = emit_both(&sections_screen());
    // One composable for the uses whose words are passed (a translation, a row's field), one for
    // "B": a literal Text is a localized key in SwiftUI and a String isn't, so it stays written in.
    assert!(kotlin.contains("private fun ColumnScope.SSection(\n    store: SStore,\n    symbol: androidx.compose.ui.graphics.vector.ImageVector,\n    heading: String,\n    tag: String,\n    tap: () -> Unit,\n    shown: Boolean,\n    content: @Composable ColumnScope.() -> Unit,\n) {"), "{kotlin}");
    assert!(kotlin.contains("private fun ColumnScope.SSection2(") && !kotlin.contains("SSection3"), "{kotlin}");
    assert_eq!(kotlin.matches("SSection(\n").count(), 3, "defined once, called twice: {kotlin}");
    // An icon's symbol is passed too: Compose's ImageVector, SwiftUI's symbol name.
    assert!(kotlin.contains("symbol = Icons.Filled.Person,") && kotlin.contains("imageVector = symbol,") && !kotlin.contains("twinIcon"), "{kotlin}");
    assert!(swift.contains("symbol: \"checkmark\",") && swift.contains("Image(systemName: symbol)"), "{swift}");
    assert!(screen_uses_extended_icons(), "flag.fill, passed, is in Material's extended set");
    for passed in ["heading = translated(\"s:a\"),", "tap = { store.model.toggleA() },", "shown = store.openIsA,", "heading = note.words,", "tap = { store.model.tick(index.toUInt()) },", "shown = note.done,"] {
        assert!(kotlin.contains(passed), "{passed} in {kotlin}");
    }
    for inside in [".testTag(tag)", ".clickable(role = Role.Button) { tap() }", "if (shown) {", "text = heading,", "content()"] {
        assert!(kotlin.contains(inside), "{inside} in {kotlin}");
    }
    assert!(swift.contains("private struct SSection<Content: View>: View {"), "{swift}");
    assert!(swift.contains("init(store: SStore, symbol: String, heading: String, tag: String, tap: @escaping () -> Void, shown: Bool, @ViewBuilder content: () -> Content) {"), "{swift}");
    for inside in [".accessibilityIdentifier(tag)", "{ tap() }", "if shown {", "Text(heading)", "self.content = content()"] {
        assert!(swift.contains(inside), "{inside} in {swift}");
    }
    assert!(swift.contains("shown: note.done,\n") && swift.contains("content: {\n"), "{swift}");
}

#[test]
fn named_and_optional_slots() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { shown: bool, name: String }
            impl S { fn dismiss(&mut self) {} }
            component Dialog(title, open, top, foot?) {
                Modal(shown: open, on_dismiss: dismiss) {
                    Card {
                        top
                        Text(title)
                        children
                        foot
                    }
                }
            }
            view {
                Column {
                    Text(name)
                    Dialog(title: t("d:a"), open: shown) {
                        top { Icon("xmark", size: 12, decorative: true) }
                        Button("OK", action: dismiss)
                        foot { Text(name) }
                    }
                    Dialog(title: t("d:b"), open: !shown) {
                        top { Text(name) }
                        Button("OK", action: dismiss)
                    }
                }
            }
        },
        None,
    )
    .unwrap();
    let (kotlin, swift) = emit_both(&screen);
    // Named slots in the parameters' order, then `children` (Compose's trailing lambda).
    assert!(kotlin.contains("    top: @Composable ColumnScope.() -> Unit,\n    foot: @Composable ColumnScope.() -> Unit,\n    content: @Composable ColumnScope.() -> Unit,\n"), "{kotlin}");
    assert!(kotlin.contains("private fun ColumnScope.SDialog2(") && kotlin.contains("if (open) {"), "without foot, another: {kotlin}");
    assert!(kotlin.matches("foot()").count() == 1, "{kotlin}");
    assert!(swift.contains("private struct SDialog<TopContent: View, FootContent: View, Content: View>: View {"), "{swift}");
    // The Modal's in the overlay, as a Modal is; nothing where it sits in the layout.
    let overlay = &swift[swift.find(".overlay {").expect("an overlay")..];
    assert!(overlay.contains("SDialog(") && overlay.contains("SDialog2("), "{swift}");
    let layout = &swift[..swift.find(".overlay {").unwrap()];
    assert!(!layout.contains("SDialog"), "{swift}");
}

/// A Modal in the children of a Modal-rooted component: SwiftUI's overlay draws it beside the
/// component, as it does a Modal in a Modal, so it isn't drawn in the slot as well.
#[test]
fn a_modal_in_a_modal_components_slot_is_drawn_once() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { outer: bool, inner: bool }
            impl S { fn dismiss(&mut self) {} }
            component Sheet(open) {
                Modal(shown: open, on_dismiss: dismiss) { Card { children } }
            }
            view {
                Column {
                    Sheet(open: outer) {
                        Text("In the sheet")
                        Modal(shown: inner, on_dismiss: dismiss) { Text("On top of it") }
                    }
                }
            }
        },
        None,
    )
    .unwrap();
    let (_, swift) = emit_both(&screen);
    assert_eq!(swift.matches("Text(\"On top of it\")").count(), 1, "{swift}");
    assert_eq!(swift.matches("Text(\"In the sheet\")").count(), 1, "{swift}");
}

#[test]
fn a_slot_in_a_row_is_a_slot() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { name: String }
            component Line(title) { Row(gap: 4) { Text(title, fill: true) children } }
            view { Column { Line(title: name) { Text(name) } } }
        },
        None,
    )
    .unwrap();
    let (kotlin, swift) = emit_both(&screen);
    // What fills is written, so a row's slot is a slot like any other.
    assert!(kotlin.contains("content: @Composable RowScope.() -> Unit,"), "{kotlin}");
    assert!(swift.contains("private struct SLine<Content: View>: View {"), "{swift}");
    assert_eq!(kotlin.matches("Modifier.weight(1f)").count(), 1, "{kotlin}");
}

/// Beside what fills a Row, SwiftUI gives a natural element its width first: a component's call
/// and what a use puts in a slot in a Row too, as they would get written in place.
#[test]
fn a_component_in_a_row_keeps_its_natural_width_first() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { name: String, count: String }
            component Line(title) { Row(gap: 4) { Text(title, fill: true) children } }
            component Badge(number) { Box(align: top_end) { children Text(number) } }
            view {
                Column {
                    Line(title: name) { Text(count) }
                    Row { Column(fill: true) { Text(name) } Badge(number: count) { Text("Inbox") } }
                }
            }
        },
        None,
    )
    .unwrap();
    let (_, swift) = emit_both(&screen);
    assert!(swift.contains("content: {\n                    Text(store.count)\n                        .layoutPriority(1)\n"), "the slot's Text: {swift}");
    let badge = &swift[swift.find("                SBadge(\n").expect("the Badge's call")..];
    assert!(badge.contains("\n                )\n                    .layoutPriority(1)\n"), "the Badge's call: {swift}");
}

#[test]
fn a_component_with_children_at_the_root_gets_the_screens_modifier() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { name: String }
            component Page(title) { Column(padding: 8) { Text(title) children } }
            view { Page(title: name) { Text(name) } }
        },
        None,
    )
    .unwrap();
    let (kotlin, _) = emit_both(&screen);
    assert!(kotlin.contains("private fun SPage(\n    store: SStore,\n    modifier: Modifier,"), "{kotlin}");
    assert!(kotlin.contains("        modifier = modifier,\n"), "{kotlin}");
    assert!(kotlin.contains("modifier = modifier.fillMaxSize()"), "{kotlin}");
}

/// The host gives a screen's root the whole screen (Compose passes its size on as the least the
/// root takes): what says `fill: false` there keeps its natural size, at the top and the start.
#[test]
fn a_root_that_says_fill_false_keeps_its_natural_size() {
    for root in [quote::quote! { Row(fill: false) { Spacer() Text(name) } }, quote::quote! { Column(fill: false) { Text(name) } }] {
        let screen = twinui_dsl::parse_screen(quote::quote! { struct S { name: String } view { #root } }, None).unwrap();
        let (kotlin, swift) = emit_both(&screen);
        assert!(kotlin.contains("modifier = modifier.wrapContentSize(Alignment.TopStart),"), "{kotlin}");
        assert!(!kotlin.contains("modifier.fillMax"), "{kotlin}");
        assert!(swift.contains(".frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)"), "{swift}");
    }
    // Without it, a root Column is the screen.
    let screen = twinui_dsl::parse_screen(quote::quote! { struct S { name: String } view { Column { Text(name) } } }, None).unwrap();
    let (kotlin, _) = emit_both(&screen);
    assert!(kotlin.contains("modifier = modifier.fillMaxSize(),"), "{kotlin}");
}

#[test]
fn big_children_are_split_inside_the_content() {
    let (kotlin, swift) = split_from(&sections_screen(), 8);
    // The component's own body stays whole (a piece of it would need its parameters); the
    // children passed it are the screen's, and split as anywhere else.
    let function = &kotlin[kotlin.find("private fun ColumnScope.SSection(").unwrap()..];
    let function = &function[..function.find("\n}\n").unwrap()];
    assert!(!function.contains("Part"), "{kotlin}");
    assert!(kotlin.contains("private fun ColumnScope.SPart") && swift.contains("private struct SPart"), "{kotlin}");
}

/// A component's function put back at each call, its parameters replaced by what the call passes
/// and each slot by the call's lambda: (Compose or SwiftUI, by `kotlin`).
fn inline_components(source: &str, kotlin: bool) -> String {
    let lines: Vec<&str> = source.lines().collect();
    let indent = |l: &str| l.len() - l.trim_start().len();
    // name → (parameters, slots, body lines without the function's indentation)
    let mut functions: std::collections::HashMap<String, (Vec<String>, Vec<String>, Vec<String>)> = std::collections::HashMap::new();
    let mut kept: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        let head = if kotlin { line.strip_prefix("private fun ").map(|r| r.split_once('.').map_or(r, |(_, n)| n)).and_then(|r| r.strip_suffix('(')) } else { line.strip_prefix("private struct ").filter(|r| r.contains("<") && r.ends_with(">: View {")).map(|r| r.split('<').next().unwrap()) };
        let Some(name) = head.map(str::to_string) else {
            kept.push(line);
            i += 1;
            continue;
        };
        while kept.last().is_some_and(|l: &&str| l.starts_with("/**") || l.starts_with("///") || l.starts_with('@')) {
            kept.pop();
        }
        if kept.last() == Some(&"") {
            kept.pop();
        }
        let (mut params, mut slots, mut body) = (Vec::new(), Vec::new(), Vec::new());
        i += 1;
        if kotlin {
            while lines[i] != ") {" {
                let (param, ty) = lines[i].trim().trim_end_matches(',').split_once(": ").unwrap();
                if ty.starts_with("@Composable") { slots.push(param.to_string()) } else if param != "store" && param != "modifier" { params.push(param.to_string()) }
                i += 1;
            }
            i += 1;
            while lines[i] != "}" {
                body.push(lines[i].strip_prefix("    ").unwrap_or("").to_string());
                i += 1;
            }
        } else {
            while lines[i].trim() != "var body: some View {" {
                if let Some(field) = lines[i].trim().strip_prefix("var ") {
                    let (param, ty) = field.split_once(": ").unwrap();
                    if ty.ends_with("Content") { slots.push(param.to_string()) } else if param != "store" { params.push(param.to_string()) }
                }
                i += 1;
            }
            i += 1;
            while lines[i] != "    }" {
                body.push(lines[i].strip_prefix("        ").unwrap_or("").to_string());
                i += 1;
            }
            i += 1;
        }
        functions.insert(name, (params, slots, body));
        i += 1;
    }
    fn expand(lines: &[String], functions: &std::collections::HashMap<String, (Vec<String>, Vec<String>, Vec<String>)>, kotlin: bool, out: &mut Vec<String>) {
        let indent = |l: &str| l.len() - l.trim_start().len();
        let mut i = 0;
        while i < lines.len() {
            let line = &lines[i];
            let called = line.trim().strip_suffix('(').filter(|n| functions.contains_key(*n));
            let Some(name) = called else {
                out.push(line.clone());
                i += 1;
                continue;
            };
            let at = indent(line);
            let (params, slots, body) = &functions[name];
            let mut values: Vec<(String, String)> = Vec::new();
            let mut fills: Vec<(String, Vec<String>)> = Vec::new();
            i += 1;
            while lines[i].trim() != ")" {
                let arg = lines[i].trim();
                let (param, value) = arg.split_once(if kotlin { " = " } else { ": " }).unwrap();
                if value == "{" {
                    let mut fill = Vec::new();
                    i += 1;
                    while indent(&lines[i]) > at + 4 || lines[i].is_empty() {
                        fill.push(lines[i].get(at + 8..).unwrap_or("").to_string());
                        i += 1;
                    }
                    fills.push((param.to_string(), fill));
                } else if params.contains(&param.to_string()) {
                    values.push((param.to_string(), value.trim_end_matches(',').to_string()));
                }
                i += 1;
            }
            i += 1;
            let mut inlined = Vec::new();
            for body_line in body {
                let pad = " ".repeat(at);
                let trimmed = body_line.trim();
                if let Some((_, fill)) = fills.iter().find(|(slot, _)| trimmed == if kotlin { format!("{slot}()") } else { slot.clone() }) {
                    let inner = " ".repeat(indent(body_line));
                    inlined.extend(fill.iter().map(|f| if f.is_empty() { String::new() } else { format!("{pad}{inner}{f}") }));
                    continue;
                }
                let mut text = body_line.clone();
                for (param, value) in &values {
                    // An action's call: what its lambda does.
                    let call = value.strip_prefix("{ ").and_then(|v| v.strip_suffix(" }"));
                    if let Some(call) = call {
                        text = text.replace(&format!("{param}()"), call);
                    }
                    text = regex_word(&text, param, value);
                }
                inlined.push(if text.is_empty() { text } else { format!("{pad}{text}") });
            }
            let _ = slots;
            expand(&inlined, functions, kotlin, out);
        }
    }
    fn regex_word(text: &str, word: &str, with: &str) -> String {
        let mut out = String::new();
        let bytes = text.as_bytes();
        let mut i = 0;
        let ident = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
        while i < text.len() {
            if text[i..].starts_with(word) && (i == 0 || !ident(bytes[i - 1]) && bytes[i - 1] != b'.') && bytes.get(i + word.len()).is_none_or(|b| !ident(*b)) {
                out.push_str(with);
                i += word.len();
            } else {
                let c = text[i..].chars().next().unwrap();
                out.push(c);
                i += c.len_utf8();
            }
        }
        out
    }
    let _ = indent;
    let kept: Vec<String> = kept.iter().map(|l| l.to_string()).collect();
    let mut out = Vec::new();
    expand(&kept, &functions, kotlin, &mut out);
    out.join("\n") + "\n"
}

/// A component with children as a function of its own changes only where its code is: with each
/// function put back at its calls, it's every screen with its components written in place
/// (Compose and SwiftUI), so the same UI and the same test IDs.
#[test]
fn component_functions_are_the_components_written_in_place() {
    twinui_dsl::inline_components(true);
    let inline: Vec<(String, String)> = every_screen().iter().map(|s| split_from(s, usize::MAX)).collect();
    twinui_dsl::inline_components(false);
    let mut functions = 0;
    for (screen, (inline_kt, inline_swift)) in every_screen().iter().zip(inline) {
        let name = screen.name.to_string();
        let (kt, swift) = split_from(screen, usize::MAX);
        functions += kt.matches("component, as ").count();
        let back = inline_components(&kt, true);
        if back != inline_kt && std::env::var_os("COMPONENT_DUMP").is_some() {
            std::fs::write("/tmp/component-back.kt", &back).unwrap();
            std::fs::write("/tmp/component-inline.kt", &inline_kt).unwrap();
        }
        assert!(back == inline_kt, "{name}: Compose");
        let back = inline_components(&swift, false);
        if back != inline_swift && std::env::var_os("COMPONENT_DUMP").is_some() {
            std::fs::write("/tmp/component-back.swift", &back).unwrap();
            std::fs::write("/tmp/component-inline.swift", &inline_swift).unwrap();
        }
        assert!(back == inline_swift, "{name}: SwiftUI");
    }
    // tests/big-app's components with children: in a Column, a Row, a Box and a Modal, at a
    // screen's root, with named slots and an optional one, in rows and in each other's slots.
    assert!(functions >= 40, "the components with children make {functions} functions");
}

fn compose(tokens: proc_macro2::TokenStream) -> (String, String) {
    let screen = twinui_dsl::parse_screen(tokens, None).unwrap();
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    (twinui_dsl::kotlin::emit(&screen, &options), twinui_dsl::swift::emit(&screen))
}

/// One box model, in one order, on any element: Compose reads its chain outside in and SwiftUI
/// inside out, and the test ID sits inside the margin, so a test's bounds are the box's.
#[test]
fn the_box_model_is_one_order_on_every_element() {
    let (kotlin, swift) = compose(quote::quote! {
        struct S { on: bool }
        impl S { fn go(&mut self) {} }
        view {
            Column {
                Text("A", margin: 1, width: 2, shadow: 3, radius: 4, border_width: 1, padding: 5, action: go, id: "text")
            }
        }
    });
    let chain = kotlin.lines().find(|l| l.contains("testTag(\"text\")")).unwrap();
    let order = [".padding(1.dp)", ".width(2.dp)", ".testTag(\"text\")", ".shadow(3.dp", ".clip(", ".border(", ".clickable(", ".padding(5.dp)"];
    let mut at = 0;
    for part in order {
        let found = chain[at..].find(part).unwrap_or_else(|| panic!("{part} after {at} in {chain}"));
        at += found + part.len();
    }
    let lines: Vec<&str> = swift.lines().map(str::trim).collect();
    let line = |part: &str| lines.iter().position(|l| l.starts_with(part)).unwrap_or_else(|| panic!("{part} in {swift}"));
    let order = [".padding(5)", ".frame(width: 2", ".overlay(", ".clipShape(", ".shadow(", ".twinTappable(", ".accessibilityIdentifier(\"text\")", ".padding(1)"];
    assert!(order.windows(2).all(|pair| line(pair[0]) < line(pair[1])), "{swift}");
}

/// Sides that differ, on Compose's and SwiftUI's own terms; a side of no length says nothing.
#[test]
fn margins_and_paddings_are_written_as_few_ways_as_they_can_be() {
    let (kotlin, swift) = compose(quote::quote! {
        struct S {}
        view {
            Column {
                Text("A", margin_x: 4, margin_y: 0, id: "x")
                Text("B", margin_top: 1, margin_bottom: 2, margin_start: 3, margin_end: 4, id: "sides")
                Text("C", padding_top: 8, id: "top")
            }
        }
    });
    assert!(kotlin.contains("Modifier.padding(horizontal = 4.dp).testTag(\"x\")"), "{kotlin}");
    assert!(kotlin.contains("Modifier.padding(start = 3.dp, top = 1.dp, end = 4.dp, bottom = 2.dp).testTag(\"sides\")"), "{kotlin}");
    assert!(kotlin.contains("Modifier.testTag(\"top\").padding(top = 8.dp)"), "{kotlin}");
    assert!(swift.contains(".padding(.horizontal, 4)"), "{swift}");
    assert!(swift.contains(".padding(EdgeInsets(top: 1, leading: 3, bottom: 2, trailing: 4))"), "{swift}");
    assert!(swift.contains(".padding(.top, 8)"), "{swift}");
}

/// A number anywhere can be chosen by the state or computed by Rust.
#[test]
fn every_number_takes_a_choice_or_an_expression() {
    let (kotlin, swift) = compose(quote::quote! {
        struct S { open: bool, ratio: f64 }
        view {
            Column(gap: if open { 2 } else { 4 }, radius: ratio * 8.0) {
                Text("A", lines: if open { 1 } else { 3 }, tracking: ratio * 2.0)
                Divider(thickness: if open { 2 } else { 1 })
            }
        }
    });
    assert!(kotlin.contains("Arrangement.spacedBy((if (store.open) 2.dp else 4.dp))"), "{kotlin}");
    assert!(kotlin.contains("RoundedCornerShape(store.expr"), "{kotlin}");
    assert!(kotlin.contains("maxLines = (if (store.open) 1 else 3)"), "{kotlin}");
    assert!(swift.contains("VStack(alignment: .leading, spacing: (store.open ? 2 : 4))"), "{swift}");
    assert!(swift.contains(".lineLimit((store.open ? 1 : 3))"), "{swift}");
    assert!(swift.contains(".tracking(store.expr"), "{swift}");
}

/// A leaf with a fill reads its content color from it, as a Card's children do.
#[test]
fn a_leaf_on_its_own_fill_gets_the_fills_content_color() {
    let dir = std::env::temp_dir().join(format!("twinui-leaf-fill-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("theme.toml"), "[colors]\nbrand = { light = \"#112233\", on = \"on_brand\" }\non_brand = \"#FFFFFF\"\ntext = \"#000000\"\n").unwrap();
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S {}
            view { Column { Text("On the fill", background: brand) Icon("star.fill", background: brand, decorative: true) Text("Plain") } }
        },
        Some(&dir),
    )
    .unwrap();
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    std::fs::remove_dir_all(&dir).ok();
    assert_eq!(kotlin.matches("color = Tokens.onBrand,").count() + kotlin.matches("tint = Tokens.onBrand,").count(), 2, "{kotlin}");
    assert!(kotlin.contains("color = Tokens.text,"), "{kotlin}");
}

fn looked(theme: &str, view: proc_macro2::TokenStream) -> (String, String) {
    let dir = std::env::temp_dir().join(format!("twinui-looked-{}-{:?}", std::process::id(), std::thread::current().id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("theme.toml"), theme).unwrap();
    let screen = twinui_dsl::parse_screen(quote::quote! { struct S { on: bool } impl S { fn go(&mut self) {} } view { #view } }, Some(&dir));
    std::fs::remove_dir_all(&dir).ok();
    let screen = screen.unwrap_or_else(|e| panic!("{e}"));
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    (twinui_dsl::kotlin::emit(&screen, &options), twinui_dsl::swift::emit(&screen))
}

const ROLES: &str = "[colors]\nsurface = { light = \"#FFFFFF\", on = \"on_surface\" }\non_surface = \"#111111\"\nborder = \"#CCCCCC\"\nbrand = \"#112233\"\ntext = \"#000000\"\n";

/// A Card is a Column with the `card` look, on one path through the emitters.
#[test]
fn a_card_is_a_column_with_the_card_look() {
    let (card, card_swift) = looked(ROLES, quote::quote! { Column { Card(padding: 4) { Text("x") } } });
    let (column, column_swift) = looked(ROLES, quote::quote! { Column { Column(look: card, padding: 4) { Text("x") } } });
    assert_eq!(card, column);
    assert_eq!(card_swift, column_swift);
    // Flush (D3), radius 12, filling, on `surface` edged in `border`, and its content on `surface`.
    for expected in ["Arrangement.spacedBy(0.dp)", "RoundedCornerShape(12.dp)", ".fillMaxWidth()", ".background(Tokens.surface)", ".border(1.dp, Tokens.border,", "color = Tokens.onSurface,"] {
        assert!(card.contains(expected), "{expected} in {card}");
    }
}

/// D11f: a Card that names its fill has no edge unless it names one, under any look.
#[test]
fn a_card_naming_its_fill_has_no_edge_unless_it_says() {
    let (filled, _) = looked(ROLES, quote::quote! { Card(background: brand) { Text("x") } });
    assert!(!filled.contains(".border("), "{filled}");
    let (edged, _) = looked(ROLES, quote::quote! { Card(background: brand, border_width: 2) { Text("x") } });
    assert!(edged.contains(".border(2.dp, Tokens.border,"), "{edged}");
    let theme = format!("{ROLES}[look.tinted]\nbackground = \"brand\"\n");
    let (tinted, _) = looked(&theme, quote::quote! { Card(look: tinted) { Text("x") } });
    assert!(tinted.contains(".background(Tokens.brand)") && !tinted.contains(".border("), "{tinted}");
    let (plain, _) = looked("", quote::quote! { Card { Text("x") } });
    assert!(plain.contains("MaterialTheme.colorScheme.surfaceContainerLow") && plain.contains("MaterialTheme.colorScheme.outlineVariant"), "{plain}");
}

/// The theme's [look.card] goes over twinui's, and the view over both.
#[test]
fn the_themes_card_look_adds_to_twinuis() {
    let theme = format!("{ROLES}[look.card]\nradius = 20\n");
    let (kotlin, _) = looked(&theme, quote::quote! { Card(padding: 2) { Text("x") } });
    assert!(kotlin.contains("RoundedCornerShape(20.dp)") && kotlin.contains(".padding(2.dp)") && kotlin.contains("spacedBy(0.dp)"), "{kotlin}");
}

/// D9d: nothing fills unless it says, or it has no size of its own, on both platforms alike.
#[test]
fn only_what_says_fill_fills() {
    let (kotlin, swift) = compose(quote::quote! {
        struct S { draft: String }
        view {
            Column {
                Row { Text("natural") Text("share", fill: true) Text("natural too") }
                Column(id: "hugs") { Text("a") }
                Column(id: "fills", fill: true) { Text("b") }
                Row(id: "centered", justify: center) { Text("c") }
                Text("d", align: center, id: "words")
                TextField(draft, id: "field")
            }
        }
    });
    assert_eq!(kotlin.matches("Modifier.weight(1f)").count(), 1, "{kotlin}");
    assert!(kotlin.contains("modifier = Modifier.testTag(\"hugs\")"), "{kotlin}");
    assert!(kotlin.contains("modifier = Modifier.fillMaxWidth().testTag(\"fills\")"), "{kotlin}");
    assert!(kotlin.contains("modifier = Modifier.fillMaxWidth().testTag(\"centered\")"), "{kotlin}");
    assert!(kotlin.contains("modifier = Modifier.fillMaxWidth().testTag(\"words\")"), "{kotlin}");
    assert!(kotlin.contains("modifier = Modifier.fillMaxWidth().testTag(\"field\")"), "{kotlin}");
    assert_eq!(swift.matches(".frame(maxWidth: .infinity, alignment: .leading)").count(), 2, "{swift}");
    assert_eq!(swift.matches(".frame(maxWidth: .infinity, alignment: .center)").count(), 2, "{swift}");
}

/// A fixed `frame:` holds its content in the middle, a Box without children is a shape, and
/// `fill: false` (on a look that fills) is the natural size.
#[test]
fn a_frame_centers_and_a_box_can_be_a_shape() {
    let (kotlin, swift) = compose(quote::quote! {
        struct S {}
        view {
            Column {
                Box(frame: 8, radius: 4, border_width: 1, id: "dot")
                Icon("star.fill", size: 18, frame: 40, decorative: true, id: "icon")
                Text("x", frame: 40, id: "text")
                Text("y", width: 40, id: "wide")
                Card(fill: false, id: "natural") { Text("z") }
            }
        }
    });
    assert!(kotlin.contains("Box(modifier = Modifier.size(8.dp).testTag(\"dot\").clip(RoundedCornerShape(4.dp))"), "{kotlin}");
    assert!(kotlin.contains("Modifier.size(40.dp).testTag(\"icon\").wrapContentSize().size(18.dp)"), "{kotlin}");
    assert!(kotlin.contains("Modifier.size(40.dp).testTag(\"text\").wrapContentSize()"), "{kotlin}");
    assert!(kotlin.contains("Modifier.width(40.dp).testTag(\"wide\").wrapContentSize(Alignment.TopStart)"), "{kotlin}");
    assert!(swift.contains("ZStack(alignment: .center) {\n"), "{swift}");
    assert!(swift.contains(".frame(width: 40, alignment: .topLeading)"), "{swift}");
    assert!(!kotlin.lines().any(|l| l.contains("testTag(\"natural\")") && l.contains("fillMaxWidth")), "{kotlin}");
}

/// D9c: shared attributes at a use go on the component's root, over what its body says, on each
/// branch of an `if` at the root, and through a component to its root.
#[test]
fn shared_attributes_go_on_a_components_root() {
    let (kotlin, _) = compose(quote::quote! {
        struct S { on: bool }
        component Chip(words) { Text(words, padding: 2, margin: 1) }
        component Either(words) { if on { Text(words) } else { Text("Off") } }
        component Outer(words) { Chip(words: words) }
        view {
            Column {
                Chip(words: "a", margin: 8, id: "chip")
                Either(words: "b", id: "either")
                Outer(words: "c", margin_top: 3, id: "outer")
            }
        }
    });
    assert!(kotlin.contains("Modifier.padding(8.dp).testTag(\"chip\").padding(2.dp)"), "{kotlin}");
    assert_eq!(kotlin.matches("testTag(\"either\")").count(), 2, "{kotlin}");
    assert!(kotlin.contains(".padding(top = 3.dp).testTag(\"outer\")") || kotlin.contains("testTag(\"outer\")"), "{kotlin}");
}

/// A component with children stays a function; each set of shared attributes is its own, written
/// in, and one reading a row is written where the use is.
#[test]
fn shared_attributes_on_a_component_with_children() {
    let (kotlin, swift) = compose(quote::quote! {
        struct S { items: Vec<String> }
        component Panel() { Column(gap: 4) { children } }
        view {
            Column {
                Panel(margin: 8) { Text("a") }
                Panel(margin: 8) { Text("b") }
                Panel(margin: 2, id: "other") { Text("c") }
                for item in items {
                    Panel(id: item) { Text(item) }
                }
            }
        }
    });
    assert_eq!(kotlin.matches("private fun ColumnScope.SPanel").count(), 2, "{kotlin}");
    assert_eq!(swift.matches("private struct SPanel").count(), 2, "{swift}");
    assert!(kotlin.contains("testTag(item)"), "{kotlin}");
}

/// D9i: a tappable is a plain Button around the element, so iOS shows a press as Android's ripple
/// does; its test ID, and the words it's read as, stay on it.
#[test]
fn a_tappable_is_a_button_on_ios() {
    let (_, swift) = compose(quote::quote! {
        struct S {}
        impl S { fn go(&mut self) {} }
        view { Column { Text("Tap", radius: 8, action: go, label: "Go there", id: "tap") } }
    });
    let lines: Vec<&str> = swift.lines().map(str::trim).collect();
    let at = lines.iter().position(|l| l.starts_with(".twinTappable(")).unwrap_or_else(|| panic!("{swift}"));
    assert_eq!(lines[at], ".twinTappable(in: RoundedRectangle(cornerRadius: 8)) { store.model.go() }", "{swift}");
    assert_eq!(lines[at + 1], ".accessibilityLabel(\"Go there\")", "{swift}");
    assert_eq!(lines[at + 2], ".accessibilityIdentifier(\"tap\")", "{swift}");
    assert!(!swift.contains(".onTapGesture"), "{swift}");
}

/// A tappable with words of its own reads as one button with them, and TalkBack can still press
/// it: Compose gathers a node's semantics from the end of its chain, and a clear drops what came
/// after it, so the clickable (its click action, role, and enabled state) comes first. Its test ID
/// stays on it, before both.
#[test]
fn a_labelled_tappable_keeps_its_click_for_talkback() {
    let (kotlin, _) = compose(quote::quote! {
        struct S { on: bool }
        impl S { fn go(&mut self) {} }
        view {
            Column {
                Text("Tap", action: go, label: "Go there", id: "tap")
                Text("Off", action: go, label: "Not now", enabled: on)
            }
        }
    });
    assert!(kotlin.contains(r#".testTag("tap").clickable(role = Role.Button) { store.model.go() }.clearAndSetSemantics { contentDescription = "Go there" }"#), "{kotlin}");
    assert!(kotlin.contains(r#".clickable(enabled = store.on, role = Role.Button) { store.model.go() }.clearAndSetSemantics { contentDescription = "Not now" }"#), "{kotlin}");
    assert!(!kotlin.contains("}.clickable("), "nothing clears a clickable's semantics: {kotlin}");
}

/// A Modal is one accessibility container with the modal trait. On a stack that isn't an element,
/// SwiftUI gives the trait to each element in it, and then VoiceOver and XCTest see only the last
/// (an app's confirmation dialog was just its last button). Its ID stays its own too.
#[test]
fn a_modal_is_one_modal_container_on_ios() {
    let (_, swift) = compose(quote::quote! {
        struct S { open: bool }
        impl S { fn hide(&mut self) {} }
        view {
            Column {
                Modal(shown: open, on_dismiss: hide, id: "sheet") {
                    Text("Title", id: "title")
                    Text("Stay", action: hide, id: "stay")
                }
            }
        }
    });
    let lines: Vec<&str> = swift.lines().map(str::trim).collect();
    let modal = lines.iter().position(|l| *l == ".accessibilityAddTraits(.isModal)").unwrap_or_else(|| panic!("{swift}"));
    assert_eq!(lines[modal - 1], ".accessibilityElement(children: .contain)", "{swift}");
    let id = lines.iter().position(|l| *l == ".accessibilityIdentifier(\"sheet\")").unwrap_or_else(|| panic!("{swift}"));
    assert_eq!(lines[id - 1], ".accessibilityElement(children: .contain)", "{swift}");
}

/// A decorative picture is hidden from VoiceOver, which takes it out of XCTest's tree, test ID and
/// all (an app's profile photo); with an ID it's in an identified container instead. Without one,
/// or with words of its own, it's as it was.
#[test]
fn a_decorative_picture_keeps_its_id_on_ios() {
    let (_, swift) = compose(quote::quote! {
        struct S { photo: String }
        view {
            Column {
                Photo(photo, size: 40, shape: circle, id: "pic", decorative: true)
                Icon("star.fill", size: 12, decorative: true, id: "star")
                Icon("bell", size: 12, label: "Alerts", id: "bell")
                Icon("house", size: 12, decorative: true)
            }
        }
    });
    let lines: Vec<&str> = swift.lines().map(str::trim).collect();
    for id in ["pic", "star"] {
        let at = lines.iter().position(|l| *l == format!(".accessibilityIdentifier(\"{id}\")")).unwrap_or_else(|| panic!("{swift}"));
        assert_eq!(lines[at - 1], ".accessibilityElement(children: .contain)", "{id}: {swift}");
    }
    let bell = lines.iter().position(|l| *l == ".accessibilityIdentifier(\"bell\")").unwrap_or_else(|| panic!("{swift}"));
    assert_ne!(lines[bell - 1], ".accessibilityElement(children: .contain)", "{swift}");
    assert_eq!(swift.matches(".accessibilityElement(children: .contain)").count(), 2, "{swift}");
}

/// SwiftUI reads a string literal as markdown (a LocalizedStringKey): words with what markdown
/// reads are passed as a String, so iOS shows the backticks Compose does. Other words, and test
/// IDs, stay literals.
#[test]
fn literal_words_are_not_markdown_on_ios() {
    let (kotlin, swift) = compose(quote::quote! {
        struct S { on: bool, name: String }
        impl S { fn go(&mut self) {} }
        view { Column {
            Text("its `on` color", id: "a/*b*/c")
            Text("Plain words")
            Button("*Not* bold", action: go)
            Toggle("[not a link](x)", bind: on)
            TextField(name, placeholder: "snake_case")
        } }
    });
    for expected in [r#"Text(String("its `on` color"))"#, r#"Button(String("*Not* bold"))"#, r#"Toggle(String("[not a link](x)")"#, r#"TextField(String("snake_case"), text:"#, r#"Text("Plain words")"#, r#".accessibilityIdentifier("a/*b*/c")"#] {
        assert!(swift.contains(expected), "{expected} in {swift}");
    }
    assert!(kotlin.contains(r#""its `on` color""#), "{kotlin}");
}

/// A theme's `label` style is the controls': Material's buttons take it from the typography, and
/// SwiftUI's Buttons are given it. Without one, each platform's own button text.
#[test]
fn the_themes_label_style_dresses_buttons_on_ios() {
    let theme = "[text]\nlabel = { size = 12, line = 16, weight = \"semibold\" }\n";
    let view = quote::quote! { Column {
        Button("Go", action: go)
        Button("Plain", action: go, style: plain)
        Button("Drop", action: go, style: destructive)
    } };
    let (kotlin, swift) = looked(theme, view.clone());
    assert_eq!(swift.matches(".twinFont(Tokens.label)").count(), 3, "{swift}");
    assert!(swift.contains("Button(role: .destructive) {"), "{swift}");
    assert!(swift.contains("} label: {\n") && swift.contains("Text(\"Drop\")"), "{swift}");
    let dir = std::env::temp_dir().join(format!("twinui-label-theme-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("theme.toml"), theme).unwrap();
    let tokens = twinui_dsl::theme::emit_kotlin(&twinui_dsl::theme::Theme::load(&dir).unwrap(), "p");
    std::fs::remove_dir_all(&dir).ok();
    assert!(tokens.contains("labelLarge = "), "{tokens}");
    assert!(kotlin.contains("TextButton("), "{kotlin}");
    let (_, plain) = looked("[text]\noverline = { size = 12 }\n", view);
    assert!(!plain.contains("Tokens.label") && plain.contains("Button(\"Go\") {") && plain.contains("Button(role: .destructive) {"), "{plain}");
}

/// A plain or destructive Button is Material's TextButton on Android: 12 dp at its sides, 8 above
/// and below, at least 58 by 40. On iOS a borderless Button had none, so text buttons in a row with
/// no gap ran together (notes' "Remind in 10 sFocusStopCall"). The box is inside the label, where
/// it takes taps; a prominent Button keeps SwiftUI's own.
#[test]
fn text_buttons_have_materials_box_on_ios() {
    let (_, swift) = compose(quote::quote! {
        struct S {}
        impl S { fn go(&mut self) {} }
        view { Row(gap: 0) { Button("Plain", action: go, style: plain) Button("Drop", action: go, style: destructive) Button("Go", action: go) } }
    });
    assert_eq!(swift.matches(".padding(EdgeInsets(top: 8, leading: 12, bottom: 8, trailing: 12))").count(), 2, "{swift}");
    assert_eq!(swift.matches(".frame(minWidth: 58, minHeight: 40)").count(), 2, "{swift}");
    let label = swift.find("Text(\"Plain\")").unwrap();
    assert!(label < swift.find(".frame(minWidth: 58").unwrap() && swift.find(".frame(minWidth: 58").unwrap() < swift.find(".buttonStyle(.borderless)").unwrap(), "{swift}");
    assert!(swift.contains("Button(\"Go\") {"), "{swift}");
}

/// A plain field at its natural width is Material's 280 dp wide at least on Android
/// (OutlinedTextField): on iOS too, not just as wide as its words, so a row shares out the same.
#[test]
fn a_natural_plain_field_is_as_wide_as_materials() {
    let (_, swift) = compose(quote::quote! {
        struct S { name: String }
        view { Column {
            Row { Text("Fills", fill: true) TextField(name, placeholder: "Natural", fill: false) }
            TextField(name, placeholder: "Fills")
            TextField(name, placeholder: "Fixed", fill: false, width: 120)
        } }
    });
    assert_eq!(swift.matches(".frame(minWidth: 280)").count(), 1, "{swift}");
    let after = swift.split(".frame(minWidth: 280)\n").nth(1).unwrap();
    assert!(after.trim_start().starts_with(".fixedSize(horizontal: true, vertical: false)"), "{swift}");
}

/// A fixed Spacer takes room along its stack and none across, as Compose's does: SwiftUI's
/// Color.clear takes all the height a Row offers it (a settings screen's header was 365 pt).
#[test]
fn a_fixed_spacer_takes_nothing_across_on_ios() {
    let (kotlin, swift) = compose(quote::quote! {
        struct S {}
        view { Column { Row { Text("a") Spacer(size: 22) } Spacer(size: 8) Text("b") } }
    });
    assert!(swift.contains("Color.clear.frame(width: 22, height: 0)"), "{swift}");
    assert!(swift.contains("Color.clear.frame(width: 0, height: 8)"), "{swift}");
    assert!(kotlin.contains("Spacer(Modifier.width(22.dp))") && kotlin.contains("Spacer(Modifier.height(8.dp))"), "{kotlin}");
}

/// A List's rows are Compose's LazyColumn rows on iOS too: no separator line, no cell fill of their
/// own (the List's background shows through), and the List's padding at their sides, none when it
/// has none (not the system's 16 pt inset).
#[test]
fn list_rows_are_bare_on_ios() {
    let (_, swift) = compose(quote::quote! {
        struct S { items: Vec<String> }
        impl S { fn open(&mut self, index: u32) {} }
        view { List(items, on_select: open) |item| { header { Text("Head") } Text(item) } }
    });
    // The tap inside them: on a wrapper around them, the List doesn't see the separator hidden.
    assert!(swift.find(".twinTappable(").unwrap() < swift.rfind(".listRowSeparator(.hidden)").unwrap(), "{swift}");
    assert_eq!(swift.matches(".listRowBackground(Color.clear)").count(), 2, "{swift}");
    assert_eq!(swift.matches(".listRowSeparator(.hidden)").count(), 2, "{swift}");
    assert!(swift.contains(".listRowInsets(EdgeInsets(top: 4, leading: 0, bottom: 4, trailing: 0))"), "{swift}");
    assert!(swift.contains(".listRowInsets(EdgeInsets(top: 0, leading: 0, bottom: 8, trailing: 0))"), "{swift}");
}

/// A Toggle is its whole row on Android (a toggleable Row around a Switch): on iOS too, through the
/// runtime's TwinToggleStyle, so a tap on its words flips it.
#[test]
fn a_toggle_is_its_whole_row_on_ios() {
    let (kotlin, swift) = compose(quote::quote! {
        struct S { on: bool }
        view { Column { Toggle("Platform client", bind: on) } }
    });
    assert!(swift.contains(".toggleStyle(TwinToggleStyle())"), "{swift}");
    assert!(kotlin.contains(".toggleable(value = store.on, role = Role.Switch"), "{kotlin}");
    let runtime = include_str!("../../twinui/ios/TwinToggle.swift");
    assert!(runtime.contains(".onTapGesture { configuration.isOn.toggle() }") && runtime.contains(".allowsHitTesting(false)"), "{runtime}");
}

/// A long list of small elements, too long for one composable even with no piece big enough to
/// move, is cut into runs; in a component's function, a run takes the function's parameters and
/// slots. On a screen, the run comments name its first test ID. SwiftUI has no such limit, and
/// isn't cut.
#[test]
fn a_long_run_is_cut_into_composables_under_the_budget() {
    let lines: Vec<proc_macro2::TokenStream> = (0..120).map(|i| {
        let words = format!("line {i}");
        quote::quote! { Text(#words, weight: bold) }
    }).collect();
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { name: String }
            impl S { fn go(&mut self) {} }
            component Long(heading, tap) {
                Column {
                    Text(heading)
                    #(#lines)*
                    Button("Go", action: tap)
                    children
                }
            }
            view {
                Column {
                    Text("first", id: "s-first")
                    #(#lines)*
                    Long(heading: name, tap: go) { Text("inside") }
                }
            }
        },
        None,
    )
    .unwrap();
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let lowered = twinui_dsl::lower::lower(&screen);
    let (kotlin, weights) = twinui_dsl::kotlin::print_weighed(&lowered, &options);
    // The screen's Column and the component's are each cut, and every composable is small.
    for (name, weight) in &weights {
        assert!(*weight <= twinui_dsl::lower::PART_BUDGET, "{name} weighs {weight}\n{kotlin}");
    }
    let screen_fn = kotlin.split("fun SScreen(").nth(1).unwrap().split("\n}\n").next().unwrap();
    let runs: Vec<&str> = screen_fn.lines().map(str::trim).filter(|l| l.starts_with("SPart") && l.ends_with("(store)")).collect();
    assert!(runs.len() >= 2, "{kotlin}");
    let first = runs[0].strip_suffix("(store)").unwrap();
    assert!(kotlin.contains(&format!("/** SScreen's piece with `s-first`. */\n@OptIn(ExperimentalLayoutApi::class, ExperimentalComposeUiApi::class)\n@Composable\nprivate fun ColumnScope.{first}(store: SStore) {{")), "{kotlin}");
    let function = kotlin.split("private fun ColumnScope.SLong(").nth(1).unwrap().split("\n}\n").next().unwrap();
    let call = "(store, heading, tap, content)";
    assert!(function.matches(call).count() >= 2, "{kotlin}");
    assert!(kotlin.contains("(store: SStore, heading: String, tap: () -> Unit, content: @Composable ColumnScope.() -> Unit) {"), "{kotlin}");
    // What's in the component's function, as a slot is, goes in a run too.
    assert!(kotlin.split("(store: SStore, heading: String, tap: () -> Unit, content: @Composable ColumnScope.() -> Unit) {").skip(1).any(|run| run.split("\n}\n").next().unwrap().contains("content()")), "{kotlin}");
    // SwiftUI's Views aren't cut into runs.
    assert!(!twinui_dsl::swift::print(&lowered).contains("SPart"));
}

#[test]
fn an_image_from_the_web_has_its_loader_and_stand_ins() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { avatar: String, people: Vec<Person> }
            pub struct Person { pub name: String, pub picture: String }
            view {
                Column {
                    Image(url: avatar, placeholder: "person.fill", failure: "flag.fill", label: "Avatar", size: 64, shape: circle, id: "avatar")
                    List(people) |person| {
                        Image(url: person.picture, placeholder: "a.png", decorative: true)
                    }
                }
            }
        },
        None,
    )
    .unwrap();
    assert!(screen.uses_url_images());
    assert!(screen.uses_extended_icons(), "flag.fill, a failure's icon, is in Material's extended set");
    assert_eq!(screen.assets().iter().map(|a| a.resource.as_str()).collect::<Vec<_>>(), ["twin_asset_a"], "a placeholder asset is bundled");
    let (kotlin, swift) = emit_both(&screen);
    assert!(kotlin.contains("import dev.twinui.runtime.TwinRemoteImage\nimport dev.twinui.runtime.TwinStand\n"), "{kotlin}");
    assert!(
        kotlin.contains("TwinRemoteImage(\n            url = store.avatar,\n            contentDescription = \"Avatar\",\n            size = 64.dp,\n            placeholder = TwinStand.Icon(Icons.Filled.Person),\n            failure = TwinStand.Icon(Icons.Filled.Flag),"),
        "{kotlin}"
    );
    assert!(kotlin.contains("modifier = Modifier.testTag(\"avatar\").size(64.dp).clip(CircleShape),"), "{kotlin}");
    // In a row: the row's field, and an asset.
    assert!(kotlin.contains("url = person.picture,") && kotlin.contains("placeholder = TwinStand.Drawable(R.drawable.twin_asset_a),"), "{kotlin}");
    assert!(swift.contains("TwinRemoteImage(url: store.avatar, size: 64, shape: Circle(), label: \"Avatar\", placeholder: .symbol(\"person.fill\", nil), failure: .symbol(\"flag.fill\", nil))"), "{swift}");
    assert!(swift.contains("TwinRemoteImage(url: person.picture, size: 48, shape: Rectangle(), label: nil, placeholder: .asset(\"twin_asset_a\"))"), "{swift}");

    // An app without one doesn't import the loader (Android adds it, and Coil, only for those).
    assert!(!notes_screen().uses_url_images());
    let (kotlin, _) = emit_both(&notes_screen());
    assert!(!kotlin.contains("TwinRemoteImage"), "{kotlin}");
}

/// A Toggle at its natural width is its words and its switch on Android too: a weighted label made
/// the Row as wide as it was offered, and what came after it in a row got nothing.
#[test]
fn a_natural_toggle_keeps_its_width_on_android() {
    let (kotlin, _) = compose(quote::quote! {
        struct S { on: bool, ratio: f64 }
        view { Column {
            Row { Toggle("Natural", bind: on, fill: false) Progress(ratio, fill: false, width: 40) }
            Toggle("Fills", bind: on)
        } }
    });
    assert!(kotlin.contains("Text(\"Natural\")\n"), "{kotlin}");
    assert!(kotlin.contains("Text(\"Fills\", modifier = Modifier.weight(1f))"), "{kotlin}");
}

/// A heading, and a checklist whose rows are checkboxes with the app's words for their state.
#[test]
fn a_checked_row_is_a_checkbox_and_a_heading_is_one() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { steps: Vec<Step> }
            struct Step { title: String, done: bool, state: String }
            impl S { fn toggle(&mut self, index: u32) {} }
            view {
                Column {
                    Text("Steps", heading: true)
                    for step, index in steps {
                        Row(action: toggle(index), checked: step.done, value: step.state) { Text(step.title) }
                    }
                }
            }
        },
        None,
    )
    .unwrap();
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    for expected in [
        "Modifier.semantics(mergeDescendants = true) { heading() }",
        ".toggleable(value = step.done, role = Role.Checkbox) { store.model.toggle(index.toUInt()) }.semantics(mergeDescendants = true) { stateDescription = step.state }",
    ] {
        assert!(kotlin.contains(expected), "Kotlin lacks {expected}:\n{kotlin}");
    }
    assert!(!kotlin.contains("Role.Button"), "a checkbox isn't a button too:\n{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    for expected in [".accessibilityAddTraits(.isHeader)", ".accessibilityAddTraits(step.done ? .isSelected : [])", ".accessibilityValue(step.state)"] {
        assert!(swift.contains(expected), "Swift lacks {expected}:\n{swift}");
    }
}

/// A Text in runs: one paragraph, each Span with its own look, a blank highlighted.
#[test]
fn a_text_in_runs_is_one_paragraph_of_styled_spans() {
    let dir = std::env::temp_dir().join(format!("twinui-runs-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("theme.toml"), ROLES).unwrap();
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { parts: Vec<Part> }
            struct Part { text: String, blank: bool }
            view {
                Text(style: body) {
                    Span("Say: ", weight: bold)
                    for part in parts {
                        if part.blank { Span(part.text, background: brand, color: surface, weight: bold) } else { Span(part.text) }
                    }
                }
            }
        },
        Some(&dir),
    );
    std::fs::remove_dir_all(&dir).ok();
    let screen = screen.unwrap_or_else(|e| panic!("{e}"));
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    for expected in [
        "text = androidx.compose.ui.text.buildAnnotatedString {",
        "pushStyle(androidx.compose.ui.text.SpanStyle(fontWeight = FontWeight.Bold))",
        "append(\"Say: \")",
        "store.parts.forEach { part ->",
        "if (part.blank) {",
        "pushStyle(androidx.compose.ui.text.SpanStyle(color = Tokens.surface, background = Tokens.brand, fontWeight = FontWeight.Bold))",
        "append(part.text)",
    ] {
        assert!(kotlin.contains(expected), "Kotlin lacks {expected}:\n{kotlin}");
    }
    assert_eq!(kotlin.matches("pop()").count(), 2, "each style pushed is popped:\n{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    for expected in [
        "var text = Text(verbatim: \"\")",
        "text = Text(\"\\(text)\\(Text(verbatim: \"Say: \").fontWeight(.bold))\")",
        "for part in store.parts {",
        "twinHighlighted(part.text, Tokens.brand).foregroundStyle(Tokens.surface).fontWeight(.bold)",
        "return text",
    ] {
        assert!(swift.contains(expected), "Swift lacks {expected}:\n{swift}");
    }
}

/// A reorderable row offers screen readers what a drag does, by name.
#[test]
fn custom_actions_are_offered_by_name() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { rows: Vec<String> }
            impl S { fn up(&mut self, index: u32) {} fn down(&mut self, index: u32) {} }
            view {
                Column {
                    for row, index in rows {
                        Row(actions: [("Move up", up(index)), ("Move down", down(index))]) { Text(row) }
                    }
                }
            }
        },
        None,
    )
    .unwrap();
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    let expected = "semantics(mergeDescendants = true) { customActions = listOf(CustomAccessibilityAction(\"Move up\") { store.model.up(index.toUInt()); true }, CustomAccessibilityAction(\"Move down\") { store.model.down(index.toUInt()); true }) }";
    assert!(kotlin.contains(expected), "Kotlin lacks {expected}:\n{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    for expected in [".accessibilityElement(children: .combine)", ".accessibilityAction(named: \"Move up\") { store.model.up(index: UInt32(index)) }"] {
        assert!(swift.contains(expected), "Swift lacks {expected}:\n{swift}");
    }
}

/// A sheet: Material's bottom sheet and SwiftUI's, both dismissed through the app's action.
#[test]
fn a_sheet_is_the_platforms_bottom_sheet() {
    let screen = twinui_dsl::parse_screen(
        quote::quote! {
            struct S { up: bool }
            impl S { fn hide(&mut self) { self.up = false; } }
            view { Column { Modal(shown: up, sheet: true, on_dismiss: hide, margin: 16) { Text("Details") } } }
        },
        None,
    )
    .unwrap();
    let options = twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() };
    let kotlin = twinui_dsl::kotlin::emit(&screen, &options);
    assert!(kotlin.contains("dev.twinui.runtime.TwinSheet(onDismiss = { store.model.hide() }, dismissOutside = true) {"), "{kotlin}");
    assert!(!kotlin.contains("Dialog("), "a sheet isn't a dialog:\n{kotlin}");
    let swift = twinui_dsl::swift::emit(&screen);
    assert!(swift.contains(".twinSheet(isPresented: store.up, dismissOutside: true, onDismiss: { store.model.hide() }) {"), "{swift}");
}
