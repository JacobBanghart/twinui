//! Install an APK from Rust: an app updating itself (or another app it installs) through
//! Android's `PackageInstaller`. iOS can't install apps: [`install`] answers
//! `Failed { failure: Unavailable }` there.
//!
//! ```ignore
//! twinui_installer::install(&apk_path, |status| match status {
//!     InstallStatus::PendingUserAction => say("Tap Update to finish."),
//!     InstallStatus::Installed => {}                    // another app; for a self-update the process has been replaced
//!     InstallStatus::Failed { failure } => log::warn!("{failure:?}"),
//! });
//! ```
//!
//! **Silent updates.** Each session asks for no user action (`USER_ACTION_NOT_REQUIRED`, Android
//! 12+). Android honours it when this app is the *installer of record* of the app being updated
//! (it installed the version on the phone), or the app is updating itself, and the app holds
//! `UPDATE_PACKAGES_WITHOUT_USER_ACTION` (this crate's manifest declares it). Otherwise the
//! session pauses with [`InstallStatus::PendingUserAction`] and the adapter shows Android's
//! confirmation; the person taps Install or Update.
//!
//! The first time, the app must also be allowed to install apps ("Install unknown apps", a
//! per-app switch in settings): [`can_install`] says whether it is, and [`open_install_settings`]
//! opens that switch. Without it, Android shows its own "not allowed" dialog with a Settings button
//! before the confirmation.
//!
//! **Lifecycle.** A self-update replaces the running process: on success it's killed, so the
//! answer `Installed` never arrives for it; the new version starts when it's next opened (or by
//! `MY_PACKAGE_REPLACED`, which an app may receive). Status for another app's install arrives as
//! long as this process lives; it's lost with the process.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// Where an install is.
#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq)]
pub enum InstallStatus {
    /// Android wants the person to confirm: its dialog is showing (or will, when the app is in
    /// front). Not the end: `Installed` or `Failed` follows.
    PendingUserAction,
    /// Installed (another app; a self-update ends the process instead).
    Installed,
    Failed { failure: InstallFailure },
}

/// Why an install failed.
#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq)]
pub enum InstallFailure {
    /// The app isn't allowed to install apps ([`can_install`]), or a policy blocks it.
    Denied,
    /// The person cancelled Android's confirmation.
    Cancelled,
    /// Not this phone: iOS, or no platform installed.
    Unavailable,
    /// Another install from this app is running.
    Busy,
    /// The APK isn't valid, isn't readable, or was signed with another key than the installed
    /// app's.
    Invalid { message: String },
    /// It conflicts with an installed app (a different signature, a downgrade).
    Conflict { message: String },
    /// Not for this phone (its ABI or Android version).
    Incompatible { message: String },
    /// Not enough storage.
    Storage { message: String },
    /// Anything else, with the platform's words for the log.
    Failed { message: String },
}

/// The native side: twinui-installer's Kotlin implements it, and installs it at startup.
#[uniffi::export(with_foreign)]
pub trait InstallerPlatform: Send + Sync {
    /// Starts installing the APK at `path`; status comes back through [`installer_status`] with
    /// `id`.
    fn install(&self, id: u64, path: String);
    /// Whether this app may install apps now.
    fn can_install(&self) -> bool;
    /// Opens this app's "Install unknown apps" switch; whether it opened.
    fn open_install_settings(&self) -> bool;
}

static PLATFORM: RwLock<Option<Arc<dyn InstallerPlatform>>> = RwLock::new(None);
type Updates = Arc<Mutex<dyn FnMut(InstallStatus) + Send>>;
static WAITING: Mutex<Option<HashMap<u64, Updates>>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(1);

fn platform() -> Option<Arc<dyn InstallerPlatform>> {
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_installer_platform(platform: Arc<dyn InstallerPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Whether the app may install apps now (Android's "Install unknown apps" for it). False with no
/// platform.
pub fn can_install() -> bool {
    platform().is_some_and(|p| p.can_install())
}

/// Opens the settings switch that lets this app install apps; whether it opened. Say why first:
/// the page doesn't. Read [`can_install`] again when the app is back in front.
pub fn open_install_settings() -> bool {
    platform().is_some_and(|p| p.open_install_settings())
}

/// Installs the APK at `apk` (a path the app can read: its files or cache directory). `updates`
/// gets each status, on the UI thread and outside any action, never before this returns:
/// perhaps `PendingUserAction`, then `Installed` or `Failed` once, and nothing after. One install
/// at a time: a second while one runs answers `Failed { failure: Busy }`.
pub fn install(apk: &str, updates: impl FnMut(InstallStatus) + Send + 'static) {
    let updates: Updates = Arc::new(Mutex::new(updates));
    let Some(platform) = platform() else {
        log::warn!("twinui-installer: no platform installed; not installing {apk}");
        return twinui::task::on_main(move || (updates.lock().unwrap_or_else(PoisonError::into_inner))(InstallStatus::Failed { failure: InstallFailure::Unavailable }));
    };
    let id = {
        let mut waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner);
        let waiting = waiting.get_or_insert_default();
        if !waiting.is_empty() {
            return twinui::task::on_main(move || (updates.lock().unwrap_or_else(PoisonError::into_inner))(InstallStatus::Failed { failure: InstallFailure::Busy }));
        }
        let id = NEXT.fetch_add(1, Ordering::SeqCst);
        waiting.insert(id, updates);
        id
    };
    platform.install(id, apk.to_owned());
}

/// The native adapter, with the install's status. After `Installed` or `Failed`, later calls
/// for the same id are ignored.
#[uniffi::export]
pub fn installer_status(id: u64, status: InstallStatus) {
    let updates = {
        let mut waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner);
        let waiting = waiting.get_or_insert_default();
        match status {
            InstallStatus::PendingUserAction => waiting.get(&id).cloned(),
            _ => waiting.remove(&id),
        }
    };
    if let Some(updates) = updates {
        twinui::task::on_main(move || (updates.lock().unwrap_or_else(PoisonError::into_inner))(status));
    }
}

/// What a `PackageInstaller` failure status (`STATUS_FAILURE_*`) and its message mean.
pub fn failure_from_status(status: i32, message: String) -> InstallFailure {
    match status {
        2 => InstallFailure::Denied,                              // STATUS_FAILURE_BLOCKED
        3 => InstallFailure::Cancelled,                           // STATUS_FAILURE_ABORTED
        4 => InstallFailure::Invalid { message },                 // STATUS_FAILURE_INVALID
        5 => InstallFailure::Conflict { message },                // STATUS_FAILURE_CONFLICT
        6 => InstallFailure::Storage { message },                 // STATUS_FAILURE_STORAGE
        7 => InstallFailure::Incompatible { message },            // STATUS_FAILURE_INCOMPATIBLE
        _ => InstallFailure::Failed { message: format!("status {status}: {message}") },
    }
}

/// `failure_from_status` for the adapter.
#[uniffi::export]
pub fn installer_failure(status: i32, message: String) -> InstallFailure {
    failure_from_status(status, message)
}

#[cfg(test)]
mod tests {
    use super::*;

    static SERIAL: Mutex<()> = Mutex::new(());

    #[derive(Default)]
    struct Fake(Mutex<Vec<(u64, String)>>);
    impl InstallerPlatform for Fake {
        fn install(&self, id: u64, path: String) {
            self.0.lock().unwrap().push((id, path));
        }
        fn can_install(&self) -> bool {
            true
        }
        fn open_install_settings(&self) -> bool {
            true
        }
    }

    fn recorder() -> (Arc<Mutex<Vec<InstallStatus>>>, impl FnMut(InstallStatus) + Send + 'static) {
        let got = Arc::new(Mutex::new(Vec::new()));
        let seen = got.clone();
        (got, move |s| seen.lock().unwrap().push(s))
    }

    #[test]
    fn pending_then_installed_then_nothing() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Arc::new(Fake::default());
        install_installer_platform(fake.clone());
        let (got, updates) = recorder();
        install("/data/app.apk", updates);
        let (id, path) = fake.0.lock().unwrap()[0].clone();
        assert_eq!(path, "/data/app.apk");
        installer_status(id, InstallStatus::PendingUserAction);
        assert!(got.lock().unwrap().is_empty(), "on the UI thread, later");
        twinui::task::settle();
        installer_status(id, InstallStatus::Installed);
        installer_status(id, InstallStatus::Failed { failure: InstallFailure::Cancelled });
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [InstallStatus::PendingUserAction, InstallStatus::Installed]);
        assert!(can_install() && open_install_settings());
    }

    #[test]
    fn one_install_at_a_time() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Arc::new(Fake::default());
        install_installer_platform(fake.clone());
        let (first, a) = recorder();
        let (second, b) = recorder();
        install("/a.apk", a);
        install("/b.apk", b);
        twinui::task::settle();
        assert_eq!(*second.lock().unwrap(), [InstallStatus::Failed { failure: InstallFailure::Busy }]);
        assert_eq!(fake.0.lock().unwrap().len(), 1);
        let id = fake.0.lock().unwrap()[0].0;
        installer_status(id, InstallStatus::Failed { failure: failure_from_status(5, "signatures".into()) });
        twinui::task::settle();
        assert_eq!(*first.lock().unwrap(), [InstallStatus::Failed { failure: InstallFailure::Conflict { message: "signatures".into() } }]);
        // Done: the next may start.
        let (_third, c) = recorder();
        install("/c.apk", c);
        assert_eq!(fake.0.lock().unwrap().len(), 2);
        installer_status(fake.0.lock().unwrap()[1].0, InstallStatus::Installed);
        twinui::task::settle();
    }

    #[test]
    fn no_platform_is_unavailable() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        *PLATFORM.write().unwrap() = None;
        let (got, updates) = recorder();
        install("/a.apk", updates);
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [InstallStatus::Failed { failure: InstallFailure::Unavailable }]);
        assert!(!can_install());
    }

    #[test]
    fn statuses() {
        assert_eq!(failure_from_status(3, String::new()), InstallFailure::Cancelled);
        assert_eq!(failure_from_status(2, String::new()), InstallFailure::Denied);
        assert_eq!(failure_from_status(1, "x".into()), InstallFailure::Failed { message: "status 1: x".into() });
    }
}
