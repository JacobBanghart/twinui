//! Settings (android/app/.../settings/SettingsScreen.kt): the theme, deleting everything, and
//! about the app.

use nijii_core::Store;

use serde_json::json;

use crate::analytics::{self, Event};
use crate::store;
use twinui::t;

/// SettingsScreen.kt's SCHEMA_VERSION (shown in developer mode).
const SCHEMA_VERSION: u32 = 2;
/// Quick taps on the version that unlock developer mode, each within this long of the last.
const TAPS_TO_UNLOCK: i32 = 7;
const TAP_WINDOW_MS: i64 = 1000;

twinui::screen! {
    pub struct Settings {
        theme: String,
        device_id: String,
        dev_mode: bool,
        version_taps: i32,
        last_tap_ms: i64,
        deleting: bool,
        language: String,
        exact_alarms_off: bool,
    }

    impl Settings {
        fn appeared(&mut self) {
            let store = store();
            self.theme = store.setting(Store::THEME_PREFERENCE).ok().flatten().unwrap_or_else(|| "system".into());
            self.device_id = store.device_id().unwrap_or_else(|_| "—".into());
            self.language = twinui::i18n::language();
        }

        /// Each time Settings shows, so coming back from the system's page is enough.
        fn check_exact_alarms(&mut self) {
            self.exact_alarms_off = twinui_notifications::exact_alarms() == Some(false);
        }
        fn allow_exact_alarms(&mut self) {
            twinui_notifications::open_exact_alarm_settings();
        }

        fn back(&mut self) {
            twinui::navigation::back();
        }

        fn choose_system(&mut self) { self.choose("system"); }
        fn choose_light(&mut self) { self.choose("light"); }
        fn choose_dark(&mut self) { self.choose("dark"); }

        fn choose(&mut self, theme: &str) {
            analytics::track(Event::SettingsThemeChanged, json!({ "theme": theme }));
            let _ = store().put_setting(Store::THEME_PREFERENCE, theme);
            self.theme = theme.into();
            crate::apply_theme(theme);
        }

        /// Confirms, then deletes everything and starts onboarding again.
        fn delete_account(&mut self) {
            if self.deleting {
                return;
            }
            twinui::dialog::confirm(
                &t!("settings:deleteAccountModal.title"),
                &t!("settings:deleteAccountModal.message"),
                &t!("settings:deleteAccountModal.cancel"),
                &t!("settings:deleteAccountModal.confirm"),
                true,
                || SettingsModel::shared().update(|settings| settings.delete_everything()),
            );
        }

        pub(crate) fn delete_everything(&mut self) {
            self.deleting = true;
            let deleted = store().clear_all_data();
            self.deleting = false;
            match deleted {
                Ok(()) => {
                    // A search running under this: nothing of it may go off now.
                    crate::emergency::search_over();
                    crate::emergency::EmergencyModel::shared().update(|e| e.forget());
                    analytics::event(Event::SettingsAccountDeleted);
                    twinui::navigation::reset(crate::onboarding::Welcome::ROUTE);
                }
                Err(e) => {
                    analytics::save_failed("settings", "delete_account", &e);
                    twinui::dialog::alert(&t!("common:error"), &t!("settings:deleteAccountError"), &t!("common:ok"));
                }
            }
        }
        fn delete_words(&self) -> String {
            if self.deleting { t!("settings:sections.deleteAccount.deletingButton") } else { t!("settings:sections.deleteAccount.button") }
        }

        /// Copies the ID and says so.
        fn copy_device_id(&mut self) {
            if self.device_id != "—" && twinui::clipboard::copy(&self.device_id) {
                twinui::dialog::alert(&t!("common:copied"), &t!("settings:deviceIdCopied"), &t!("common:ok"));
            }
        }

        /// Seven quick taps (each within a second of the last) unlock developer mode.
        fn version_tapped(&mut self) {
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
            self.version_taps = if now - self.last_tap_ms > TAP_WINDOW_MS { 1 } else { self.version_taps + 1 };
            self.last_tap_ms = now;
            if self.version_taps >= TAPS_TO_UNLOCK && !self.dev_mode {
                self.dev_mode = true;
                analytics::event(Event::SettingsDevModeUnlocked);
                twinui::dialog::alert(&t!("settings:devModeAlert.title"), &t!("settings:devModeAlert.message"), &t!("common:ok"));
            }
        }

        fn choose_english(&mut self) { self.choose_language("en"); }
        fn choose_spanish(&mut self) { self.choose_language("es"); }
        fn choose_language(&mut self, language: &str) {
            analytics::track(Event::SettingsLanguageChanged, json!({ "language": language }));
            // The OS's per-app language where there is one (Android 13 and up): its Settings
            // show it, and it lasts.
            twinui::i18n::set_language(Some(language));
            self.language = language.into();
        }

        fn version(&self) -> String {
            let version = format!("{} ({})", env!("CARGO_PKG_VERSION"), BUILD);
            if self.dev_mode { version + &t!("settings:sections.about.devSuffix") } else { version }
        }
    }

    component ThemeOption(symbol, name, tag, chosen, tap) {
        Card(action: tap, id: tag, background: if chosen { primary_light } else { clear },
             border: if chosen { tint } else { border }, border_width: 2, padding_x: 0, padding_y: lg, gap: xs,
             align: center) {
            Text(symbol, style: emoji_large)
            Text(name, style: option, color: if chosen { tint } else { text }, weight: if chosen { semibold } else { regular })
        }
    }

    // Option without a symbol (the developer tools' languages).
    component LanguageOption(name, tag, chosen, tap) {
        Text(name, look: card, style: option, color: if chosen { tint } else { text },
             weight: if chosen { semibold } else { regular }, action: tap, id: tag,
             background: if chosen { primary_light } else { clear }, border: if chosen { tint } else { border },
             border_width: 2, padding_x: 0, padding_y: lg, align: center)
    }

    // AppCard: lg inside its 1 dp border (17 here), its header and what it's about over what
    // it's given.
    component SettingsCard(symbol, symbol_color, heading, words) {
        Card(padding: 17) {
            SectionHeader(symbol: symbol, symbol_color: symbol_color, heading: heading)
            Text(words, color: text_secondary, margin_bottom: lg)
            children
        }
    }

    view(on_enter: appeared, on_resume: check_exact_alarms) {
        Column(background: background) {
            ScreenHeader(heading: t("settings:screenTitle"), tag: "settings-title", back_tag: "settings-back")
            Scroll(gap: 0, padding: xl, background: background, padding_bottom: 36) {
                SettingsCard(symbol: "paintbrush.fill", symbol_color: text,
                             heading: t("settings:sections.appearance.title"),
                             words: t("settings:sections.appearance.description"), margin_bottom: 28) {
                    Row(gap: md) {
                        ThemeOption(symbol: "📱", name: t("settings:themeOptions.system"), tag: "settings-theme-system",
                                    chosen: theme == "system", tap: choose_system)
                        ThemeOption(symbol: "☀️", name: t("settings:themeOptions.light"), tag: "settings-theme-light",
                                    chosen: theme == "light", tap: choose_light)
                        ThemeOption(symbol: "🌙", name: t("settings:themeOptions.dark"), tag: "settings-theme-dark",
                                    chosen: theme == "dark", tap: choose_dark)
                    }
                }
                if exact_alarms_off {
                    SettingsCard(symbol: "bell", symbol_color: text, heading: t("settings:sections.alerts.title"),
                                 words: t("settings:sections.alerts.description"), margin_bottom: 28) {
                        Button(t("common:openSettings"), action: allow_exact_alarms, id: "settings-allow-alarms")
                    }
                }
                SettingsCard(symbol: "trash.fill", symbol_color: error, heading: t("settings:sections.deleteAccount.title"),
                             words: t("settings:sections.deleteAccount.description")) {
                    Row(gap: sm, justify: center, action: delete_account, id: "settings-delete-account",
                        radius: radius_md, background: error, padding_x: 20, padding_y: 14, dimmed: deleting) {
                        Icon("trash.fill", size: 18, color: on_primary, decorative: true)
                        Text(delete_words, style: body_bold, color: on_primary)
                    }
                }
                if dev_mode {
                    SettingsCard(symbol: "wrench.fill", symbol_color: text,
                                 heading: t("settings:sections.devTools.title"),
                                 words: t("settings:sections.devTools.description"), margin_top: 28) {
                        SectionHeader(symbol: "globe", symbol_color: text, heading: t("settings:languageSection.title"))
                        Text(t("settings:languageSection.description"), color: text_secondary, margin_bottom: lg)
                        Row(gap: md) {
                            LanguageOption(name: "English", tag: "settings-language-en", chosen: language == "en", tap: choose_english)
                            LanguageOption(name: "Español", tag: "settings-language-es", chosen: language == "es", tap: choose_spanish)
                        }
                    }
                }
                Card(padding: 17, margin_top: 28) {
                    Text(t("settings:sections.about.title"), style: subtitle, color: text)
                    // The app's label (twinui.toml `name`, the same key).
                    ListItem(heading: t("settings:sections.about.app"), value: t("home:appTitle"))
                    TappableListItem(heading: t("settings:sections.about.version"), value: version, tag: "settings-version",
                                     value_tag: "settings-version-value", tap: version_tapped)
                    ListItem(heading: t("settings:sections.about.platform"), value: std::env::consts::OS)
                    ListItem(heading: t("settings:sections.about.theme"), value: if twinui::platform::dark_mode() { "dark" } else { "light" })
                    if dev_mode {
                        ListItem(heading: t("settings:sections.about.dbSchema"), value: SCHEMA_VERSION)
                    }
                    TappableListItem(heading: t("settings:sections.about.deviceId"), value: device_id, tag: "settings-device-id",
                                     value_tag: "settings-device-id-value", tap: copy_device_id)
                }
            }
        }
    }
}

/// The build number (twinui.toml `build`, nijii's version.json).
const BUILD: u32 = 13;

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::{SettingsModel, SettingsObserver};
    use crate::contacts::{ContactsModel, ContactsObserver};

    /// A store as the generated ones are: told the names, it reads them back from the model.
    #[derive(Default)]
    struct Store {
        model: Mutex<Option<Arc<SettingsModel>>>,
        told: Mutex<Vec<Vec<String>>>,
    }
    impl SettingsObserver for Store {
        fn changed(&self, names: Vec<String>) {
            if let Some(model) = self.model.lock().unwrap().clone() {
                let _ = model.version();
            }
            self.told.lock().unwrap().push(names);
        }
    }
    #[derive(Default)]
    struct Told(Mutex<Vec<Vec<String>>>);
    impl ContactsObserver for Told {
        fn changed(&self, names: Vec<String>) {
            self.0.lock().unwrap().push(names);
        }
    }

    /// Settings chooses a language in its own action: the other screens are told to re-read
    /// what they show (the count is words), and Settings only by its action's own change: told
    /// while its state is locked, a store that reads back would wait on itself.
    #[test]
    fn a_language_chosen_in_an_action_refreshes_every_screen() {
        // A debuggable build offers every locale of the catalog.
        twinui::platform::platform_started(std::env::temp_dir().display().to_string(), "en-US".into(), false, 0, true);
        twinui::i18n::install(crate::CATALOG);
        let settings = SettingsModel::shared();
        let contacts = ContactsModel::shared();
        let store = Arc::new(Store::default());
        *store.model.lock().unwrap() = Some(settings.clone());
        settings.observe(store.clone());
        let told = Arc::new(Told::default());
        contacts.observe(told.clone());

        settings.choose_spanish();
        assert_eq!(twinui::i18n::language(), "es");
        let contacts_told = told.0.lock().unwrap().clone();
        assert_eq!(contacts_told.len(), 1, "{contacts_told:?}");
        assert!(contacts_told[0].contains(&"t_common_n_contacts".to_string()), "{contacts_told:?}");
        let settings_told = store.told.lock().unwrap().clone();
        assert_eq!(settings_told.len(), 1, "only the action's own change: {settings_told:?}");
        assert!(settings_told[0].contains(&"language_is_es".to_string()), "{settings_told:?}");

        settings.choose_english();
        assert_eq!(twinui::i18n::language(), "en");
    }
}
