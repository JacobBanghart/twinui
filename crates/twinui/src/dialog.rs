//! The platform's own alert dialog, from Rust: Android's `AlertDialog`, iOS's
//! `UIAlertController`. One at a time; the answer comes back to a Rust closure, which usually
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

/// The runtime's side: shows a request (and dismisses nothing; an answer ends it).
#[uniffi::export(with_foreign)]
pub trait DialogPresenter: Send + Sync {
    fn present(&self, request: DialogRequest);
}

type Answer = Box<dyn FnOnce(usize) + Send>;

static PRESENTER: Mutex<Option<Arc<dyn DialogPresenter>>> = Mutex::new(None);
static PENDING: Mutex<Option<Answer>> = Mutex::new(None);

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
}
