//! nijii (Back to Safety) in twinui: nijii's own Rust core (the store, rules, translations and
//! emergency logic its hand-written Android and iOS apps use) under screens written as
//! `screen!`s. The app crate holds no Kotlin or Swift; what's left to port is marked "gap:".

use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use nijii_core::{Store, Translations};
use serde_json::Value;

uniffi::setup_scaffolding!();

mod contacts;
mod home;
mod onboarding;
mod settings;

/// nijii's translations, compiled in (build.rs).
const LOCALES: &[(&str, &str, &str)] = include!(concat!(env!("OUT_DIR"), "/locales.rs"));

struct Nijii {
    store: Mutex<Store>,
    translations: Arc<Translations>,
    /// The developer language setting, read once (views translate while the store may be locked).
    language: Option<String>,
}

static NIJII: OnceLock<Nijii> = OnceLock::new();

/// At launch (twinui.toml `start`): the database where the RN, KMP and rust-port apps keep it
/// (so an update keeps the data, and ui-diff-seed's rows show), and the translator views use.
#[uniffi::export]
pub fn start() {
    NIJII.get_or_init(|| {
        let path = twinui::platform::data_dir().join("SQLite/nijii.db");
        // gap: nijii shows an error screen when the database can't open; this stops.
        let store = Store::open(&path).expect("nijii.db opens");
        // gap: the data_migrated report goes to analytics, not wired here yet.
        let _ = nijii_core::startup::seed_and_report_migration(&store);
        let translations = Arc::new(Translations::from_json(LOCALES.iter().copied()));
        let language = store.setting(Store::LANGUAGE_PREFERENCE).ok().flatten();
        Nijii { store: Mutex::new(store), translations, language }
    });
    // nijii's clock test seam, in debug builds (as nijii's -PtestSeams builds): its emergency
    // flows freeze and advance time with backtosafety://debug/clock links.
    if cfg!(debug_assertions) {
        nijii_core::clock::AppClock::set_test_seams(true);
        twinui::platform::on_link(|url| {
            nijii_core::clock::AppClock::handle_link(url);
        });
    }
    // A first launch (or one before onboarding finished) starts at Welcome, not Home.
    if !store().is_onboarded().unwrap_or(false) {
        twinui::navigation::reset(onboarding::Welcome::ROUTE);
    }
    twinui::i18n::set_translator(|key| match key.split_once(':') {
        Some((ns, key)) => tr(ns, key),
        None => key.to_owned(),
    });
}

/// The store (opened by [`start`]).
pub(crate) fn store() -> MutexGuard<'static, Store> {
    NIJII.get().expect("start() ran").store.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The user's language: the developer setting if there is one, else the phone's.
fn language() -> String {
    NIJII.get().and_then(|n| n.language.clone()).unwrap_or_else(twinui::platform::language)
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
