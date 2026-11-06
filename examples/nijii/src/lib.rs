//! nijii (Back to Safety) in twinui: nijii's own Rust core (the store, rules, translations and
//! emergency logic its hand-written Android and iOS apps use) under screens written as
//! `screen!`s. The app crate holds no Kotlin or Swift; what's left to port is marked "gap:".

use std::sync::{Arc, OnceLock};

use nijii_core::alerts::ScheduledAlert;
use nijii_core::emergency_away::AlertScheduler;
use nijii_core::emergency_away::EmergencyAway;
use nijii_core::{Store, Translations, Translator};
use twinui::t;

uniffi::setup_scaffolding!();

mod analytics;
// The components every screen uses (`twinui::components!`): a module, so the editor sees them.
mod components;
mod contacts;
mod destinations;
pub(crate) mod emergency;
pub(crate) mod home;
mod onboarding;
mod profile;
mod readout;
pub(crate) mod settings;

struct Nijii {
    /// The store locks its own connection; screens and EmergencyAway share it.
    store: Arc<Store>,
    away: Arc<EmergencyAway>,
}

/// nijii's catalog (nijii-rust's i18n/locales; twinui.toml [i18n]), compiled in once.
static CATALOG: &twinui::i18n::Catalog = twinui::catalog!();

static NIJII: OnceLock<Nijii> = OnceLock::new();

/// At launch (twinui.toml `start`): nijii's catalog (nijii-rust's i18n/locales, twinui.toml
/// [i18n]), and the database where the RN, KMP and rust-port apps keep it (so an update keeps the
/// data, and ui-diff-seed's rows show).
#[uniffi::export]
pub fn start() {
    twinui::i18n::install(CATALOG);
    // 11 messages say {{emergencyNumber}}; nijii's catalog has the number itself.
    twinui::i18n::default_arg("emergencyNumber", || t!("common:emergencyNumber"));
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
        let store = Arc::new(store);
        let away = Arc::new(EmergencyAway::new(store.clone(), Arc::new(Notifier)));
        Nijii { store, away }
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
    // The channels' names in Settings, in the language of the moment.
    twinui::i18n::on_change(|| {
        use twinui_notifications::{Channel, Importance};
        // From Android 8 the channel says how it vibrates: nijii's time's-up buzz.
        twinui_notifications::channel(Channel { vibration_ms: vec![0, 500, 200, 500], ..Channel::new(COUNTDOWN_CHANNEL, &t!("emergency:alerts.channel"), Importance::High) });
        twinui_notifications::channel(Channel::new(emergency::ONGOING_CHANNEL, &t!("emergency:screenTitle"), Importance::Low));
    });
    // A tapped countdown alert opens the emergency, if it's still running (nijii's App.kt).
    twinui_notifications::on_opened(|_| {
        if store().active_emergency().ok().flatten().is_some() {
            twinui::navigation::push(emergency::Emergency::ROUTE);
        }
    });
    // A search the last process left running (a crash, a restart, an update): only leaving its
    // screen arms the alerts, and that never came.
    if let Ok(Some(active)) = store().active_emergency() {
        emergency::resume(&active);
    }
}

/// The catalog as nijii-core's Translations (each locale's `ns:a.b` entries nested again), for
/// its functions that take one.
fn core_translations() -> Translations {
    use serde_json::{Map, Value};
    let catalog = CATALOG;
    let mut locales = std::collections::HashMap::new();
    for locale in catalog.locales() {
        let mut namespaces: std::collections::HashMap<String, Map<String, Value>> = std::collections::HashMap::new();
        for (key, text) in catalog.entries(locale) {
            let Some((ns, path)) = key.split_once(':') else { continue };
            let mut node = namespaces.entry(ns.to_owned()).or_default();
            let mut parts = path.split('.').peekable();
            while let Some(part) = parts.next() {
                if parts.peek().is_none() {
                    node.insert(part.to_owned(), Value::String(text.to_owned()));
                } else {
                    let next = node.entry(part.to_owned()).or_insert_with(|| Value::Object(Map::new()));
                    let Value::Object(next) = next else { break };
                    node = next;
                }
            }
        }
        locales.insert(locale.to_owned(), namespaces);
    }
    Translations::new(locales)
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

/// A namespace's translator in the app's language, for nijii-core's functions that take one.
pub(crate) fn translator(ns: &str) -> Translator {
    static CORE: OnceLock<Arc<Translations>> = OnceLock::new();
    CORE.get_or_init(|| Arc::new(core_translations())).translator(&twinui::i18n::language(), ns)
}

/// A time as the phone shows it, in its locale and time zone: "9:05:07 AM", "09:05:07" (JS's
/// toLocaleTimeString, as nijii's).
pub(crate) fn local_time(epoch_ms: i64) -> String {
    twinui::platform::format_date(epoch_ms, "jms")
}

/// A date and time as the phone shows them, in its locale and time zone: "10/6/2026, 9:00:00 AM"
/// (JS's toLocaleString, as nijii's).
pub(crate) fn local_date_time(epoch_ms: i64) -> String {
    twinui::platform::format_date(epoch_ms, "yMdjms")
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
pub(crate) struct Notifier;

const COUNTDOWN_CHANNEL: &str = "emergency-countdown";

impl AlertScheduler for Notifier {
    fn schedule(&self, alerts: Vec<ScheduledAlert>) {
        // The core's times are on its clock (frozen and moved by the test seam); the phone's are
        // real. Each alert keeps its distance from now, as nijii's own scheduler does.
        let clock_now = nijii_core::clock::AppClock::now_ms();
        let real_now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
        // One id per alert, so a new time replaces the old one. Nothing is cancelled first: this
        // runs at each launch of a running search, where what went off stays in the shade, and
        // what's left out has gone off. (iOS's cancel_all finishes later, and would take these.)
        for scheduled in alerts {
            let (id, title, body) = match scheduled.alert {
                nijii_core::emergency::CountdownAlert::Warning => (1, t!("emergency:alerts.warning.title"), t!("emergency:alerts.warning.body")),
                nijii_core::emergency::CountdownAlert::Expired => (2, t!("emergency:alerts.expired.title"), t!("emergency:alerts.expired.body")),
            };
            twinui_notifications::schedule(twinui_notifications::Alert {
                id,
                channel: COUNTDOWN_CHANNEL.into(),
                title,
                body,
                at_ms: real_now + (scheduled.fire_at_ms - clock_now),
                time_sensitive: true,
            });
        }
    }

    fn cancel_all(&self) {
        twinui_notifications::cancel_all();
    }
}

#[cfg(test)]
mod tests {
    use super::CATALOG;

    /// nijii's words for a table's rows are keys made at run time (`i18n::format(&format!(…))`),
    /// which nothing checks when the crate compiles, so here: the tables are closed, the catalog
    /// isn't theirs.
    #[test]
    fn keys_made_from_tables_are_in_the_catalog() {
        let english: Vec<&str> = CATALOG.entries("en").map(|(key, _)| key).collect();
        let keys = crate::destinations::CATEGORIES.iter().map(|(key, _)| format!("destinations:categories.{key}"))
            .chain(crate::destinations::RISKS.iter().map(|risk| format!("destinations:riskLevels.{risk}")))
            .chain(crate::contacts::ROLES.iter().map(|role| format!("contacts:roles.{role}")))
            .chain(nijii_core::mobility::MOBILITY_OPTION_KEYS.iter().map(|(_, key)| format!("profile:{key}")));
        for key in keys {
            assert!(english.contains(&key.as_str()), "no `{key}` in the catalog");
        }
    }
}
