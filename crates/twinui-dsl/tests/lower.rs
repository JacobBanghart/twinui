//! The layer between the checker and the emitters. Both emitters get one tree, and what they'd
//! have to agree on is held here, on the tree, not on the text each makes of it. Every example's
//! screens are its cases, and the test-only app's (tests/big-app, an app's size and shapes); the
//! gallery has every element and attribute (tests/coverage.rs).

mod common;

use std::path::Path;

use quote::quote;
use twinui_dsl::lower::{Fill, Function, Ink, Kind, Lowered, Node, Overlay, Parent, Place, RowType, lower};

fn golden(app: &str, file: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden/examples").join(app).join(file);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Every example's name, its Kotlin options and its screens, as the CLI finds them, and the
/// test-only app's (tests/big-app: bigger than any example, with no goldens).
fn examples() -> Vec<(String, twinui_dsl::KotlinOptions, Vec<twinui_dsl::Screen>)> {
    common::apps().iter().map(|app| (app.file_name().unwrap().to_string_lossy().into_owned(), options(app), common::screens(app))).collect()
}

fn options(app: &Path) -> twinui_dsl::KotlinOptions {
    let config: toml::Table = std::fs::read_to_string(app.join("twinui.toml")).unwrap().parse().unwrap();
    // The test-only app is no crate: its library is its directory's name.
    let library = match std::fs::read_to_string(app.join("Cargo.toml")) {
        Ok(manifest) => manifest.parse::<toml::Table>().unwrap()["lib"]["name"].as_str().unwrap().replace('-', "_"),
        Err(_) => app.file_name().unwrap().to_string_lossy().replace('-', "_"),
    };
    twinui_dsl::KotlinOptions { package: config["app"]["id"].as_str().unwrap().to_string(), bindings_package: format!("uniffi.{library}"), library }
}

/// This node and everything in it.
fn walk<'a>(node: &'a Node, f: &mut dyn FnMut(&'a Node)) {
    f(node);
    node.kind.children().into_iter().for_each(|child| walk(child, f));
}

/// What's drawn in an overlay.
fn drawn(places: &[Overlay]) -> Vec<&Node> {
    let mut nodes = Vec::new();
    for place in places {
        match place {
            Overlay::Drawn(node) => nodes.push(node),
            Overlay::Shown { inner, .. } => nodes.extend(drawn(inner)),
            Overlay::If { then, otherwise, .. } => nodes.extend(drawn(then).into_iter().chain(drawn(otherwise))),
        }
    }
    nodes
}

/// Every root in a lowered screen: its own, the functions', the overlay's.
fn roots<'a>(lowered: &'a Lowered) -> Vec<&'a Node> {
    let mut roots = vec![&lowered.root];
    roots.extend(lowered.functions.iter().map(|f: &Function| &f.body));
    roots.extend(drawn(&lowered.overlay));
    roots
}

fn each_node(lowered: &Lowered, f: &mut dyn FnMut(&Node)) {
    for root in roots(lowered) {
        walk(root, f);
    }
}

/// One tree, both emitters, every generated line: what the goldens hold each emitter to, they
/// hold both to from the same value.
#[test]
fn both_emitters_print_one_tree() {
    let mut printed = 0;
    for (app, options, screens) in examples().into_iter().filter(|(app, ..)| app != "big-app") {
        for screen in screens {
            let lowered = lower(&screen);
            let (kotlin, swift) = (twinui_dsl::kotlin::print(&lowered, &options), twinui_dsl::swift::print(&lowered));
            assert!(kotlin == golden(&app, &format!("{}Screen.kt", screen.name)), "{app}/{}: Compose", screen.name);
            assert!(swift == golden(&app, &format!("{}Screen.swift", screen.name)), "{app}/{}: SwiftUI", screen.name);
            printed += 1;
        }
    }
    assert!(printed >= 12, "{printed} screens");
}

/// A screen lowers to one tree: nothing in it depends on the order or the number of times it's
/// asked, so `twinui generate android` and `generate ios`, which each lower, get the same one.
#[test]
fn lowering_is_deterministic() {
    for (app, _, screens) in examples() {
        for screen in screens {
            let (first, second) = (lower(&screen), lower(&screen));
            assert_eq!(format!("{:?} {:?} {:?}", first.root, first.functions, first.overlay), format!("{:?} {:?} {:?}", second.root, second.functions, second.overlay), "{app}/{}", screen.name);
        }
    }
}

/// What's Kotlin's or Swift's is the emitters': the tree says what, not how.
#[test]
fn the_tree_holds_no_kotlin_or_swift() {
    const PLATFORM: &[&str] = &["Modifier", "fillMax", ".dp", "Alignment.", "Arrangement", "MaterialTheme", "@Composable", "ColumnScope", "RowScope", "VStack", "HStack", "ZStack", "some View", ".frame(", ".padding(", "store."];
    for (app, _, screens) in examples() {
        for screen in screens {
            let lowered = lower(&screen);
            let tree = format!("{:?} {:?} {:?}", lowered.root, lowered.functions, lowered.overlay);
            for word in PLATFORM {
                assert!(!tree.contains(word), "{app}/{}: `{word}` in the tree", screen.name);
            }
        }
    }
}

/// The emitters print the tree: the checker's elements and box aren't theirs to read.
#[test]
fn the_emitters_cant_see_the_checked_tree() {
    for (name, source) in [("kotlin.rs", include_str!("../src/kotlin.rs")), ("swift.rs", include_str!("../src/swift.rs"))] {
        for word in ["Element::", "Element,", "Modifiers", "thread_local!", "style.fill"] {
            assert!(!source.contains(word), "{name} says `{word}`");
        }
    }
}

/// What each element sits in follows from what it's in, the same for every element of every
/// example, in components' functions and iOS's overlay too. Uses and slots are in the walk.
#[test]
fn every_element_knows_its_parent() {
    let mut seen = [0; 5];
    for (app, _, screens) in examples() {
        for screen in screens {
            let lowered = lower(&screen);
            let expect = |children: &[Node], parent: Parent, what: &str| {
                for child in children {
                    assert_eq!(child.parent, parent, "{app}/{}: {what}", screen.name);
                }
            };
            each_node(&lowered, &mut |node| {
                seen[node.parent as usize] += 1;
                match &node.kind {
                    Kind::Column { children, .. } | Kind::Scroll { children, .. } | Kind::Modal { children, .. } => expect(children, Parent::Column, "a column's child"),
                    Kind::Row { children, .. } => expect(children, Parent::Row, "a row's child"),
                    Kind::Box { children, .. } => expect(children, Parent::Box, "a box's child"),
                    Kind::Flow { children, .. } => expect(children, Parent::Flow, "a flow's child"),
                    Kind::List { header, children, .. } => {
                        expect(header, Parent::Column, "a list's header");
                        expect(children, Parent::Row, "a list's row");
                    }
                    Kind::For { reorder: Some(_), children, .. } => expect(children, Parent::Column, "a dragged row's child"),
                    Kind::For { reorder: None, children, .. } => expect(children, node.parent, "a row's child, in what the `for` is in"),
                    Kind::If { then, otherwise, .. } => {
                        expect(&then.nodes, node.parent, "an `if`'s child");
                        expect(&otherwise.nodes, node.parent, "an `if`'s child");
                    }
                    Kind::Use { function, slots, .. } => {
                        let function = &lowered.functions[*function];
                        assert_eq!(function.parent, node.parent, "{app}/{}: a function is for one parent", screen.name);
                        assert_eq!(function.slots.len(), slots.len());
                        for ((_, place), children) in function.slots.iter().zip(slots) {
                            expect(children, *place, "a slot's child, where the slot is");
                        }
                    }
                    _ => {}
                }
            });
        }
    }
    assert!(seen.iter().all(|n| *n > 0), "each parent is met: {seen:?}");
}

/// What fills in what is decided once: nothing shares a Flow, nothing takes a Row's width.
#[test]
fn what_fills_follows_from_the_parent() {
    for (app, _, screens) in examples() {
        for screen in screens {
            let lowered = lower(&screen);
            each_node(&lowered, &mut |node| {
                let allowed: &[Fill] = match node.parent {
                    Parent::Root => &[Fill::Natural, Fill::Width, Fill::All],
                    Parent::Column => &[Fill::Natural, Fill::Width, Fill::Share, Fill::Rest],
                    Parent::Row => &[Fill::Natural, Fill::Share],
                    Parent::Box => &[Fill::Natural, Fill::Width, Fill::All],
                    Parent::Flow => &[Fill::Natural],
                };
                assert!(allowed.contains(&node.fill), "{app}/{}: {:?} in {:?}", screen.name, node.fill, node.parent);
                if matches!(node.kind, Kind::Scroll { .. } | Kind::List { .. }) && node.parent == Parent::Column {
                    assert_eq!(node.fill, Fill::Rest, "what scrolls takes what's left");
                }
                if matches!(node.kind, Kind::Spacer) && matches!(node.parent, Parent::Column | Parent::Row) {
                    assert_eq!(node.fill, Fill::Share, "a Spacer takes what's free");
                }
            });
        }
    }
}

/// A piece's parameters are locals of the rows around it, outermost first; in a function nothing
/// can move out, nor can the root.
#[test]
fn a_piece_reads_only_the_rows_around_it() {
    fn check(node: &Node, rows: &mut Vec<String>, at: &str) {
        let names: Vec<&String> = node.piece.reads.iter().map(|local| &local.name).collect();
        let places: Vec<usize> = names.iter().map(|name| rows.iter().rposition(|row| row == *name).unwrap_or_else(|| panic!("{at}: `{name}` isn't in {rows:?}"))).collect();
        assert!(places.windows(2).all(|w| w[0] < w[1]), "{at}: {names:?} out of order in {rows:?}");
        if let Kind::If { then, otherwise, .. } = &node.kind {
            for branch in [then, otherwise] {
                assert!(branch.piece.reads.iter().all(|local| rows.contains(&local.name)), "{at}");
            }
        }
        let depth = rows.len();
        match &node.kind {
            Kind::For { item, index, children, .. } => {
                rows.extend([item.clone(), index.clone()]);
                children.iter().for_each(|child| check(child, rows, at));
            }
            Kind::List { item, index, header, children, .. } => {
                header.iter().for_each(|child| check(child, rows, at));
                rows.extend([item.clone(), index.clone()]);
                children.iter().for_each(|child| check(child, rows, at));
            }
            other => other.children().into_iter().for_each(|child| check(child, rows, at)),
        }
        rows.truncate(depth);
    }
    let mut read = 0;
    for (app, _, screens) in examples() {
        for screen in screens {
            let lowered = lower(&screen);
            let at = format!("{app}/{}", screen.name);
            check(&lowered.root, &mut Vec::new(), &at);
            assert!(!lowered.root.piece.movable, "{at}");
            for function in &lowered.functions {
                walk(&function.body, &mut |node| assert!(!node.piece.movable, "{at}: a function's body stays whole"));
            }
            walk(&lowered.root, &mut |node| read += node.piece.reads.len());
        }
    }
    assert!(read > 150, "rows are read: {read}");
}

/// A function's body says each of its slots; a use passes what it declares.
#[test]
fn every_use_and_slot_is_lowered() {
    let (mut uses, mut slots) = (0, 0);
    for (app, _, screens) in examples() {
        for screen in screens {
            let lowered = lower(&screen);
            for function in &lowered.functions {
                let mut named = Vec::new();
                walk(&function.body, &mut |node| {
                    if let Kind::Slot(name) = &node.kind {
                        named.push(name.clone());
                    }
                });
                for (slot, _) in &function.slots {
                    assert!(named.contains(slot), "{app}/{}: {}'s `{slot}` isn't in its body", screen.name, function.component);
                    slots += 1;
                }
            }
            each_node(&lowered, &mut |node| {
                if let Kind::Use { function, args, .. } = &node.kind {
                    assert_eq!(lowered.functions[*function].params.len(), args.len(), "{app}/{}", screen.name);
                    uses += 1;
                }
            });
        }
    }
    assert!(uses >= 50 && slots >= 50, "{uses} uses, {slots} slots");
}

fn screen(tokens: proc_macro2::TokenStream) -> twinui_dsl::Screen {
    twinui_dsl::parse_screen(tokens, None).unwrap_or_else(|e| panic!("expected it to check: {e}"))
}

fn kotlin(lowered: &Lowered) -> String {
    twinui_dsl::kotlin::print(lowered, &twinui_dsl::KotlinOptions { package: "p".into(), bindings_package: "b".into(), library: "l".into() })
}

/// Nothing fills because of where it sits (D9d), at the root too: Compose's root Row and Flow
/// used to, and SwiftUI's didn't; SwiftUI's root Box with `fill: true` did, and Compose's didn't.
/// Compose's host gives the root the whole screen as its least, so a natural root lets go of it;
/// both put it at the top and the start.
#[test]
fn the_root_fills_by_the_same_rule_as_anything_else() {
    let row = screen(quote! { struct S { a: String } view { Row(gap: 8) { Text("x") } } });
    let lowered = lower(&row);
    assert_eq!(lowered.root.fill, Fill::Natural);
    assert!(kotlin(&lowered).contains("    modifier = modifier.wrapContentSize(Alignment.TopStart),\n"), "{}", kotlin(&lowered));
    let swift = twinui_dsl::swift::print(&lowered);
    assert_eq!(swift.matches("maxWidth").count(), 1, "{swift}");
    assert!(swift.contains("    .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)\n"), "{swift}");

    let filled = screen(quote! { struct S { a: String } view { Box(fill: true) { Text("x") } } });
    let lowered = lower(&filled);
    assert_eq!(lowered.root.fill, Fill::Width);
    assert!(kotlin(&lowered).contains("Box(modifier = modifier.fillMaxWidth()"), "{}", kotlin(&lowered));
    assert!(twinui_dsl::swift::print(&lowered).contains("maxWidth: .infinity"));

    let column = screen(quote! { struct S { a: String } view { Column { Text("x") } } });
    assert_eq!(lower(&column).root.fill, Fill::All, "the screen's root column is the screen");
    let column = screen(quote! { struct S { a: String } view { Column(fill: false) { Text("x") } } });
    assert_eq!(lower(&column).root.fill, Fill::Natural, "unless it says otherwise");
}

/// An Icon or a picture is drawn at its `size:`; `fill:`, like `width:`, is the box around it,
/// and what's drawn sits at the start of it, as a Text's words do. Compose stretched a picture to
/// the box and centered a symbol in it; SwiftUI drew both at their size at the start.
#[test]
fn what_fills_draws_a_symbol_or_a_picture_at_its_size_at_the_start() {
    let checked = screen(quote! {
        struct S { photo: String }
        view {
            Column {
                Row {
                    Icon("star.fill", decorative: true, fill: true)
                    Photo(photo, decorative: true, size: 24, fill: true)
                }
                Icon("star.fill", decorative: true, fill: true)
                Icon("star.fill", decorative: true, width: 60)
                Icon("star.fill", decorative: true, frame: 44)
                Icon("star.fill", decorative: true)
            }
        }
    });
    let lowered = lower(&checked);
    let Kind::Column { children, .. } = &lowered.root.kind else { panic!("a Column") };
    let Kind::Row { children: row, .. } = &children[0].kind else { panic!("a Row") };
    let at: Vec<_> = row.iter().chain(&children[1..]).map(|node| (node.fill, node.sized_at())).collect();
    assert_eq!(at, vec![
        (Fill::Share, Some(Place::TopStart)),
        (Fill::Share, Some(Place::TopStart)),
        (Fill::Width, Some(Place::TopStart)),
        (Fill::Natural, Some(Place::TopStart)),
        (Fill::Natural, Some(Place::Center)),
        (Fill::Natural, None),
    ]);

    let kotlin = kotlin(&lowered);
    for line in [
        "modifier = Modifier.weight(1f).wrapContentSize(Alignment.TopStart).size(20.dp),",
        "modifier = Modifier.weight(1f).wrapContentSize(Alignment.TopStart).size(24.dp).clipToBounds(),",
        "modifier = Modifier.fillMaxWidth().wrapContentSize(Alignment.TopStart).size(20.dp),",
        "modifier = Modifier.width(60.dp).wrapContentSize(Alignment.TopStart).size(20.dp),",
        "modifier = Modifier.size(44.dp).wrapContentSize().size(20.dp),",
        "modifier = Modifier.size(20.dp),",
    ] {
        assert!(kotlin.contains(line), "{line}\n{kotlin}");
    }
    let swift = twinui_dsl::swift::print(&lowered);
    assert_eq!(swift.matches(".frame(maxWidth: .infinity, alignment: .topLeading)").count(), 3, "{swift}");
    assert_eq!(swift.matches("maxWidth").count(), 4, "the root Column's too: {swift}");
    assert!(swift.contains(".frame(width: 60, alignment: .topLeading)"), "{swift}");
    assert!(swift.contains(".frame(width: 44, height: 44)"), "{swift}");
}

/// A row's locals are read from the tree, not out of the emitted text: a word in a literal isn't
/// a read, and an inner row's name hides the outer one's.
#[test]
fn a_piece_reads_what_it_reads() {
    let checked = screen(quote! {
        struct S { notes: Vec<Note>, tags: Vec<String> }
        struct Note { text: String, tags_shown: bool }
        impl S { fn remove(&mut self, at: u32) {} }
        view {
            Column {
                for note, at in notes {
                    Text("a note", id: "note")
                    for note in tags { Text(note) }
                    Button("Remove", action: remove(at))
                    Text(note.text)
                }
            }
        }
    });
    let lowered = lower(&checked);
    let Kind::Column { children, .. } = &lowered.root.kind else { panic!("a Column") };
    let Kind::For { children, .. } = &children[0].kind else { panic!("a for") };
    let reads = |node: &Node| node.piece.reads.iter().map(|local| (local.name.clone(), local.ty.clone())).collect::<Vec<_>>();
    assert_eq!(reads(&children[0]), vec![], "words in a literal and an ID");
    assert_eq!(reads(&children[1]), vec![], "the inner `note` is the `for`'s own");
    assert_eq!(reads(&children[2]), vec![("at".to_string(), RowType::Index)]);
    assert_eq!(reads(&children[3]), vec![("note".to_string(), RowType::Record("Note".into()))]);
}

/// `id:` on a `for` is on each row, in the tree both emitters get (it was dropped on one).
#[test]
fn an_id_on_a_for_is_on_every_row() {
    let checked = screen(quote! {
        struct S { tags: Vec<String> }
        view { Column { for tag in tags, id: "tag" { Text(tag) } } }
    });
    let lowered = lower(&checked);
    let Kind::Column { children, .. } = &lowered.root.kind else { panic!("a Column") };
    let Kind::For { children, .. } = &children[0].kind else { panic!("a for") };
    assert!(children[0].style.id.is_some(), "{children:?}");
}

/// A caption that names no color is the platform's secondary, once, and any other Text its text.
#[test]
fn a_text_with_no_color_is_decided_once() {
    let checked = screen(quote! {
        struct S { a: String }
        view { Column { Text("x", style: caption) Text("y") } }
    });
    let lowered = lower(&checked);
    let Kind::Column { children, .. } = &lowered.root.kind else { panic!("a Column") };
    assert!(matches!(&children[0].kind, Kind::Text { ink: Ink::Secondary, .. }));
    assert!(matches!(&children[1].kind, Kind::Text { ink: Ink::Platform, .. }));
}

/// A dragged row stacks its elements in a column of its own, whatever the `for` is in.
#[test]
fn a_dragged_rows_children_are_in_a_column() {
    let checked = screen(quote! {
        struct S { tags: Vec<String> }
        impl S { fn moved(&mut self, from: u32, to: u32) {} }
        view { Row { for tag in tags, reorder: moved { Text(tag) } } }
    });
    let lowered = lower(&checked);
    let Kind::Row { children, .. } = &lowered.root.kind else { panic!("a Row") };
    let Kind::For { children, .. } = &children[0].kind else { panic!("a for") };
    assert_eq!(children[0].parent, Parent::Column);
}

/// A slot's children sit where the slot is in the component, not where the use is.
#[test]
fn a_slots_children_sit_in_what_the_slot_is_in() {
    let checked = screen(quote! {
        struct S { a: String }
        component Badge(children) { Box(align: top_end) { children } }
        view { Column { Badge { Text("x") } } }
    });
    let lowered = lower(&checked);
    let Kind::Column { children, .. } = &lowered.root.kind else { panic!("a Column") };
    let Kind::Use { function, slots, .. } = &children[0].kind else { panic!("a use: {:?}", children[0].kind) };
    assert_eq!(lowered.functions[*function].slots[0].1, Parent::Box);
    assert_eq!(slots[0][0].parent, Parent::Box);
}

/// Runs are consecutive, cover every element once, and weigh at most the budget unless one
/// element alone does; under the budget nothing is cut.
#[test]
fn runs_cut_a_list_in_order_under_the_budget() {
    use twinui_dsl::lower::runs;
    assert!(runs(&[100, 200, 300], 600).is_empty());
    assert_eq!(runs(&[100, 200, 300, 50], 600), vec![0..3, 3..4]);
    assert_eq!(runs(&[700, 100, 100, 900, 10], 600), vec![0..1, 1..3, 3..4, 4..5]);
    // Every node of every example has a weight, and a run never splits what it can hold.
    for (_, _, screens) in examples() {
        for screen in &screens {
            let lowered = lower(screen);
            each_node(&lowered, &mut |node| {
                let weights: Vec<usize> = node.kind.children().iter().map(|c| c.weight()).collect();
                let cut = runs(&weights, 1_000);
                if let (Some(first), Some(last)) = (cut.first(), cut.last()) {
                    assert_eq!((first.start, last.end), (0, weights.len()));
                    assert!(cut.windows(2).all(|pair| pair[0].end == pair[1].start));
                }
                for run in &cut {
                    let weight: usize = weights[run.clone()].iter().sum();
                    assert!(run.len() == 1 || weight <= 1_000);
                    assert!(weights.get(run.end).is_none_or(|next| weight + next > 1_000));
                }
                assert!(weights.iter().all(|w| *w > 0));
            });
        }
    }
}
