//! The Notes model driven the way the generated SwiftUI and Compose drive it: through the
//! exported methods, with an observer standing in for the native store.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use notes::{NoteDetailModel, NotesModel, NotesObserver};

fn texts(model: &NotesModel) -> Vec<String> {
    model.notes().into_iter().map(|n| n.text).collect()
}

#[derive(Default)]
struct Counter(AtomicUsize);

impl NotesObserver for Counter {
    fn changed(&self, _names: Vec<String>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

/// What each change reported, as the native stores receive it.
#[derive(Default)]
struct Changes(std::sync::Mutex<Vec<Vec<String>>>);

impl NotesObserver for Changes {
    fn changed(&self, names: Vec<String>) {
        self.0.lock().unwrap().push(names);
    }
}

#[test]
fn changes_name_only_what_changed() {
    let model = NotesModel::new();
    let changes = Arc::new(Changes::default());
    model.observe(changes.clone());

    model.set_draft("M".into());
    model.set_draft("Mi".into());
    // Typing: only the field, nothing derived from it.
    model.set_draft("Mi".into());
    model.add();
    model.set_paused(true);

    let reported = changes.0.lock().unwrap().clone();
    assert_eq!(reported[0], ["draft"]);
    assert_eq!(reported[1], ["draft"]);
    assert!(reported[2].is_empty(), "the same text again changes nothing");
    assert_eq!(reported[3], ["draft", "notes", "has_notes", "summary", "latest", "status_line"]);
    assert_eq!(reported[4], ["paused"]);
}

#[test]
fn typing_and_adding_a_note() {
    let model = NotesModel::new();
    let counter = Arc::new(Counter::default());
    model.observe(counter.clone());

    assert_eq!(model.latest(), None);
    model.set_draft("  buy milk ".into());
    assert_eq!(model.draft(), "  buy milk ");
    model.add();
    assert_eq!(texts(&model), ["buy milk"]);
    assert!(model.notes()[0].added.ends_with(" UTC"), "{}", model.notes()[0].added);
    assert_eq!(model.draft(), "", "adding clears the field");
    assert_eq!(model.summary(), "1 note in orbit");
    assert_eq!(model.latest().as_deref(), Some("buy milk"));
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
    assert_eq!(texts(&model), ["a", "c"]);
    model.remove(9);
    assert_eq!(texts(&model), ["a", "c"], "a stale index is ignored");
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

mod capabilities {
    //! The buttons that reach the platform, with fakes standing in for the native adapters:
    //! what the app asks the phone to do is plain Rust and can be asserted.

    use std::sync::{Arc, Mutex};

    use notes::NotesModel;
    use twinui_contacts::{ContactsPlatform, Pick};
    use twinui_links::LinksPlatform;
    use twinui_notifications::{Alert, Channel, LegacyIds, LegacyTap, NotificationsPlatform, Ongoing};

    #[derive(Default)]
    struct Phone {
        alerts: Mutex<Vec<Alert>>,
        channels: Mutex<Vec<String>>,
        ongoing: Mutex<Option<Ongoing>>,
        opened: Mutex<Vec<String>>,
        exact: Mutex<Option<bool>>,
        exact_pages: Mutex<u32>,
        settings_pages: Mutex<u32>,
        watched: Mutex<Vec<String>>,
        number_pickers: Mutex<u32>,
    }

    impl NotificationsPlatform for Phone {
        fn enabled(&self) -> bool {
            true
        }
        fn exact_alarms(&self) -> Option<bool> {
            *self.exact.lock().unwrap()
        }
        fn open_exact_alarm_settings(&self) -> bool {
            *self.exact_pages.lock().unwrap() += 1;
            true
        }
        fn request_permission(&self) {}
        fn create_channel(&self, channel: Channel) {
            self.channels.lock().unwrap().push(channel.id);
        }
        fn schedule(&self, alert: Alert) {
            self.alerts.lock().unwrap().push(alert);
        }
        fn cancel(&self, _id: u32) {}
        fn cancel_all(&self) {}
        fn show_ongoing(&self, ongoing: Ongoing) -> bool {
            *self.ongoing.lock().unwrap() = Some(ongoing);
            true
        }
        fn hide_ongoing(&self) {
            *self.ongoing.lock().unwrap() = None;
        }
        fn open_settings(&self) -> bool {
            *self.settings_pages.lock().unwrap() += 1;
            true
        }
        fn cancel_legacy(&self, _: LegacyIds) {}
        fn delete_channel(&self, _: String) {}
        fn watch_extras(&self, names: Vec<String>) {
            *self.watched.lock().unwrap() = names;
        }
    }

    impl ContactsPlatform for Phone {
        fn pick(&self) {
            unreachable!("Notes picks numbers, not contacts")
        }
        fn pick_phone(&self) {
            *self.number_pickers.lock().unwrap() += 1;
        }
        fn permission(&self) -> twinui_contacts::ContactsPermission {
            unreachable!("Notes never reads the address book")
        }
        fn request_permission(&self) {}
        fn find(&self, _: u64, _: String) {}
    }

    impl LinksPlatform for Phone {
        fn open_url(&self, id: u64, url: String) {
            self.opened.lock().unwrap().push(url);
            twinui_links::links_open_finished(id, true);
        }
        fn compose_text(&self, _: Vec<String>, _: String) {}
    }

    /// The installed platforms are the process's: one of these tests at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    /// The row shows while the phone holds exact alarms back, opens the system's page, and goes
    /// when the app comes back to find them allowed, with no restart.
    #[test]
    fn exact_alarms_are_asked_for_and_noticed() {
        let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let phone = Arc::new(Phone::default());
        twinui_notifications::install_notifications_platform(phone.clone());
        let model = NotesModel::new();

        model.check_alarms();
        assert!(!model.alarms_off(), "nothing to allow where there's no such setting");

        *phone.exact.lock().unwrap() = Some(false);
        model.check_alarms();
        assert!(model.alarms_off());
        model.allow_alarms();
        assert_eq!(*phone.exact_pages.lock().unwrap(), 1);

        *phone.exact.lock().unwrap() = Some(true);
        model.check_alarms();
        assert!(!model.alarms_off());
    }

    #[test]
    fn reminder_focus_and_call() {
        let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let phone = Arc::new(Phone::default());
        twinui_notifications::install_notifications_platform(phone.clone());
        twinui_links::install_links_platform(phone.clone());
        let model = NotesModel::new();
        model.set_draft("Water the plants".into());
        model.add();

        let before = twinui_notifications::now_ms();
        model.remind();
        let alerts = phone.alerts.lock().unwrap().clone();
        assert_eq!(alerts.len(), 1);
        assert_eq!((alerts[0].channel.as_str(), alerts[0].body.as_str()), ("reminders", "Water the plants"));
        assert!((before + 10_000..before + 11_000).contains(&alerts[0].at_ms), "due in 10 s");
        assert_eq!(*phone.channels.lock().unwrap(), ["reminders"], "the channel exists before the alert");
        assert_eq!(model.status_line(), "Reminder in 10 seconds");

        model.focus();
        let ongoing = phone.ongoing.lock().unwrap().clone().expect("an ongoing countdown");
        assert_eq!(ongoing.body, "1 note in orbit to work through");
        assert!(ongoing.ends_at_ms.unwrap() >= before + 60_000);
        // The slider (a native view) sets the length through the field's setter.
        model.set_focus_minutes(5.0);
        model.focus();
        let ongoing = phone.ongoing.lock().unwrap().clone().expect("an ongoing countdown");
        assert!(ongoing.ends_at_ms.unwrap() >= before + 300_000);
        assert_eq!(model.status_line(), "Focusing for 5 min");
        model.stop_focus();
        assert!(phone.ongoing.lock().unwrap().is_none());

        model.call();
        assert_eq!(*phone.opened.lock().unwrap(), ["tel:+15550100"]);
        // The phone's answer, on the UI thread, to the one model the app shows.
        twinui::task::settle();
        assert_eq!(NotesModel::shared().status_line(), "Dialing support");
    }

    #[test]
    fn a_tapped_reminder_is_pushed_to_the_screen() {
        let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        // The app's start (twinui.toml `start`) says who hears of taps; the adapter reports one.
        notes::start();
        let model = NotesModel::shared();
        model.call();
        twinui_notifications::notification_opened(1);
        // On the UI thread, after the adapter's call: settle() runs that queue here.
        twinui::task::settle();
        assert_eq!(model.status_line(), "Opened from the reminder");
        // Another alert's tap isn't the reminder's.
        model.call();
        twinui_notifications::notification_opened(2);
        twinui::task::settle();
        assert_ne!(model.status_line(), "Opened from the reminder");
    }

    /// The number picker, then what the person picked on the status line.
    #[test]
    fn a_picked_number_shows() {
        let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let phone = Arc::new(Phone::default());
        twinui_contacts::install_contacts_platform(phone.clone());
        let model = NotesModel::shared();
        model.pick_number();
        assert_eq!(*phone.number_pickers.lock().unwrap(), 1);
        twinui_contacts::contacts_picked(Pick::Picked { name: "Ada Lovelace".into(), phone: "+1 555 0100".into() });
        twinui::task::settle();
        assert_eq!(model.status_line(), "Picked Ada Lovelace, +1 555 0100");
    }

    /// The settings button opens the system's page; a tap on a reminder an earlier Notes posted
    /// (its intent's `open_note`) reaches the status line too, with what it carried.
    #[test]
    fn notification_settings_and_an_older_reminder() {
        let _serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let phone = Arc::new(Phone::default());
        twinui_notifications::install_notifications_platform(phone.clone());
        notes::start();
        assert_eq!(*phone.watched.lock().unwrap(), [notes::LEGACY_EXTRA], "the adapter watches for the extra");
        let model = NotesModel::shared();
        model.notification_settings();
        assert_eq!(*phone.settings_pages.lock().unwrap(), 1);

        let extras = [(notes::LEGACY_EXTRA.to_string(), "true".to_string())].into_iter().collect();
        twinui_notifications::notification_legacy_opened(LegacyTap { identifier: None, extras });
        twinui::task::settle();
        assert_eq!(model.status_line(), "Opened from an older reminder (open_note=true)");
    }
}

#[test]
fn opening_a_note_and_deleting_it_from_its_screen() {
    // The app's own models: the detail screen updates the list's.
    let notes = NotesModel::shared();
    notes.clear();
    for text in ["First", "Second"] {
        notes.set_draft(text.into());
        notes.add();
    }
    twinui::navigation::navigation_start("Notes".into());

    notes.open(1);
    assert_eq!(twinui::navigation::stack(), ["Notes", "NoteDetail"]);
    let detail = NoteDetailModel::shared();
    assert_eq!(detail.text(), "Second");
    assert!(detail.added().ends_with(" UTC"));

    detail.delete();
    assert_eq!(texts(&notes), ["First"]);
    assert_eq!(twinui::navigation::stack(), ["Notes"], "back on the list");
    assert!(!twinui::navigation::back(), "the root stays");
}

/// What `f` does on its own thread, or None if it hangs (a deadlock).
fn within_seconds<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> Option<std::thread::Result<T>> {
    let (done, finished) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let _ = done.send(std::panic::catch_unwind(std::panic::AssertUnwindSafe(f)));
    });
    finished.recv_timeout(std::time::Duration::from_secs(5)).ok()
}

/// `with_state` from one of the screen's own actions would wait for the lock that action holds:
/// it panics as `update` does there (decision A4), with the words to fix it, rather than hang.
#[test]
fn reading_the_state_inside_its_own_action_panics() {
    let model = NotesModel::new();
    let inner = model.clone();
    let result = within_seconds(move || model.update(|_| inner.with_state(|_| ()))).expect("a panic, not a deadlock");
    let panic = result.expect_err("it can't read");
    let message = panic.downcast_ref::<String>().cloned().or_else(|| panic.downcast_ref::<&str>().map(ToString::to_string)).unwrap_or_default();
    assert!(message.contains("own actions"), "{message}");
}

/// The same for a getter, and for `update` or a read from inside `with_state`.
#[test]
fn a_read_inside_a_read_panics() {
    let model = NotesModel::new();
    let inner = model.clone();
    let nested = within_seconds(move || model.with_state(|_| inner.with_state(|_| ())));
    assert!(nested.expect("a panic, not a deadlock").is_err());

    let model = NotesModel::new();
    let inner = model.clone();
    let getter = within_seconds(move || model.update(|_| drop(inner.notes())));
    assert!(getter.expect("a panic, not a deadlock").is_err());

    let model = NotesModel::new();
    let inner = model.clone();
    let update = within_seconds(move || model.with_state(|_| inner.update(|_| ())));
    assert!(update.expect("a panic, not a deadlock").is_err());
}
