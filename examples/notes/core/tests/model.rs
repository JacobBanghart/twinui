//! The Notes model driven the way the generated SwiftUI and Compose drive it: through the
//! exported methods, with an observer standing in for the native store.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use notes_core::{NotesModel, NotesObserver};

#[derive(Default)]
struct Counter(AtomicUsize);

impl NotesObserver for Counter {
    fn changed(&self) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn typing_and_adding_a_note() {
    let model = NotesModel::new();
    let counter = Arc::new(Counter::default());
    model.observe(counter.clone());

    model.set_draft("  buy milk ".into());
    assert_eq!(model.draft(), "  buy milk ");
    model.add();
    assert_eq!(model.notes(), ["buy milk"]);
    assert_eq!(model.draft(), "", "adding clears the field");
    assert_eq!(model.summary(), "1 note in orbit");
    assert_eq!(counter.0.load(Ordering::SeqCst), 2, "one change per call");
}

#[test]
fn blank_drafts_add_nothing() {
    let model = NotesModel::new();
    model.set_draft("   ".into());
    model.add();
    assert!(model.notes().is_empty());
    assert_eq!(model.summary(), "No notes in orbit");
}

#[test]
fn removing_by_row_index_and_clearing() {
    let model = NotesModel::new();
    for note in ["a", "b", "c"] {
        model.set_draft(note.into());
        model.add();
    }
    model.remove(1);
    assert_eq!(model.notes(), ["a", "c"]);
    model.remove(9);
    assert_eq!(model.notes(), ["a", "c"], "a stale index is ignored");
    assert_eq!(model.summary(), "2 notes in orbit");
    model.clear();
    assert!(model.notes().is_empty());
}

#[test]
fn the_canvas_sees_the_state() {
    let model = NotesModel::new();
    model.set_draft("x".into());
    model.add();
    model.set_paused(true);
    assert!(model.paused());
    // What the shader gets as twin.user on the next frame.
    assert_eq!(model.with_state(|s| s.orbit_uniforms()), [1.0, 1.0, 0.0, 0.0]);
    // Off the target platforms, attaching fails cleanly instead of touching a bad pointer.
    assert!(!model.canvas_0().attach_android(0, 10, 10));
}
