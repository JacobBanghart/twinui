//! Home (android/app/.../home/HomeScreen.kt): who's cared for, the emergency button, contacts
//! and places, the emergency info card, settings.

use serde_json::json;

use crate::analytics::{self, Event};
use crate::{store, tr, trv};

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
    }

    /// One line of the emergency info card.
    pub struct InfoItem {
        pub label: String,
        pub value: String,
    }

    impl Home {
        /// Every time Home shows (nijii: the screen's resume effect).
        fn appeared(&mut self) {
            ask_for_notifications();
            let store = store();
            let profile = store.profile().ok().flatten();
            self.has_profile = profile.as_ref().is_some_and(|p| !p.name.is_empty());
            self.name = profile.as_ref().map(|p| p.name.clone()).unwrap_or_default();
            self.photo = profile.as_ref().and_then(|p| p.photo_uri.clone()).unwrap_or_default();
            self.contacts = store.contacts().map(|c| c.len() as i32).unwrap_or(0);
            let active = store.active_emergency().ok().flatten();
            self.emergency = active.is_some();
            self.started_ms = active.as_ref().and_then(|a| a.started_at_ms()).unwrap_or(0);
            self.checked = active.map_or(0, |a| a.checked_steps.len() as i32);
            self.tick();
            drop(store);
            self.info = profile
                .map(|p| {
                    [
                        ("emergencyInfo.healthNotes", p.medical_conditions),
                        ("emergencyInfo.medications", p.medications),
                        ("emergencyInfo.cognitiveStatus", p.cognitive_status),
                        ("emergencyInfo.deescalation", p.deescalation_techniques),
                    ]
                    .into_iter()
                    .filter_map(|(key, value)| {
                        value.filter(|v| !v.is_empty()).map(|value| InfoItem { label: tr("home", key), value })
                    })
                    .collect()
                })
                .unwrap_or_default();
        }

        /// Every second: the running search's countdown.
        fn tick(&mut self) {
            if self.emergency {
                let now = nijii_core::clock::AppClock::now_ms();
                self.seconds_left = nijii_core::emergency::seconds_remaining(self.started_ms, now) as i32;
            }
        }

        fn title(&self) -> String {
            if self.has_profile { self.name.clone() } else { tr("home", "appTitle") }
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
                (false, _) => tr("home", "emergencyButton.startTitle"),
                (true, true) => trv("home", "emergencyButton.timerExpiredTitle", &[("emergencyNumber", json!(tr("common", "emergencyNumber")))]),
                (true, false) => tr("home", "emergencyButton.activeTitle"),
            }
        }

        fn button_subtitle(&self) -> String {
            match (self.emergency, self.expired()) {
                (false, _) => tr("home", "emergencyButton.startSubtitle"),
                (true, true) => tr("home", "emergencyButton.timerExpiredSubtitle"),
                (true, false) => trv("home", "emergencyButton.remaining", &[
                    ("time", json!(nijii_core::emergency::format_countdown(i64::from(self.seconds_left)))),
                    ("checked", json!(self.checked)),
                    ("total", json!(nijii_core::emergency::STEP_IDS.len())),
                ]),
            }
        }

        /// The button read as one ("title, subtitle"), as nijii's.
        fn button_label(&self) -> String {
            format!("{}, {}", self.button_title(), self.button_subtitle())
        }

        fn contacts_subtitle(&self) -> String {
            match self.contacts {
                0 => tr("home", "quickActions.contactsNone"),
                n => trv("home", "quickActions.contactsSaved", &[("count", json!(n))]),
            }
        }

        fn has_info(&self) -> bool {
            !self.info.is_empty()
        }

        fn open_contacts(&mut self) {
            analytics::screen_viewed("contacts", "home");
            twinui::navigation::push(crate::contacts::Contacts::ROUTE);
        }

        fn open_settings(&mut self) {
            analytics::screen_viewed("settings", "home");
            twinui::navigation::push(crate::settings::Settings::ROUTE);
        }

        fn has_photo(&self) -> bool { !self.photo.is_empty() }
        fn no_photo(&self) -> bool { self.photo.is_empty() }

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

    component QuickAction(symbol, label, detail, tap, tag) {
        // A 44 circle, 8 to the title, 4 to the subtitle, padding lg; 17 = lg + nijii's 1 dp
        // border, which takes space there and is drawn inside here.
        Card(action: tap, id: tag, radius: radius_lg, background: card, border: border, padding: 17,
             spacing: 0, align: center) {
            Card(size: 44, radius: round, background: primary_light, border: primary_light, padding: 0) {
                Text(symbol, style: emoji)
            }
            Spacer(size: sm)
            Text(label, style: body_bold, color: text)
            Spacer(size: xs)
            Text(detail, style: caption, color: text_secondary)
        }
    }

    component EmergencyButton(fill) {
        // The idle red sweeps across the active one as the search window runs out.
        Card(action: open_emergency, id: "home-start-emergency", label: button_label, radius: radius_xl, background: fill,
             border: clear, progress: sweep, progress_color: emergency_idle, shadow: 4, padding_x: xl, padding_y: lg) {
            Row(spacing: md) {
                Card(size: 44, radius: round, background: on_primary_wash, border: on_primary_wash, padding: 0) {
                    Icon("exclamationmark.triangle.fill", size: 28, color: on_primary, decorative: true)
                }
                Column(spacing: 2) {
                    Text(button_title, style: body_bold, color: on_primary)
                    Text(button_subtitle, style: caption, color: on_primary_soft)
                }
                Icon("chevron.right", size: 20, color: on_primary_faint, decorative: true)
            }
        }
    }

    view(on_appear: appeared, every_second: tick) {
        // Sections spaced by explicit gaps (xl under the header, lg under the rest), as nijii.
        Scroll(spacing: 0, padding: lg, background: background) {
            Spacer(size: xs)
            Row(spacing: md) {
                Column(spacing: xxs) {
                    if has_profile {
                        Text(t("home:caringFor"), style: caption, color: text_secondary, weight: semibold, upper: true,
                             tracking: 0.8)
                    }
                    Text(title, style: headline, color: text, lines: 1)
                }
                Stack(id: "home-profile", align: bottom_end) {
                    if has_photo {
                        Card(action: open_profile, size: 56, radius: round, background: clear, border: clear, border_width: 0,
                             padding: 0) {
                            Photo(photo, size: 56, shape: circle, id: "home-photo", decorative: true)
                        }
                    }
                    if no_photo {
                        Card(action: open_profile, size: 56, radius: round, background: primary_light, border: border,
                             padding: 0) {
                            Icon("person.fill", size: 28, color: text_secondary, decorative: true)
                        }
                    }
                    Card(size: 20, radius: round, background: tint, border: on_primary, border_width: 2, padding: 0) {
                        Icon("pencil", size: 10, color: on_primary, decorative: true)
                    }
                }
            }
            Spacer(size: xl)
            if emergency {
                EmergencyButton(fill: emergency_active)
            } else {
                EmergencyButton(fill: emergency_idle)
            }
            Spacer(size: lg)
            Row(spacing: md) {
                QuickAction(symbol: "📞", label: t("home:quickActions.contacts"), detail: contacts_subtitle,
                            tap: open_contacts, tag: "home-contacts")
                QuickAction(symbol: "📍", label: t("home:quickActions.places"), detail: t("home:quickActions.placesSubtitle"),
                            tap: open_places, tag: "home-places")
            }
            Spacer(size: lg)
            if has_profile {
                Card(action: open_readout, id: "home-readout", radius: radius_lg, background: card,
                     border: border, padding: 17, spacing: md) {
                    Row(spacing: xxs) {
                        Text(t("home:emergencyInfo.title"), style: body_bold, color: text)
                        Card(radius: radius_md, background: primary_light, border: primary_light, padding_x: sm,
                             padding_y: xs, rigid: true) {
                            Row(spacing: xxs) {
                                Text(t("home:emergencyInfo.script911"), style: caption, color: tint, weight: semibold)
                                Icon("chevron.right", size: 14, color: tint, decorative: true)
                            }
                        }
                    }
                    if has_info {
                        Divider(color: border)
                        for item in info {
                            Column(spacing: xxs) {
                                Text(item.label, style: small, color: text_secondary, weight: bold, upper: true,
                                     tracking: 0.6)
                                Text(item.value, style: body, color: text, lines: 2)
                            }
                        }
                    }
                }
                Spacer(size: lg)
            }
            Card(action: open_settings, id: "home-settings", radius: radius_lg, background: card,
                 border: border, padding: lg) {
                Row(spacing: sm) {
                    Icon("gearshape", size: 18, color: text_secondary, decorative: true)
                    Text(t("home:settingsLink"), style: body, color: text)
                    Icon("chevron.right", size: 16, color: text_secondary, decorative: true)
                }
            }
        }
    }
}

/// Notifications for the countdown alerts: asked for once, on Home after onboarding (Android 13
/// up; iOS), as App.kt does. Not in debuggable builds, nijii's test builds, where the system's
/// dialog would sit over the flows.
fn ask_for_notifications() {
    use std::sync::atomic::{AtomicBool, Ordering};
    static ASKING: AtomicBool = AtomicBool::new(false);
    if twinui::platform::debuggable() || !crate::away().should_ask_for_notifications().unwrap_or(false) {
        return;
    }
    // Home appears again when the system's dialog closes, before the answer arrives.
    if ASKING.swap(true, Ordering::SeqCst) {
        return;
    }
    twinui_notifications::request_permission(|granted| {
        let _ = crate::away().notifications_answered(granted);
        ASKING.store(false, Ordering::SeqCst);
    });
}
