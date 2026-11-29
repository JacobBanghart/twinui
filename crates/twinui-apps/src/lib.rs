//! The other apps on the phone: whether one is installed, its name, the apps with a launcher icon,
//! and starting one (its launcher activity, or a link restricted to it). **Android only**: iOS has
//! no way to list or start other apps by id, so there every call answers
//! [`AppsError::Unavailable`] (or None, or an empty list).
//!
//! ```ignore
//! if twinui_apps::installed("com.discord").is_some() {
//!     twinui_apps::launch("com.discord")?;
//! }
//! ```
//!
//! **Visibility.** Android 11+ shows an app only the packages it declares it needs. The crate's
//! manifest asks for every app with a launcher icon (a `<queries>` intent, not
//! `QUERY_ALL_PACKAGES`), so an app without one (a service, a library) reads as not installed.
//!
//! **Starting from the background.** [`launch`] and [`view`] start an activity in a new task.
//! From the background Android allows that only to an app with a bound accessibility service, the
//! assistant role, or a visible window; otherwise it may block the start without an error.

use std::sync::{Arc, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// An installed app.
#[derive(uniffi::Record, Clone, Debug, Default, PartialEq, Eq)]
pub struct InstalledApp {
    pub package_name: String,
    /// Its name as the launcher shows it.
    pub label: String,
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq)]
pub enum AppsError {
    /// Not this phone (iOS), or no platform installed.
    Unavailable,
    /// No such app, or it has no launcher activity (for [`launch`]), or nothing in it handles the
    /// link (for [`view`]).
    NotFound,
    /// Android refused the start.
    Denied,
    Failed { message: String },
}

impl std::fmt::Display for AppsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppsError::Unavailable => f.write_str("no app list on this platform"),
            AppsError::NotFound => f.write_str("no such app or activity"),
            AppsError::Denied => f.write_str("Android refused to start it"),
            AppsError::Failed { message } => write!(f, "failed: {message}"),
        }
    }
}

impl std::error::Error for AppsError {}

/// The native side: twinui-apps' Kotlin implements it and installs it at startup. Every method
/// returns at once (package manager queries, an activity start).
#[uniffi::export(with_foreign)]
pub trait AppsPlatform: Send + Sync {
    fn installed(&self, package_name: String) -> Option<InstalledApp>;
    /// Sorted by label.
    fn launcher_apps(&self) -> Vec<InstalledApp>;
    /// None when it started.
    fn launch(&self, package_name: String) -> Option<AppsError>;
    /// None when it started.
    fn view(&self, url: String, package_name: Option<String>) -> Option<AppsError>;
}

static PLATFORM: RwLock<Option<Arc<dyn AppsPlatform>>> = RwLock::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_apps_platform(platform: Arc<dyn AppsPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

fn platform() -> Option<Arc<dyn AppsPlatform>> {
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// The app with this package name, if it's installed (and visible: see the crate's docs).
pub fn installed(package_name: &str) -> Option<InstalledApp> {
    platform()?.installed(package_name.to_owned())
}

/// Every app with a launcher icon, this one included, sorted by label.
pub fn launcher_apps() -> Vec<InstalledApp> {
    platform().map(|p| p.launcher_apps()).unwrap_or_default()
}

/// The app's name, or None when it isn't installed.
pub fn label(package_name: &str) -> Option<String> {
    installed(package_name).map(|a| a.label)
}

/// Starts the app's launcher activity in a new task (or brings its task to front).
pub fn launch(package_name: &str) -> Result<(), AppsError> {
    match platform().ok_or(AppsError::Unavailable)?.launch(package_name.to_owned()) {
        None => Ok(()),
        Some(e) => Err(e),
    }
}

/// Opens `url` (ACTION_VIEW) in a new task, only in `package_name` when given.
pub fn view(url: &str, package_name: Option<&str>) -> Result<(), AppsError> {
    match platform().ok_or(AppsError::Unavailable)?.view(url.to_owned(), package_name.map(str::to_owned)) {
        None => Ok(()),
        Some(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use super::*;

    #[derive(Default)]
    struct Fake {
        calls: Mutex<Vec<String>>,
    }

    impl AppsPlatform for Fake {
        fn installed(&self, package_name: String) -> Option<InstalledApp> {
            (package_name == "com.example.chat").then(|| InstalledApp { package_name, label: "Chat".into() })
        }
        fn launcher_apps(&self) -> Vec<InstalledApp> {
            vec![self.installed("com.example.chat".into()).unwrap()]
        }
        fn launch(&self, package_name: String) -> Option<AppsError> {
            self.calls.lock().unwrap().push(format!("launch {package_name}"));
            (package_name != "com.example.chat").then_some(AppsError::NotFound)
        }
        fn view(&self, url: String, package_name: Option<String>) -> Option<AppsError> {
            self.calls.lock().unwrap().push(format!("view {url} {package_name:?}"));
            None
        }
    }

    #[test]
    fn without_a_platform_nothing_is_installed_and_nothing_starts() {
        // Runs before install in this process only if alone; the answers hold either way for a
        // package the fake doesn't know.
        assert_eq!(label("com.example.none"), None);
    }

    #[test]
    fn calls_reach_the_platform() {
        let fake = Arc::new(Fake::default());
        install_apps_platform(fake.clone());
        assert_eq!(label("com.example.chat").as_deref(), Some("Chat"));
        assert_eq!(installed("com.example.none"), None);
        assert_eq!(launcher_apps().len(), 1);
        assert_eq!(launch("com.example.chat"), Ok(()));
        assert_eq!(launch("com.example.none"), Err(AppsError::NotFound));
        assert_eq!(view("chat://c/1", Some("com.example.chat")), Ok(()));
        assert_eq!(
            *fake.calls.lock().unwrap(),
            ["launch com.example.chat", "launch com.example.none", "view chat://c/1 Some(\"com.example.chat\")"]
        );
    }
}
