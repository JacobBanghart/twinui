//! Home (android/app/.../home/HomeScreen.kt): who's cared for, the emergency button, contacts
//! and places, the emergency info card, settings.

use serde_json::json;

use crate::analytics::{self, Event};
use crate::store;
use twinui::t;

/// Set once the user has answered the dialog about exact alarms, either way.
const EXACT_ALARMS_ASKED: &str = "exact_alarms_asked";

twinui::screen! {
    pub struct Home {
        name: String,
        has_profile: bool,
        photo: String,
        contacts: i32,
        emergency: bool,
        seconds_left: i32,
        started_ms: i64,
        checked: i32,
        info: Vec<InfoItem>,
        asking_exact_alarms: bool,
        /// Times Home has come to the top in this process.
        entries: i32,
    }

    /// One line of the emergency info card.
    pub struct InfoItem {
        pub label: String,
        pub value: String,
    }

    impl Home {
        /// Each time Home comes to the top (nijii's mount effect, RN's useFocusEffect); not when
        /// the app comes back to the foreground.
        fn appeared(&mut self) {
            self.entries += 1;
            ask_for_notifications();
            let store = store();
            let profile = store.profile().ok().flatten();
            self.has_profile = profile.as_ref().is_some_and(|p| !p.name.is_empty());
            self.name = profile.as_ref().map(|p| p.name.clone()).unwrap_or_default();
            self.photo = profile.as_ref().and_then(|p| p.photo_uri.clone()).unwrap_or_default();
            self.contacts = store.contacts().map(|c| c.len() as i32).unwrap_or(0);
            let active = store.active_emergency().ok().flatten();
            self.emergency = active.is_some();
            // Back after a crash: the process couldn't start the countdown from the background.
            if let Some(active) = &active {
                crate::emergency::show_countdown(active);
            }
            self.started_ms = active.as_ref().and_then(|a| a.started_at_ms()).unwrap_or(0);
            self.checked = active.map_or(0, |a| a.checked_steps.len() as i32);
            self.tick();
            drop(store);
            self.info = profile
                .map(|p| {
                    [
                        (t!("home:emergencyInfo.healthNotes"), p.medical_conditions),
                        (t!("home:emergencyInfo.medications"), p.medications),
                        (t!("home:emergencyInfo.cognitiveStatus"), p.cognitive_status),
                        (t!("home:emergencyInfo.deescalation"), p.deescalation_techniques),
                    ]
                    .into_iter()
                    .filter_map(|(label, value)| {
                        value.filter(|v| !v.is_empty()).map(|value| InfoItem { label, value })
                    })
                    .collect()
                })
                .unwrap_or_default();
            self.check_exact_alarms();
        }

        /// Whether to say why alerts can come late. Also on each resume: back from the system's
        /// page without entering Home.
        fn check_exact_alarms(&mut self) {
            self.asking_exact_alarms = !twinui::platform::debuggable() && should_ask_for_exact_alarms(self.back_on_home());
        }
        /// Whether Home is back from another screen: not the first Home of the process, which is
        /// what opening the app shows, where the dialog could take a frightened user's first tap.
        pub(crate) fn back_on_home(&self) -> bool {
            self.entries > 1
        }
        fn allow_exact_alarms(&mut self) {
            self.exact_alarms_answered();
            twinui_notifications::open_exact_alarm_settings();
        }
        fn exact_alarms_answered(&mut self) {
            self.asking_exact_alarms = false;
            let _ = store().put_setting(EXACT_ALARMS_ASKED, "true");
        }

        /// Every second: the running search's countdown.
        fn tick(&mut self) {
            if self.emergency {
                let now = nijii_core::clock::AppClock::now_ms();
                self.seconds_left = nijii_core::emergency::seconds_remaining(self.started_ms, now) as i32;
            }
        }

        fn title(&self) -> String {
            if self.has_profile { self.name.clone() } else { t!("home:appTitle") }
        }

        fn expired(&self) -> bool {
            self.emergency && self.seconds_left == 0
        }

        /// How much of the search window has run out (0 to 1): the active button fills with it.
        fn sweep(&self) -> f64 {
            if !self.emergency || self.expired() {
                return 0.0;
            }
            let window = nijii_core::emergency::SEARCH_WINDOW_SECONDS as f64;
            (window - f64::from(self.seconds_left)) / window
        }

        fn button_title(&self) -> String {
            match (self.emergency, self.expired()) {
                (false, _) => t!("home:emergencyButton.startTitle"),
                (true, true) => t!("home:emergencyButton.timerExpiredTitle"),
                (true, false) => t!("home:emergencyButton.activeTitle"),
            }
        }

        fn button_subtitle(&self) -> String {
            match (self.emergency, self.expired()) {
                (false, _) => t!("home:emergencyButton.startSubtitle"),
                (true, true) => t!("home:emergencyButton.timerExpiredSubtitle"),
                (true, false) => t!("home:emergencyButton.remaining", time = nijii_core::emergency::format_countdown(i64::from(self.seconds_left)), checked = self.checked, total = nijii_core::emergency::STEP_IDS.len()),
            }
        }

        fn contacts_subtitle(&self) -> String {
            match self.contacts {
                0 => t!("home:quickActions.contactsNone"),
                n => t!("home:quickActions.contactsSaved", count = n),
            }
        }

        fn open_contacts(&mut self) {
            analytics::screen_viewed("contacts", "home");
            twinui::navigation::push(crate::contacts::Contacts::ROUTE);
        }

        fn open_settings(&mut self) {
            analytics::screen_viewed("settings", "home");
            twinui::navigation::push(crate::settings::Settings::ROUTE);
        }

        fn open_profile(&mut self) {
            analytics::screen_viewed("profile", "home");
            twinui::navigation::push(crate::profile::Profile::ROUTE);
        }
        fn open_emergency(&mut self) {
            twinui::navigation::push(crate::emergency::Emergency::ROUTE);
        }
        fn open_places(&mut self) {
            analytics::track(Event::DestinationAddTapped, json!({ "source": "home" }));
            twinui::navigation::push(crate::destinations::Places::ROUTE);
        }
        fn open_readout(&mut self) {
            analytics::screen_viewed("readout", "home");
            twinui::navigation::push(crate::readout::Readout::ROUTE);
        }
    }

    component QuickAction(symbol, heading, detail, tap, tag) {
        // A 44 circle, 8 to the title, 4 to the subtitle, padding lg; 17 = lg + nijii's 1 dp
        // border, which takes space there and is drawn inside here.
        Card(action: tap, id: tag, padding: 17, align: center) {
            Text(symbol, style: emoji, frame: 44, radius: round, background: primary_light, margin_bottom: sm)
            Text(heading, style: body_bold, color: text, margin_bottom: xs)
            Text(detail, style: caption, color: text_secondary)
        }
    }

    component EmergencyButton(tone) {
        // The idle red sweeps across the active one as the search window runs out. Read as one
        // ("title, subtitle"), as nijii's.
        Card(action: open_emergency, id: "home-start-emergency", label: format!("{}, {}", self.button_title(), self.button_subtitle()),
             radius: radius_xl, background: tone, progress: sweep, progress_color: emergency_idle, shadow: 4,
             padding_x: xl, padding_y: lg) {
            Row(gap: md) {
                Icon("exclamationmark.triangle.fill", look: [card, on_primary_circle], size: 28, color: on_primary,
                     decorative: true)
                Column(gap: 2, fill: true) {
                    Text(button_title, style: body_bold, color: on_primary)
                    Text(button_subtitle, style: caption, color: on_primary_soft)
                }
                Icon("chevron.right", size: 20, color: on_primary_faint, decorative: true)
            }
        }
    }

    view(on_enter: appeared, on_resume: check_exact_alarms, every_second: tick) {
        // Sections spaced by explicit gaps (xl under the header, lg under the rest), as nijii.
        Scroll(gap: 0, padding: lg, background: background, padding_top: 20) {
            Row(gap: md, margin_bottom: xl) {
                Column(gap: xxs, fill: true) {
                    if has_profile {
                        Text(t("home:caringFor"), style: caption, color: text_secondary, weight: semibold, upper: true,
                             tracking: 0.8)
                    }
                    Text(title, style: headline, color: text, lines: 1)
                }
                // One button, the pencil too, read as the words on the children: a `label:` here
                // would take `home-photo` out of the tree.
                Box(action: open_profile, id: "home-profile", align: bottom_end) {
                    if !photo.is_empty() {
                        Photo(photo, size: 56, shape: circle, id: "home-photo", label: t("profile:screenTitle"))
                    }
                    if photo.is_empty() {
                        Icon("person.fill", size: 28, color: text_secondary, label: t("profile:screenTitle"), frame: 56,
                             radius: round, background: primary_light, border: border)
                    }
                    Icon("pencil", size: 10, color: on_primary, decorative: true, frame: 20, radius: round,
                         background: tint, border: on_primary, border_width: 2)
                }
            }
            EmergencyButton(tone: if emergency { emergency_active } else { emergency_idle }, margin_bottom: lg)
            Row(gap: md, margin_bottom: lg) {
                // Read as their words, not their emoji.
                QuickAction(symbol: "📞", heading: t("home:quickActions.contacts"), detail: contacts_subtitle,
                            tap: open_contacts, tag: "home-contacts",
                            label: format!("{}, {}", t!("home:quickActions.contacts"), self.contacts_subtitle()))
                QuickAction(symbol: "📍", heading: t("home:quickActions.places"), detail: t("home:quickActions.placesSubtitle"),
                            tap: open_places, tag: "home-places",
                            label: format!("{}, {}", t!("home:quickActions.places"), t!("home:quickActions.placesSubtitle")))
            }
            if has_profile {
                Card(action: open_readout, id: "home-readout", padding: 17, gap: md, margin_bottom: lg) {
                    Row(gap: xxs) {
                        Text(t("home:emergencyInfo.title"), style: body_bold, color: text, fill: true)
                        Row(gap: xxs, radius: radius_md, background: primary_light, padding_x: sm, padding_y: xs) {
                            Text(t("home:emergencyInfo.script911"), style: caption, color: tint, weight: semibold)
                            Icon("chevron.right", size: 14, color: tint, decorative: true)
                        }
                    }
                    if !info.is_empty() {
                        Divider(color: border)
                        for item in info {
                            Column(gap: xxs) {
                                Text(item.label, style: small, color: text_secondary, weight: bold, upper: true,
                                     tracking: 0.6)
                                Text(item.value, color: text, lines: 2)
                            }
                        }
                    }
                }
            }
            Row(look: card, gap: sm, action: open_settings, id: "home-settings", padding: lg) {
                Icon("gearshape", size: 18, color: text_secondary, decorative: true)
                Text(t("home:settingsLink"), color: text, fill: true)
                Icon("chevron.right", size: 16, color: text_secondary, decorative: true)
            }
            // Over the emergency button, so a tap outside answers it too, unlike the dialogs of
            // a running search: someone in a hurry is one tap from starting.
            Modal(look: dialog, shown: asking_exact_alarms, on_dismiss: exact_alarms_answered, dismiss_outside: true) {
                Card(look: dialog_card) {
                    Text(t("settings:sections.alerts.title"), look: dialog_title)
                    Text(t("settings:sections.alerts.description"), look: dialog_message)
                    Row(gap: md, fill: true) {
                        Row(look: [card, dialog_button], gap: 0, justify: center, action: exact_alarms_answered,
                            id: "home-alarms-not-now", background: clear, border: border) {
                            Text(t("common:notNow"), style: body_bold, color: text, align: center)
                        }
                        Row(look: [card, dialog_button], gap: 0, justify: center, action: allow_exact_alarms,
                            id: "home-alarms-allow", background: primary) {
                            Text(t("common:openSettings"), style: body_bold, color: on_primary, align: center)
                        }
                    }
                }
            }
        }
    }
}

/// Whether Home's dialog about exact alarms has something to say: Home is back from another screen
/// (`back_on_home`), they're off, onboarding is done, no search is running, and it hasn't been
/// answered. Not until notifications are allowed: there's no alert to be late before that, and the
/// system's dialog is what's on screen. Debuggable builds
/// never get as far (`check_exact_alarms`), for the reason [`ask_for_notifications`] gives: Maestro
/// grants notifications and exact alarms start off, so it would sit over every flow.
pub(crate) fn should_ask_for_exact_alarms(back_on_home: bool) -> bool {
    let store = store();
    back_on_home
        && twinui_notifications::exact_alarms() == Some(false)
        && twinui_notifications::enabled()
        && store.is_onboarded().unwrap_or(false)
        && store.active_emergency().ok().flatten().is_none()
        && store.setting(EXACT_ALARMS_ASKED).ok().flatten().is_none()
}

/// Notifications for the countdown alerts: asked for once, on Home after onboarding (Android 13
/// up; iOS), as App.kt does. Not in debuggable builds, nijii's test builds, where the system's
/// dialog would sit over the flows.
fn ask_for_notifications() {
    if twinui::platform::debuggable() || !crate::away().should_ask_for_notifications().unwrap_or(false) {
        return;
    }
    // on_enter: the system's dialog closing doesn't bring Home back in, so this asks once.
    twinui_notifications::request_permission(|granted| {
        let _ = crate::away().notifications_answered(granted);
    });
}
