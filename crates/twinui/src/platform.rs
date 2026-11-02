//! What only the platform knows about the app's surroundings, told to Rust by the twinui runtime
//! when the app starts (and again when it changes), so an app's logic can use it without any
//! Kotlin or Swift of its own.
//!
//! ```ignore
//! let store = Store::open(twinui::platform::data_dir().join("SQLite/app.db"))?;
//! let strings = translations.translator(&twinui::platform::language(), "home");
//! ```

use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock, PoisonError};

static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();
static LOCALE: Mutex<String> = Mutex::new(String::new());
static DARK: AtomicBool = AtomicBool::new(false);
type LinkHandler = Box<dyn Fn(&str) + Send + Sync>;
static LINKS: Mutex<Option<LinkHandler>> = Mutex::new(None);

/// Handles the links the app is opened with (twinui.toml `links` names their schemes).
pub fn on_link(handle: impl Fn(&str) + Send + Sync + 'static) {
    *LINKS.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(handle));
}

/// The runtime, when the app is opened with a link.
#[uniffi::export]
pub fn platform_opened(url: String) {
    if let Some(handle) = LINKS.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
        handle(&url);
    }
}

/// The app's private files directory: Android's `filesDir`, iOS's Documents. Backed up and
/// kept across updates on both; removed with the app.
///
/// Panics before the runtime has started (it does before any screen or capability runs), or in
/// a host test; tests can call [`platform_started`] first.
pub fn data_dir() -> PathBuf {
    DATA_DIR.get().cloned().expect("twinui::platform::data_dir() before the runtime started")
}

/// The user's locale as a BCP 47 tag ("en-US", "es-419"); "en" before the runtime starts.
pub fn locale() -> String {
    let locale = LOCALE.lock().unwrap_or_else(PoisonError::into_inner);
    if locale.is_empty() { "en".into() } else { locale.clone() }
}

/// The locale's language alone ("en" for "en-US").
pub fn language() -> String {
    locale().split(['-', '_']).next().unwrap_or("en").to_owned()
}

/// Whether the system shows dark mode right now.
pub fn dark_mode() -> bool {
    DARK.load(Ordering::Relaxed)
}

/// The runtime, at startup. The data directory is set once; later calls only update the rest.
#[uniffi::export]
pub fn platform_started(data_dir: String, locale: String, dark_mode: bool) {
    let _ = DATA_DIR.set(PathBuf::from(data_dir));
    platform_changed(locale, dark_mode);
}

/// The runtime, when the locale or the appearance changes while the app runs.
#[uniffi::export]
pub fn platform_changed(locale: String, dark_mode: bool) {
    *LOCALE.lock().unwrap_or_else(PoisonError::into_inner) = locale;
    DARK.store(dark_mode, Ordering::Relaxed);
}

#[cfg(test)]
mod tests {
    #[test]
    fn language_is_the_locales_first_part() {
        super::platform_started("/tmp/app".into(), "es-419".into(), true);
        assert_eq!(super::language(), "es");
        assert!(super::dark_mode());
        assert_eq!(super::data_dir(), std::path::PathBuf::from("/tmp/app"));
        super::platform_changed("en_GB".into(), false);
        assert_eq!(super::language(), "en");
        assert!(!super::dark_mode());
    }
}
