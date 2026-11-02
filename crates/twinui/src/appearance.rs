//! The app's own light or dark choice, over the system's: `twinui::appearance::set(Appearance::Dark)`.
//! It holds for the app's whole UI (the theme.toml colors, the platform's dialogs and system
//! bars) until set again. The choice isn't saved: an app that keeps it sets it again at startup.

use std::sync::{Arc, Mutex, PoisonError, RwLock};

/// Light, dark, or whatever the system shows.
#[derive(uniffi::Enum, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Appearance {
    #[default]
    System,
    Light,
    Dark,
}

/// The runtime's side: applies a choice to the app's windows.
#[uniffi::export(with_foreign)]
pub trait AppearancePlatform: Send + Sync {
    fn apply(&self, appearance: Appearance);
}

static PLATFORM: RwLock<Option<Arc<dyn AppearancePlatform>>> = RwLock::new(None);
static CHOSEN: Mutex<Appearance> = Mutex::new(Appearance::System);

/// The runtime, at startup. A choice made before it (by the app's startup code) applies now.
#[uniffi::export]
pub fn appearance_platform(platform: Arc<dyn AppearancePlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform.clone());
    platform.apply(current());
}

/// Makes the app light, dark, or follow the system.
pub fn set(appearance: Appearance) {
    *CHOSEN.lock().unwrap_or_else(PoisonError::into_inner) = appearance;
    let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
    if let Some(platform) = platform {
        platform.apply(appearance);
    }
}

/// The app's choice; [`Appearance::System`] until it makes one.
#[uniffi::export(name = "appearance_current")]
pub fn current() -> Appearance {
    *CHOSEN.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Recorder(Mutex<Vec<Appearance>>);

    impl AppearancePlatform for Recorder {
        fn apply(&self, appearance: Appearance) {
            self.0.lock().unwrap().push(appearance);
        }
    }

    #[test]
    fn a_choice_before_the_runtime_applies_when_it_starts() {
        set(Appearance::Dark);
        let recorder = Arc::new(Recorder::default());
        appearance_platform(recorder.clone());
        set(Appearance::System);
        assert_eq!(*recorder.0.lock().unwrap(), [Appearance::Dark, Appearance::System]);
        assert!(crate::platform::dark_mode() == crate::platform::system_dark_mode());
    }
}
