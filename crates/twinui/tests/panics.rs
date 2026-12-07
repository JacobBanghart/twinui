//! A panic in a screen's code (decision D10b): one line naming the screen, the expression as
//! written and the view's line; then, off the phone, the state the panic left half-changed stops
//! every later read with that line, instead of panicking again in the next action's snapshot.

use std::panic::{AssertUnwindSafe, catch_unwind};

// What `screen!` exports against. Not `uniffi::setup_scaffolding!()`: the FFI functions it writes
// are named after the package, which is the library under test, and the linker can refuse the
// second copy (it does without incremental builds, as CI runs).
#[doc(hidden)]
pub struct UniFfiTag;

const VIEW_LINE: u32 = line!() + 12;

twinui::screen! {
    pub struct Probe { name: String }

    impl Probe {
        fn set_ada(&mut self) { self.name = "Ada".into(); }
        fn set_emile(&mut self) { self.name = "Émile".into(); }
    }

    view {
        Column {
            Text(&name[..name.len().min(1)])
            Button("Ada", action: set_ada)
            Button("Émile", action: set_emile)
        }
    }
}

fn message(panic: Box<dyn std::any::Any + Send>) -> String {
    panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(|s| s.to_string())).unwrap_or_default()
}

#[test]
fn a_panicking_expression_says_where_in_the_view_and_stops_the_screen_once() {
    let model = ProbeModel::new();
    model.set_ada();
    assert_eq!(model.expr_name_name_len_min_1(), "A");

    // The action lands, then the snapshot after it panics in the expression.
    let panic = catch_unwind(AssertUnwindSafe(|| model.set_emile())).expect_err("the expression panics on É");
    assert!(message(panic).contains("is not a char boundary"));
    let line = twinui::__private::first_panic().expect("the hook logged it");
    let expected = format!("Probe's view expression `&name[..name.len().min(1)]` at crates/twinui/tests/panics.rs:{VIEW_LINE}:");
    assert!(line.starts_with(&expected), "{line}\nwanted {expected}");
    assert!(line.contains("panicked: end byte index 1 is not a char boundary"), "{line}");

    // Every later use stops with that line, not a new panic of its own.
    for later in [&|| model.set_ada() as _, &|| drop(model.expr_name_name_len_min_1())] as [&dyn Fn(); 2] {
        let again = message(catch_unwind(AssertUnwindSafe(later)).expect_err("the screen can't go on"));
        assert!(again.starts_with("Probe can't go on after an earlier panic left its state half-changed: Probe's view expression"), "{again}");
    }
}
