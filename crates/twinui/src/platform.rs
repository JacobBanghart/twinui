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
use std::sync::{Arc, Mutex, OnceLock, PoisonError, RwLock};

static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();
/// The installed app's version and build, as the OS reads them from the package.
static APP: Mutex<(String, String)> = Mutex::new((String::new(), String::new()));
static LOCALE: Mutex<String> = Mutex::new(String::new());
static DARK: AtomicBool = AtomicBool::new(false);
static DEBUGGABLE: AtomicBool = AtomicBool::new(false);
static UTC_OFFSET_MINUTES: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
type LinkHandler = Box<dyn Fn(&str) + Send + Sync>;
static LINKS: Mutex<Option<LinkHandler>> = Mutex::new(None);
type FirstFrame = Box<dyn FnOnce(i64) + Send>;
/// The handler, or the startup time if the frame came first.
static FIRST_FRAME: Mutex<(Option<FirstFrame>, Option<i64>)> = Mutex::new((None, None));

/// Once, with how long the cold start took (ms from the process starting to the first screen's
/// first frame on screen): the field measure of load time. If that frame has been drawn already,
/// now.
pub fn on_first_frame(handle: impl FnOnce(i64) + Send + 'static) {
    let mut first = FIRST_FRAME.lock().unwrap_or_else(PoisonError::into_inner);
    match first.1 {
        Some(ms) => {
            drop(first);
            handle(ms);
        }
        None => first.0 = Some(Box::new(handle)),
    }
}

/// The runtime, after the app's first frame (once per process).
#[uniffi::export]
pub fn platform_first_frame(startup_ms: i64) {
    let handle = {
        let mut first = FIRST_FRAME.lock().unwrap_or_else(PoisonError::into_inner);
        if first.1.is_some() {
            return;
        }
        first.1 = Some(startup_ms);
        first.0.take()
    };
    if let Some(handle) = handle {
        handle(startup_ms);
    }
}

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

/// The phone's time zone's offset from UTC right now, in minutes (Rust's std has no time zones,
/// and Android has no /etc/localtime for crates that look there).
pub fn utc_offset_minutes() -> i32 {
    UTC_OFFSET_MINUTES.load(Ordering::Relaxed)
}

/// The runtime's date formatter: ICU's DateFormat on Android, DateFormatter on iOS.
#[uniffi::export(with_foreign)]
pub trait DatePlatform: Send + Sync {
    /// `locale`: a BCP 47 tag, the language the app shows ([`crate::i18n::locale`]).
    fn format_date(&self, epoch_ms: i64, skeleton: String, locale: String) -> String;
}

static DATES: RwLock<Option<Arc<dyn DatePlatform>>> = RwLock::new(None);

/// The runtime, at startup.
#[uniffi::export]
pub fn date_platform(platform: Arc<dyn DatePlatform>) {
    *DATES.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// `epoch_ms` as the phone writes it, in the app's language and the phone's time zone, from an
/// ICU skeleton (the
/// fields wanted; the locale picks their order, separators and 12- or 24-hour clock): "jms" is
/// the time ("9:05:07 AM", "09:05:07"), "yMdjms" the date and time ("10/6/2026, 9:05:07 AM",
/// "06/10/2026, 09:05:07"). Before the runtime starts (a host test), ISO 8601 in
/// [`utc_offset_minutes`]: "2026-10-06 09:05:07".
pub fn format_date(epoch_ms: i64, skeleton: &str) -> String {
    let platform = DATES.read().unwrap_or_else(PoisonError::into_inner).clone();
    match platform {
        Some(platform) => platform.format_date(epoch_ms, skeleton.to_owned(), crate::i18n::locale()),
        None => iso_local(epoch_ms / 1000 + i64::from(utc_offset_minutes()) * 60),
    }
}

/// "2026-10-06 09:05:07" for seconds since 1970 (Howard Hinnant's days-to-civil).
fn iso_local(secs: i64) -> String {
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}", rem / 3600, rem / 60 % 60, rem % 60)
}

/// The app's version as installed ("1.4.0"): Android's `versionName`, iOS's
/// `CFBundleShortVersionString`, which the CLI writes from twinui.toml's `[app] version` (or a
/// release workflow's stamp) at build time. Read from the OS's record of the installed package, so
/// an About screen shows what was really built. Empty before the runtime starts (a host test).
pub fn app_version() -> String {
    APP.lock().unwrap_or_else(PoisonError::into_inner).0.clone()
}

/// The app's build number as installed ("42"): Android's `versionCode`, iOS's `CFBundleVersion`
/// (twinui.toml's `[app] build`). Empty before the runtime starts.
pub fn app_build() -> String {
    APP.lock().unwrap_or_else(PoisonError::into_inner).1.clone()
}

/// The runtime, at startup: the installed package's version and build.
#[uniffi::export]
pub fn platform_app(version: String, build: String) {
    *APP.lock().unwrap_or_else(PoisonError::into_inner) = (version, build);
}

/// Whether the app is a debuggable build (Android's debug build type, an iOS Debug build): for
/// test seams. The Rust library itself is always built optimized, so `cfg!(debug_assertions)`
/// can't tell.
pub fn debuggable() -> bool {
    DEBUGGABLE.load(Ordering::Relaxed)
}

/// Whether the app shows dark mode right now: the app's [`crate::appearance`] choice, or the
/// system's.
pub fn dark_mode() -> bool {
    match crate::appearance::current() {
        crate::appearance::Appearance::Light => false,
        crate::appearance::Appearance::Dark => true,
        crate::appearance::Appearance::System => system_dark_mode(),
    }
}

/// Whether the platform reports dark mode right now (Android 12 and up report the app's choice
/// here too).
pub fn system_dark_mode() -> bool {
    DARK.load(Ordering::Relaxed)
}

/// The runtime, at startup. The data directory is set once; later calls only update the rest.
#[uniffi::export]
pub fn platform_started(data_dir: String, locale: String, dark_mode: bool, utc_offset_minutes: i32, debuggable: bool) {
    // The app's `log` lines, in logcat under "twinui".
    #[cfg(target_os = "android")]
    android_logger::init_once(android_logger::Config::default().with_tag("twinui").with_max_level(log::LevelFilter::Info));
    // …and in NSLog on iOS.
    #[cfg(target_os = "ios")]
    crate::ios_log::install();
    // A panic in the app's Rust: one line saying where, then a crash (decision D10b).
    crate::panics::install();
    let _ = DATA_DIR.set(PathBuf::from(data_dir));
    DEBUGGABLE.store(debuggable, Ordering::Relaxed);
    platform_changed(locale, dark_mode, utc_offset_minutes);
}

/// The runtime, when the locale or the appearance changes while the app runs.
#[uniffi::export]
pub fn platform_changed(locale: String, dark_mode: bool, utc_offset_minutes: i32) {
    *LOCALE.lock().unwrap_or_else(PoisonError::into_inner) = locale;
    DARK.store(dark_mode, Ordering::Relaxed);
    UTC_OFFSET_MINUTES.store(utc_offset_minutes, Ordering::Relaxed);
    // The app's words follow a new locale (or the per-app language) while it runs.
    crate::i18n::refresh();
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_first_frame_reaches_a_handler_set_before_or_after_it() {
        use std::sync::atomic::{AtomicI64, Ordering};
        static SEEN: AtomicI64 = AtomicI64::new(0);
        super::on_first_frame(|ms| SEEN.store(ms, Ordering::SeqCst));
        super::platform_first_frame(812);
        super::platform_first_frame(999);
        assert_eq!(SEEN.load(Ordering::SeqCst), 812);
        super::on_first_frame(|ms| SEEN.store(ms + 1, Ordering::SeqCst));
        assert_eq!(SEEN.load(Ordering::SeqCst), 813);
    }

    #[test]
    fn the_version_is_what_the_runtime_read() {
        super::platform_app("1.4.0".into(), "42".into());
        assert_eq!((super::app_version(), super::app_build()), ("1.4.0".to_string(), "42".to_string()));
    }

    #[test]
    fn dates_without_the_runtime_are_iso() {
        assert_eq!(super::iso_local(1_791_277_507), "2026-10-06 09:05:07");
        assert_eq!(super::iso_local(0), "1970-01-01 00:00:00");
    }

    #[test]
    fn language_is_the_locales_first_part() {
        super::platform_started("/tmp/app".into(), "es-419".into(), true, -420, true);
        assert!(super::debuggable());
        assert_eq!(super::utc_offset_minutes(), -420);
        assert_eq!(super::language(), "es");
        assert!(super::system_dark_mode());
        assert_eq!(super::data_dir(), std::path::PathBuf::from("/tmp/app"));
        super::platform_changed("en_GB".into(), false, 0);
        assert_eq!(super::language(), "en");
        assert!(!super::system_dark_mode());
    }
}
