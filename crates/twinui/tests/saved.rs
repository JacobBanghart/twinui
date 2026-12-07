//! `#[saved]` fields across the end of the process: what one process's models saved, another's
//! take back, whether the model is made before the restore or after it.

use twinui::saved::{saved_restore, saved_state};

// What `screen!` exports against (see tests/panics.rs).
#[doc(hidden)]
pub struct UniFfiTag;

twinui::screen! {
    pub struct Compose {
        #[saved]
        draft: String,
        #[saved]
        tags: Vec<String>,
        #[saved]
        due: Option<twinui::Date>,
        sending: bool,
    }

    impl Compose {
        fn send(&mut self) { self.sending = true; }
    }

    view {
        Column {
            Text(draft.clone())
            Button("Send", action: send)
        }
    }
}

twinui::screen! {
    pub struct Filter {
        #[saved]
        chosen: u32,
    }

    impl Filter {
        fn next(&mut self) { self.chosen += 1; }
    }

    view {
        Button("Next", action: next)
    }
}

/// As another process wrote it: the first line names the writer.
fn from_another_process(saved: &str) -> String {
    let (header, rest) = saved.split_once('\n').unwrap();
    let (format, _) = header.split_once('\t').unwrap();
    format!("{format}\tanother\n{rest}")
}

#[test]
fn saved_fields_come_back_in_a_new_process_and_the_rest_start_over() {
    let compose = ComposeModel::shared();
    compose.update(|state| {
        state.draft = "Back at 6, don't wait".into();
        state.tags = vec!["home".into(), String::new()];
        state.due = twinui::Date::new(2026, 3, 1);
        state.sending = true;
    });
    let saved = saved_state();
    assert!(saved.contains("Compose\tdraft\tBack%20at%206,%20don't%20wait\n"), "{saved}");
    assert!(!saved.contains("sending"), "{saved}");

    // The process that saved it ignores it: its own state is current.
    compose.update(|state| state.draft = "Back at 7".into());
    saved_restore(saved.clone());
    assert_eq!(compose.with_state(|s| s.draft.clone()), "Back at 7");

    // A new process: the model (made by the app's start, say) takes the fields back, and keeps
    // what wasn't saved.
    compose.update(|state| *state = Compose::default());
    let restored = from_another_process(&saved) + "Filter\tchosen\t3\n" + "Compose\tgone\tx\n";
    saved_restore(restored);
    compose.with_state(|state| {
        assert_eq!(state.draft, "Back at 6, don't wait");
        assert_eq!(state.tags, ["home", ""]);
        assert_eq!(state.due, twinui::Date::new(2026, 3, 1));
        assert!(!state.sending);
    });

    // A screen with no model yet takes its fields when it's made.
    let filter = FilterModel::shared();
    assert_eq!(filter.with_state(|s| s.chosen), 3);
    filter.next();
    assert!(saved_state().contains("Filter\tchosen\t4\n"));

    // A value that doesn't read back leaves the field as it was.
    saved_restore(from_another_process(&saved_state()).replace("Filter\tchosen\t4", "Filter\tchosen\tmany"));
    assert_eq!(filter.with_state(|s| s.chosen), 4);
}
