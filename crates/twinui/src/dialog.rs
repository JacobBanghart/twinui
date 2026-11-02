//! The platform's own alert dialog, from Rust: Android's `AlertDialog`, iOS's
//! `UIAlertController`; and its date picker ([`date`]). One at a time; the answer comes back to a Rust closure, which usually
//! changes a screen's state through its model:
//!
//! ```ignore
//! twinui::dialog::confirm(title, message, cancel, "Delete", true, || {
//!     ContactsModel::shared().update(|contacts| contacts.delete_editing());
//! });
//! ```

use std::sync::{Arc, Mutex, PoisonError};

/// One button: its words and how it looks.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct DialogButton {
    pub label: String,
    /// "default", "cancel" or "destructive".
    pub role: String,
}

/// What the runtime shows.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct DialogRequest {
    pub title: String,
    pub message: String,
    pub buttons: Vec<DialogButton>,
}

/// A day on the calendar (month and day from 1).
#[derive(uniffi::Record, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Day {
    pub year: i32,
    pub month: u32,
    pub day: u32,
}

/// What the runtime shows for [`date`].
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct DateRequest {
    pub initial: Day,
    /// The last day it offers (today, for a birthday), if any.
    pub latest: Option<Day>,
    /// The buttons' words, where the platform's picker shows the app's (iOS's sheet).
    pub done: String,
    pub cancel: String,
}

/// The runtime's side: shows a request (and dismisses nothing; an answer ends it).
#[uniffi::export(with_foreign)]
pub trait DialogPresenter: Send + Sync {
    fn present(&self, request: DialogRequest);
    /// The platform's date picker; the answer comes back through [`dialog_date_answered`].
    fn present_date(&self, request: DateRequest);
}

type Answer = Box<dyn FnOnce(usize) + Send>;
type DateAnswer = Box<dyn FnOnce(Day) + Send>;

static PRESENTER: Mutex<Option<Arc<dyn DialogPresenter>>> = Mutex::new(None);
static PENDING: Mutex<Option<Answer>> = Mutex::new(None);
static DATE_PENDING: Mutex<Option<DateAnswer>> = Mutex::new(None);

/// Shows a dialog; `answer` gets the index of the button tapped.
pub fn show(title: &str, message: &str, buttons: Vec<DialogButton>, answer: impl FnOnce(usize) + Send + 'static) {
    *PENDING.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(answer));
    let presenter = PRESENTER.lock().unwrap_or_else(PoisonError::into_inner).clone();
    if let Some(presenter) = presenter {
        presenter.present(DialogRequest { title: title.into(), message: message.into(), buttons });
    }
}

/// A message with one button that only closes it.
pub fn alert(title: &str, message: &str, ok: &str) {
    show(title, message, vec![DialogButton { label: ok.into(), role: "default".into() }], |_| {});
}

/// Cancel or go ahead; `then` runs only on going ahead. `destructive` marks it as such.
pub fn confirm(title: &str, message: &str, cancel: &str, confirm: &str, destructive: bool, then: impl FnOnce() + Send + 'static) {
    let role = if destructive { "destructive" } else { "default" };
    let buttons = vec![
        DialogButton { label: cancel.into(), role: "cancel".into() },
        DialogButton { label: confirm.into(), role: role.into() },
    ];
    show(title, message, buttons, move |index| {
        if index == 1 {
            then();
        }
    });
}

/// The platform's date picker (Android's `DatePickerDialog`, a wheel `UIDatePicker` in a sheet on
/// iOS), open at `initial`; `chosen` runs only when a day is picked, not on cancel.
pub fn date(initial: Day, latest: Option<Day>, done: &str, cancel: &str, chosen: impl FnOnce(Day) + Send + 'static) {
    *DATE_PENDING.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(chosen));
    let presenter = PRESENTER.lock().unwrap_or_else(PoisonError::into_inner).clone();
    if let Some(presenter) = presenter {
        presenter.present_date(DateRequest { initial, latest, done: done.into(), cancel: cancel.into() });
    }
}

/// The runtime, when the date picker closes: the day picked, or none if cancelled.
#[uniffi::export]
pub fn dialog_date_answered(day: Option<Day>) {
    let chosen = DATE_PENDING.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let (Some(chosen), Some(day)) = (chosen, day) {
        chosen(day);
    }
}

/// The runtime, at startup.
#[uniffi::export]
pub fn dialog_presenter(presenter: Arc<dyn DialogPresenter>) {
    *PRESENTER.lock().unwrap_or_else(PoisonError::into_inner) = Some(presenter);
}

/// The runtime, when a button is tapped (or the dialog is cancelled: the cancel button's index).
#[uniffi::export]
pub fn dialog_answered(index: u32) {
    let answer = PENDING.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(answer) = answer {
        answer(index as usize);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    struct Shown(Mutex<Vec<DialogRequest>>);
    impl DialogPresenter for Shown {
        fn present(&self, request: DialogRequest) {
            self.0.lock().unwrap().push(request);
        }
        fn present_date(&self, _: DateRequest) {}
    }

    #[test]
    fn confirm_runs_only_on_going_ahead() {
        let shown = Arc::new(Shown(Mutex::new(Vec::new())));
        dialog_presenter(shown.clone());
        static RAN: AtomicBool = AtomicBool::new(false);
        confirm("Delete?", "Gone for good.", "Cancel", "Delete", true, || RAN.store(true, Ordering::SeqCst));
        assert_eq!(shown.0.lock().unwrap()[0].buttons[1].role, "destructive");
        dialog_answered(0);
        assert!(!RAN.load(Ordering::SeqCst));
        confirm("Delete?", "Gone for good.", "Cancel", "Delete", true, || RAN.store(true, Ordering::SeqCst));
        dialog_answered(1);
        assert!(RAN.load(Ordering::SeqCst));
    }

    #[test]
    fn a_date_runs_only_when_one_is_picked() {
        static PICKED: Mutex<Option<Day>> = Mutex::new(None);
        let day = Day { year: 1940, month: 1, day: 1 };
        date(day, None, "Done", "Cancel", |d| *PICKED.lock().unwrap() = Some(d));
        dialog_date_answered(None);
        assert_eq!(*PICKED.lock().unwrap(), None);
        date(day, None, "Done", "Cancel", |d| *PICKED.lock().unwrap() = Some(d));
        dialog_date_answered(Some(Day { year: 1950, month: 6, day: 15 }));
        assert_eq!(*PICKED.lock().unwrap(), Some(Day { year: 1950, month: 6, day: 15 }));
    }
}
