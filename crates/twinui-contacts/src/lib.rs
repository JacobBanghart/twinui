//! Pick a person from the address book with the platform's own picker: Android asks for the
//! contacts permission first and shows its contact list; iOS shows CNContactPickerViewController
//! (no permission: the picker runs outside the app). The answer comes back to a closure.
//!
//! ```ignore
//! twinui_contacts::pick(|pick| match pick {
//!     Pick::Picked { name, phone } => …,
//!     Pick::Denied => …,
//!     Pick::Cancelled | Pick::Failed => {}
//! });
//! ```

use std::sync::{Arc, Mutex, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// How a pick ended.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum Pick {
    /// The person's name and their first phone number (either may be empty).
    Picked { name: String, phone: String },
    /// The app may not read the address book.
    Denied,
    Cancelled,
    /// Something went wrong reading the person.
    Failed,
}

/// The native side: twinui-contacts' Kotlin and Swift implement it, and install it at startup.
#[uniffi::export(with_foreign)]
pub trait ContactsPlatform: Send + Sync {
    /// Shows the picker; the answer comes back through [`contacts_picked`].
    fn pick(&self);
}

static PLATFORM: RwLock<Option<Arc<dyn ContactsPlatform>>> = RwLock::new(None);
static ANSWER: Mutex<Option<Box<dyn FnOnce(Pick) + Send>>> = Mutex::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_contacts_platform(platform: Arc<dyn ContactsPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Shows the picker; `answer` gets how it ended.
pub fn pick(answer: impl FnOnce(Pick) + Send + 'static) {
    *ANSWER.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(answer));
    let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
    match platform {
        Some(platform) => platform.pick(),
        None => {
            log::warn!("twinui-contacts: no platform installed");
            contacts_picked(Pick::Failed);
        }
    }
}

/// The native adapter, when the picker is done.
#[uniffi::export]
pub fn contacts_picked(pick: Pick) {
    let answer = ANSWER.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(answer) = answer {
        answer(pick);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake;
    impl ContactsPlatform for Fake {
        fn pick(&self) {
            contacts_picked(Pick::Picked { name: "Rosa Diaz".into(), phone: "+15559876543".into() });
        }
    }

    #[test]
    fn the_answer_reaches_the_closure() {
        install_contacts_platform(Arc::new(Fake));
        let got = Arc::new(Mutex::new(None));
        let seen = got.clone();
        pick(move |p| *seen.lock().unwrap() = Some(p));
        assert_eq!(*got.lock().unwrap(), Some(Pick::Picked { name: "Rosa Diaz".into(), phone: "+15559876543".into() }));
    }
}
