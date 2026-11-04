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
    }

    impl Settings {
        fn appeared(&mut self) {
            let store = store();
            self.theme = store.setting(Store::THEME_PREFERENCE).ok().flatten().unwrap_or_else(|| "system".into());
            self.device_id = store.device_id().unwrap_or_else(|_| "—".into());
            self.language = twinui::i18n::language();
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

        fn delete_everything(&mut self) {
            self.deleting = true;
            let deleted = store().clear_all_data();
            self.deleting = false;
            match deleted {
                Ok(()) => {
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
        fn schema(&self) -> String { SCHEMA_VERSION.to_string() }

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
        fn platform(&self) -> String { std::env::consts::OS.into() }
        /// The theme in effect: the choice, or the system's.
        fn theme_name(&self) -> String {
            if twinui::platform::dark_mode() { "dark".into() } else { "light".into() }
        }
    }

    component ThemeOption(symbol, name, tag, chosen, tap) {
        if chosen {
            Card(action: tap, id: tag, background: primary_light, border: tint, border_width: 2, padding_x: 0,
                 padding_y: lg, spacing: 0, align: center) {
                Text(symbol, style: emoji_large)
                Spacer(size: xs)
                Text(name, style: option, color: tint, weight: semibold)
            }
        } else {
            Card(action: tap, id: tag, background: clear, border_width: 2, padding_x: 0, padding_y: lg, spacing: 0,
                 align: center) {
                Text(symbol, style: emoji_large)
                Spacer(size: xs)
                Text(name, style: option, color: text)
            }
        }
    }

    // Option without a symbol (the developer tools' languages).
    component LanguageOption(name, tag, chosen, tap) {
        if chosen {
            Card(action: tap, id: tag, background: primary_light, border: tint, border_width: 2, padding_x: 0,
                 padding_y: lg, spacing: 0, align: center) {
                Text(name, style: option, color: tint, weight: semibold)
            }
        } else {
            Card(action: tap, id: tag, background: clear, border_width: 2, padding_x: 0, padding_y: lg, spacing: 0,
                 align: center) {
                Text(name, style: option, color: text)
            }
        }
    }

    view(on_enter: appeared) {
        Column(background: background) {
            ScreenHeader(heading: t("settings:screenTitle"), tag: "settings-title", back_tag: "settings-back")
            Scroll(spacing: 0, padding: xl, background: background) {
                // AppCard: lg inside its 1 dp border (17 here), md below it.
                Card(padding: 17, spacing: 0) {
                    SectionHeader(symbol: "paintbrush.fill", symbol_color: text, heading: t("settings:sections.appearance.title"))
                    Text(t("settings:sections.appearance.description"), color: text_secondary)
                    Spacer(size: lg)
                    Row(spacing: md) {
                        ThemeOption(symbol: "📱", name: t("settings:themeOptions.system"), tag: "settings-theme-system",
                                    chosen: theme == "system", tap: choose_system)
                        ThemeOption(symbol: "☀️", name: t("settings:themeOptions.light"), tag: "settings-theme-light",
                                    chosen: theme == "light", tap: choose_light)
                        ThemeOption(symbol: "🌙", name: t("settings:themeOptions.dark"), tag: "settings-theme-dark",
                                    chosen: theme == "dark", tap: choose_dark)
                    }
                }
                Spacer(size: 28)
                Card(padding: 17, spacing: 0) {
                    SectionHeader(symbol: "trash.fill", symbol_color: error, heading: t("settings:sections.deleteAccount.title"))
                    Text(t("settings:sections.deleteAccount.description"), color: text_secondary)
                    Spacer(size: lg)
                    Card(action: delete_account, id: "settings-delete-account", radius: radius_md, background: error,
                         border: error, padding_x: 20, padding_y: 14, spacing: 0, dimmed: deleting) {
                        Row(spacing: sm, justify: center) {
                            Icon("trash.fill", size: 18, color: on_primary, decorative: true)
                            Text(delete_words, style: body_bold, color: on_primary)
                        }
                    }
                }
                if dev_mode {
                    Spacer(size: 28)
                    Card(padding: 17, spacing: 0) {
                        SectionHeader(symbol: "wrench.fill", symbol_color: text, heading: t("settings:sections.devTools.title"))
                        Text(t("settings:sections.devTools.description"), color: text_secondary)
                        Spacer(size: lg)
                        SectionHeader(symbol: "globe", symbol_color: text, heading: t("settings:languageSection.title"))
                        Text(t("settings:languageSection.description"), color: text_secondary)
                        Spacer(size: lg)
                        Row(spacing: md) {
                            LanguageOption(name: "English", tag: "settings-language-en", chosen: language == "en", tap: choose_english)
                            LanguageOption(name: "Español", tag: "settings-language-es", chosen: language == "es", tap: choose_spanish)
                        }
                    }
                }
                Spacer(size: 28)
                Card(padding: 17, spacing: 0) {
                    Text(t("settings:sections.about.title"), style: subtitle, color: text)
                    // The app's label (twinui.toml `name`, the same key).
                    ListItem(label: t("settings:sections.about.app"), value: t("home:appTitle"))
                    TappableListItem(label: t("settings:sections.about.version"), value: version, tag: "settings-version",
                                     value_tag: "settings-version-value", tap: version_tapped)
                    ListItem(label: t("settings:sections.about.platform"), value: platform)
                    ListItem(label: t("settings:sections.about.theme"), value: theme_name)
                    if dev_mode {
                        ListItem(label: t("settings:sections.about.dbSchema"), value: schema)
                    }
                    TappableListItem(label: t("settings:sections.about.deviceId"), value: device_id, tag: "settings-device-id",
                                     value_tag: "settings-device-id-value", tap: copy_device_id)
                }
                Spacer(size: md)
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
