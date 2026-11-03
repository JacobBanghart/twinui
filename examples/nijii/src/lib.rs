//! nijii (Back to Safety) in twinui: nijii's own Rust core (the store, rules, translations and
//! emergency logic its hand-written Android and iOS apps use) under screens written as
//! `screen!`s. The app crate holds no Kotlin or Swift; what's left to port is marked "gap:".

use std::sync::{Arc, OnceLock, PoisonError, RwLock};

use nijii_core::alerts::ScheduledAlert;
use nijii_core::emergency_away::AlertScheduler;
use nijii_core::emergency_away::EmergencyAway;
use nijii_core::{Store, Translations, Translator};
use serde_json::Value;

uniffi::setup_scaffolding!();

mod analytics;
mod contacts;
mod destinations;
mod emergency;
mod home;
mod onboarding;
mod profile;
mod readout;
mod settings;

/// nijii's translations, compiled in (build.rs).
const LOCALES: &[(&str, &str, &str)] = include!(concat!(env!("OUT_DIR"), "/locales.rs"));

struct Nijii {
    /// The store locks its own connection; screens and EmergencyAway share it.
    store: Arc<Store>,
    away: Arc<EmergencyAway>,
    translations: Arc<Translations>,
    /// The developer language setting, kept here (views translate while the store may be locked).
    language: RwLock<Option<String>>,
}

static NIJII: OnceLock<Nijii> = OnceLock::new();

/// At launch (twinui.toml `start`): the database where the RN, KMP and rust-port apps keep it
/// (so an update keeps the data, and ui-diff-seed's rows show), and the translator views use.
#[uniffi::export]
pub fn start() {
    static ANALYTICS: std::sync::Once = std::sync::Once::new();
    ANALYTICS.call_once(analytics::start);
    NIJII.get_or_init(|| {
        let path = twinui::platform::data_dir().join("SQLite/nijii.db");
        // gap: nijii shows an error screen when the database can't open; this stops.
        let store = Store::open(&path).expect("nijii.db opens");
        // Seeds, and reports data_migrated if opening migrated a database the RN app left.
        let _ = nijii_core::startup::seed_and_report_migration(&store);
        if let Ok(id) = store.device_id() {
            analytics::identify(&id);
        }
        let translations = Arc::new(Translations::from_json(LOCALES.iter().copied()));
        let language = store.setting(Store::LANGUAGE_PREFERENCE).ok().flatten();
        let store = Arc::new(store);
        let away = Arc::new(EmergencyAway::new(store.clone(), Arc::new(Notifier)));
        Nijii { store, away, translations, language: RwLock::new(language) }
    });
    // nijii's clock test seam, in debuggable builds (as nijii's -PtestSeams builds): its
    // emergency flows freeze and advance time with backtosafety://debug/clock links.
    if twinui::platform::debuggable() {
        nijii_core::clock::AppClock::set_test_seams(true);
        twinui::platform::on_link(|url| {
            nijii_core::clock::AppClock::handle_link(url);
        });
    }
    apply_theme(&store().setting(Store::THEME_PREFERENCE).ok().flatten().unwrap_or_default());
    // app_ready: the cold start's length, then how ready the app is for an emergency.
    twinui::platform::on_first_frame(|startup_ms| {
        let mut properties = store().readiness_properties().unwrap_or_default();
        properties.insert("startup_ms".into(), startup_ms.into());
        properties.insert("notifications_enabled".into(), twinui_notifications::enabled().into());
        if let Some(exact) = twinui_notifications::exact_alarms() {
            properties.insert("exact_alarms".into(), exact.into());
        }
        nijii_core::analytics::Analytics::track(analytics::Event::AppReady, properties);
    });
    // A first launch (or one before onboarding finished) starts at Welcome, not Home.
    if !store().is_onboarded().unwrap_or(false) {
        twinui::navigation::reset(onboarding::Welcome::ROUTE);
    }
    twinui_notifications::channel(twinui_notifications::Channel::new(
        COUNTDOWN_CHANNEL,
        &tr("emergency", "alerts.channel"),
        twinui_notifications::Importance::High,
    ));
    twinui::i18n::set_translator(|key| match key.split_once(':') {
        Some((ns, key)) => tr(ns, key),
        None => key.to_owned(),
    });
}

/// The app light, dark, or following the system, as nijii's theme setting says ("light",
/// "dark", "system").
pub(crate) fn apply_theme(theme: &str) {
    twinui::appearance::set(match theme {
        "light" => twinui::appearance::Appearance::Light,
        "dark" => twinui::appearance::Appearance::Dark,
        _ => twinui::appearance::Appearance::System,
    });
}

/// A picked photo, moved where nijii keeps them (the files directory, as
/// profile_photo_<epochMs>.jpg; spec/storage.md): its file:// URI, as nijii stores it.
pub(crate) fn keep_photo(photo: twinui_photos::Photo) -> Option<String> {
    let twinui_photos::Photo::Picked { path } = photo else { return None };
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let dest = twinui::platform::data_dir().join(format!("profile_photo_{now}.jpg"));
    // A rename fails across file systems; then copy.
    if std::fs::rename(&path, &dest).is_err() {
        std::fs::copy(&path, &dest).ok()?;
        let _ = std::fs::remove_file(&path);
    }
    Some(format!("file://{}", dest.display()))
}

/// The store (opened by [`start`]).
pub(crate) fn store() -> Arc<Store> {
    NIJII.get().expect("start() ran").store.clone()
}

/// The emergency countdown's alerts while its screen isn't showing (nijii-core's EmergencyAway).
pub(crate) fn away() -> Arc<EmergencyAway> {
    NIJII.get().expect("start() ran").away.clone()
}

/// A namespace's translator, for nijii-core's functions that take one.
pub(crate) fn translator(ns: &str) -> Translator {
    NIJII.get().expect("start() ran").translations.translator(&language(), ns)
}

/// A time as the phone shows it: "9:05:07 AM", in the phone's time zone.
/// gap: nijii formats with the locale's own pattern (24-hour where that's usual).
pub(crate) fn local_time(epoch_ms: i64) -> String {
    let local = epoch_ms / 1000 + i64::from(twinui::platform::utc_offset_minutes()) * 60;
    let day = local.rem_euclid(86_400);
    let (h, m, s) = (day / 3600, day / 60 % 60, day % 60);
    let (h12, half) = (if h % 12 == 0 { 12 } else { h % 12 }, if h < 12 { "AM" } else { "PM" });
    format!("{h12}:{m:02}:{s:02} {half}")
}

/// A date and time as the phone shows them, in its time zone: "10/6/2026, 9:00:00 AM".
/// gap: nijii formats with the locale's own pattern.
pub(crate) fn local_date_time(epoch_ms: i64) -> String {
    let local = epoch_ms + i64::from(twinui::platform::utc_offset_minutes()) * 60_000;
    match chrono::DateTime::from_timestamp_millis(local) {
        Some(at) => format!("{}, {}", at.format("%-m/%-d/%Y"), local_time(epoch_ms)),
        None => String::new(),
    }
}

/// Today in the phone's time zone, on nijii's clock.
pub(crate) fn today() -> chrono::NaiveDate {
    let local = AppClockNow::now() + i64::from(twinui::platform::utc_offset_minutes()) * 60_000;
    chrono::DateTime::from_timestamp_millis(local).map(|d| d.date_naive()).unwrap_or_default()
}

struct AppClockNow;
impl AppClockNow {
    fn now() -> i64 {
        nijii_core::clock::AppClock::now_ms()
    }
}

/// EmergencyAway's notifications, through twinui-notifications (nijii's CountdownNotifications).
struct Notifier;

const COUNTDOWN_CHANNEL: &str = "emergency-countdown";

impl AlertScheduler for Notifier {
    fn schedule(&self, alerts: Vec<ScheduledAlert>) {
        twinui_notifications::cancel_all();
        let t = translator("emergency");
        let number = serde_json::json!(tr("common", "emergencyNumber"));
        // The core's times are on its clock (frozen and moved by the test seam); the phone's are
        // real. Each alert keeps its distance from now, as nijii's own scheduler does.
        let clock_now = nijii_core::clock::AppClock::now_ms();
        let real_now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        for (i, scheduled) in alerts.into_iter().enumerate() {
            let key = scheduled.alert.key();
            twinui_notifications::schedule(twinui_notifications::Alert {
                id: i as u32 + 1,
                channel: COUNTDOWN_CHANNEL.into(),
                title: t.tv(&format!("alerts.{key}.title"), &[("emergencyNumber", number.clone())]),
                body: t.tv(&format!("alerts.{key}.body"), &[("emergencyNumber", number.clone())]),
                at_ms: real_now + (scheduled.fire_at_ms - clock_now),
                time_sensitive: true,
            });
        }
    }

    fn cancel_all(&self) {
        twinui_notifications::cancel_all();
    }
}

/// The user's language: the developer setting if there is one, else the phone's.
fn language() -> String {
    NIJII
        .get()
        .and_then(|n| n.language.read().unwrap_or_else(PoisonError::into_inner).clone())
        .unwrap_or_else(twinui::platform::language)
}

/// The language the developer chose (Settings' developer tools): kept, and used from now on.
pub(crate) fn set_language(language: &str) {
    let _ = store().put_setting(Store::LANGUAGE_PREFERENCE, language);
    if let Some(nijii) = NIJII.get() {
        *nijii.language.write().unwrap_or_else(PoisonError::into_inner) = Some(language.to_owned());
    }
}

/// The language translations use now: the developer's choice, or the phone's.
pub(crate) fn current_language() -> String {
    language()
}

/// `ns:key` in the user's language.
pub(crate) fn tr(ns: &str, key: &str) -> String {
    trv(ns, key, &[])
}

/// With values for its `{{placeholders}}` (and `count` for plurals).
pub(crate) fn trv(ns: &str, key: &str, vars: &[(&str, Value)]) -> String {
    let translations = &NIJII.get().expect("start() ran").translations;
    translations.translator(&language(), ns).tv(key, vars)
}
