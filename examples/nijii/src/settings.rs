//! Settings (android/app/.../settings/SettingsScreen.kt): the theme, deleting everything, and
//! about the app.

use nijii_core::Store;

use serde_json::json;

use crate::analytics::{self, Event};
use crate::{store, tr};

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
            self.language = crate::current_language();
        }

        fn back(&mut self) {
            twinui::navigation::back();
        }

        fn theme_system(&self) -> bool { self.theme == "system" }
        fn theme_light(&self) -> bool { self.theme == "light" }
        fn theme_dark(&self) -> bool { self.theme == "dark" }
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
                &tr("settings", "deleteAccountModal.title"),
                &tr("settings", "deleteAccountModal.message"),
                &tr("settings", "deleteAccountModal.cancel"),
                &tr("settings", "deleteAccountModal.confirm"),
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
                    twinui::dialog::alert(&tr("common", "error"), &tr("settings", "deleteAccountError"), "OK");
                }
            }
        }
        fn delete_words(&self) -> String {
            tr("settings", if self.deleting { "sections.deleteAccount.deletingButton" } else { "sections.deleteAccount.button" })
        }

        /// Copies the ID and says so.
        fn copy_device_id(&mut self) {
            if self.device_id != "—" && twinui::clipboard::copy(&self.device_id) {
                twinui::dialog::alert(&tr("common", "copied"), &tr("settings", "deviceIdCopied"), "OK");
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
                twinui::dialog::alert(&tr("settings", "devModeAlert.title"), &tr("settings", "devModeAlert.message"), "OK");
            }
        }
        fn schema(&self) -> String { SCHEMA_VERSION.to_string() }

        fn english(&self) -> bool { self.language == "en" }
        fn spanish(&self) -> bool { self.language == "es" }
        fn choose_english(&mut self) { self.choose_language("en"); }
        fn choose_spanish(&mut self) { self.choose_language("es"); }
        fn choose_language(&mut self, language: &str) {
            analytics::track(Event::SettingsLanguageChanged, json!({ "language": language }));
            crate::set_language(language);
            self.language = language.into();
        }

        /// The app's label (twinui.toml `name`; nijii reads it from the system).
        fn app_name(&self) -> String { "Back to Safety".into() }
        fn version(&self) -> String {
            let version = format!("{} ({})", env!("CARGO_PKG_VERSION"), BUILD);
            if self.dev_mode { version + &crate::tr("settings", "sections.about.devSuffix") } else { version }
        }
        fn platform(&self) -> String { std::env::consts::OS.into() }
        /// The theme in effect: the choice, or the system's.
        fn theme_name(&self) -> String {
            if twinui::platform::dark_mode() { "dark".into() } else { "light".into() }
        }
    }

    component ThemeOption(symbol, name, tag, chosen, tap) {
        if chosen {
            Card(action: tap, id: tag, radius: radius_lg, background: primary_light, border: tint, border_width: 2,
                 padding_x: 0, padding_y: lg, spacing: 0, align: center) {
                Text(symbol, style: emoji_large)
                Spacer(size: xs)
                Text(name, style: option, color: tint, weight: semibold)
            }
        } else {
            Card(action: tap, id: tag, radius: radius_lg, background: clear, border: border, border_width: 2,
                 padding_x: 0, padding_y: lg, spacing: 0, align: center) {
                Text(symbol, style: emoji_large)
                Spacer(size: xs)
                Text(name, style: option, color: text)
            }
        }
    }

    // Option without a symbol (the developer tools' languages).
    component LanguageOption(name, tag, chosen, tap) {
        if chosen {
            Card(action: tap, id: tag, radius: radius_lg, background: primary_light, border: tint, border_width: 2,
                 padding_x: 0, padding_y: lg, spacing: 0, align: center) {
                Text(name, style: option, color: tint, weight: semibold)
            }
        } else {
            Card(action: tap, id: tag, radius: radius_lg, background: clear, border: border, border_width: 2,
                 padding_x: 0, padding_y: lg, spacing: 0, align: center) {
                Text(name, style: option, color: text)
            }
        }
    }

    view(on_appear: appeared) {
        Column(spacing: 0, background: background) {
            ScreenHeader(heading: t("settings:screenTitle"), tag: "settings-title", back_tag: "settings-back")
            Scroll(spacing: 0, padding: xl, background: background) {
                // AppCard: lg inside its 1 dp border (17 here), md below it.
                Card(radius: radius_lg, background: card, border: border, padding: 17, spacing: 0) {
                    SectionHeader(symbol: "paintbrush.fill", symbol_color: text, heading: t("settings:sections.appearance.title"))
                    Text(t("settings:sections.appearance.description"), style: body, color: text_secondary)
                    Spacer(size: lg)
                    Row(spacing: md) {
                        ThemeOption(symbol: "📱", name: t("settings:themeOptions.system"), tag: "settings-theme-system",
                                    chosen: theme_system, tap: choose_system)
                        ThemeOption(symbol: "☀️", name: t("settings:themeOptions.light"), tag: "settings-theme-light",
                                    chosen: theme_light, tap: choose_light)
                        ThemeOption(symbol: "🌙", name: t("settings:themeOptions.dark"), tag: "settings-theme-dark",
                                    chosen: theme_dark, tap: choose_dark)
                    }
                }
                Spacer(size: 28)
                Card(radius: radius_lg, background: card, border: border, padding: 17, spacing: 0) {
                    SectionHeader(symbol: "trash.fill", symbol_color: error, heading: t("settings:sections.deleteAccount.title"))
                    Text(t("settings:sections.deleteAccount.description"), style: body, color: text_secondary)
                    Spacer(size: lg)
                    Card(action: delete_account, id: "settings-delete-account", radius: radius_md, background: error,
                         border: error, padding_x: 20, padding_y: 14, spacing: 0, dimmed: deleting) {
                        Row(spacing: sm, align: center) {
                            Icon("trash.fill", size: 18, color: on_primary, decorative: true)
                            Text(delete_words, style: body_bold, color: on_primary)
                        }
                    }
                }
                if dev_mode {
                    Spacer(size: 28)
                    Card(radius: radius_lg, background: card, border: border, padding: 17, spacing: 0) {
                        SectionHeader(symbol: "wrench.fill", symbol_color: text, heading: t("settings:sections.devTools.title"))
                        Text(t("settings:sections.devTools.description"), style: body, color: text_secondary)
                        Spacer(size: lg)
                        SectionHeader(symbol: "globe", symbol_color: text, heading: t("settings:languageSection.title"))
                        Text(t("settings:languageSection.description"), style: body, color: text_secondary)
                        Spacer(size: lg)
                        Row(spacing: md) {
                            LanguageOption(name: "English", tag: "settings-language-en", chosen: english, tap: choose_english)
                            LanguageOption(name: "Español", tag: "settings-language-es", chosen: spanish, tap: choose_spanish)
                        }
                    }
                }
                Spacer(size: 28)
                Card(radius: radius_lg, background: card, border: border, padding: 17, spacing: 0) {
                    Text(t("settings:sections.about.title"), style: subtitle, color: text)
                    ListItem(label: t("settings:sections.about.app"), value: app_name)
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
