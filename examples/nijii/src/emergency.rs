//! The emergency search (android/app/.../emergency/EmergencyScreen.kt): the 15-minute
//! countdown, what they're wearing, the actions (found, call 911, the info sheet, alert the
//! circle), the search protocol and the tips. nijii-core decides everything (the steps, the
//! countdown, its alerts, the alert text, alerts while away); the screen shows it, and the
//! phone vibrates with each alert.

use nijii_core::clock::AppClock;
use nijii_core::emergency::{self, ActiveEmergency, CountdownAlert};
use twinui_haptics::Haptic;
use serde_json::json;

use nijii_core::alerts::{emergency_ended_properties, sms_result_properties, DialTarget, SmsResult};
use nijii_core::analytics::Analytics;

use crate::analytics::{self, Event};
use crate::{away, local_time, store, tr, translator, trv};

const SEARCH_WINDOW_SECONDS: i64 = 15 * 60;

/// Which of nijii's modals shows (its `Modal` enum); none when empty.
const FOUND: &str = "found";
const LEAVE: &str = "leave";
const CATCH_UP_WARNING: &str = "catchup-warning";
const CATCH_UP_EXPIRED: &str = "catchup-expired";
const NO_CONTACTS: &str = "no-contacts";
const SMS_ERROR: &str = "sms-error";

twinui::screen! {
    pub struct Emergency {
        active: Option<ActiveEmergency>,
        /// Found ended this search; the screen is still up (its modal) until it's left.
        ended: bool,
        steps: Vec<Step>,
        wearing: String,
        show_wearing: bool,
        seconds_left: i32,
        /// Left (stopped) since the countdown was last read: coming back re-reads it, as nijii's
        /// ON_START does. A resume alone (the shade, a link) leaves it to `tick`, so a mark
        /// passed meanwhile still alerts.
        stopped: bool,
        name: Option<String>,
        techniques: Option<String>,
        dominant_hand: Option<String>,
        places: Vec<String>,
        modal: String,
    }

    /// A checklist row, with what it shows and its test ID.
    pub struct Step {
        pub id: String,
        pub tag: String,
        pub number: String,
        pub title: String,
        pub description: String,
        pub hint: String,
        pub has_hint: bool,
        pub checked: bool,
        pub urgent: bool,
        /// Urgent and not done: a red border and a PRIORITY badge.
        pub urgent_open: bool,
        /// "Check familiar places" with saved places, not done: lists them.
        pub show_places: bool,
        pub places: String,
    }

    impl Emergency {
        /// The screen shows: the running emergency, or a new one; alerts that came due while
        /// away are caught up.
        fn appeared(&mut self) {
            let store = store();
            let profile = store.profile().ok().flatten();
            self.name = profile.as_ref().map(|p| p.name.clone());
            self.techniques = profile.as_ref().and_then(|p| p.deescalation_techniques.clone()).filter(|t| !t.is_empty());
            self.dominant_hand = profile.and_then(|p| p.dominant_hand);
            self.places = store.destinations().unwrap_or_default().into_iter().map(|d| d.name).collect();
            let saved = store.active_emergency().ok().flatten();
            // Found ended it, and the screen shows again (back from the phone's home screen)
            // with the Found modal up: that's still this search, not a new one.
            if saved.is_none() && self.ended {
                return;
            }
            let active = match saved {
                Some(saved) => saved,
                None => {
                    analytics::event(Event::EmergencyStarted);
                    let started_at = iso(AppClock::now_ms());
                    let incident_id = store.create_incident(&started_at).ok();
                    let new = ActiveEmergency { started_at, wearing: String::new(), checked_steps: Vec::new(), incident_id };
                    let _ = store.save_active_emergency(&new);
                    twinui_haptics::play(Haptic::Warning);
                    new
                }
            };
            self.wearing = active.wearing.clone();
            let loaded = self.steps.is_empty() || self.active.as_ref().map(|a| &a.started_at) != Some(&active.started_at);
            if loaded {
                self.show_wearing = true;
                self.modal.clear();
            }
            self.active = Some(active);
            self.rebuild_steps();
            let now = AppClock::now_ms();
            if loaded || std::mem::take(&mut self.stopped) {
                self.seconds_left = self.remaining(now) as i32;
            }
            // Opened on a search whose time is already up.
            if loaded && self.seconds_left <= 0 {
                twinui_haptics::play(Haptic::Error);
            }
            if let Ok(Some(alert)) = away().shown(now) {
                buzz(alert);
                self.modal = match alert {
                    CountdownAlert::Warning => CATCH_UP_WARNING,
                    CountdownAlert::Expired => CATCH_UP_EXPIRED,
                }
                .into();
            }
        }

        /// Off the screen: the countdown's alerts become notifications.
        fn left(&mut self) {
            self.stopped = true;
            let _ = away().left(AppClock::now_ms());
        }

        /// Every second on the screen: the countdown, re-derived from the start (alerts fire on
        /// crossing a mark).
        fn tick(&mut self) {
            let now = AppClock::now_ms();
            let next = self.remaining(now);
            let prev = i64::from(self.seconds_left);
            for alert in away().in_app_alerts(prev, next, now) {
                buzz(alert);
            }
            self.seconds_left = next as i32;
        }

        fn remaining(&self, now: i64) -> i64 {
            self.active.as_ref().and_then(|a| a.started_at_ms()).map_or(SEARCH_WINDOW_SECONDS, |s| emergency::seconds_remaining(s, now))
        }

        fn rebuild_steps(&mut self) {
            let checked = self.active.as_ref().map(|a| a.checked_steps.clone()).unwrap_or_default();
            let number = tr("common", "emergencyNumber");
            let places = {
                let shown: Vec<&str> = self.places.iter().take(5).map(String::as_str).collect();
                let more = self.places.len().saturating_sub(5);
                shown.join(" • ") + &if more > 0 { format!(" +{more}") } else { String::new() }
            };
            self.steps = emergency::build_initial_steps(&translator("emergency"), &number)
                .into_iter()
                .map(|s| {
                    let done = checked.contains(&s.id);
                    Step {
                        tag: format!("emergency-step-{}", s.id),
                        number: s.step.to_string(),
                        has_hint: s.hint.is_some(),
                        hint: s.hint.map(|h| format!("💡 {h}")).unwrap_or_default(),
                        urgent_open: s.urgent && !done,
                        show_places: s.id == "familiar_places" && !self.places.is_empty() && !done,
                        places: places.clone(),
                        checked: done,
                        urgent: s.urgent,
                        title: s.title,
                        description: s.description,
                        id: s.id,
                    }
                })
                .collect();
        }

        fn save(&mut self) {
            let Some(active) = self.active.as_mut() else { return };
            active.wearing = self.wearing.clone();
            active.checked_steps = self.steps.iter().filter(|s| s.checked).map(|s| s.id.clone()).collect();
            let _ = store().save_active_emergency(active);
        }

        fn toggle(&mut self, index: u32) {
            let Some(id) = self.steps.get(index as usize).map(|s| s.id.clone()) else { return };
            if let Some(active) = self.active.as_mut() {
                if let Some(at) = active.checked_steps.iter().position(|c| *c == id) {
                    active.checked_steps.remove(at);
                } else {
                    analytics::track(Event::EmergencyStepCompleted, json!({ "step": id }));
                    active.checked_steps.push(id);
                }
            }
            self.rebuild_steps();
            self.save();
        }

        fn wearing_changed(&mut self) {
            self.save();
        }

        fn dismiss_wearing(&mut self) {
            self.show_wearing = false;
        }

        fn record(&mut self, outcome: Option<&str>, ended: bool) {
            let Some(active) = self.active.clone() else { return };
            let ended_at = ended.then(|| iso(AppClock::now_ms()));
            let checked: Vec<String> = self.steps.iter().filter(|s| s.checked).map(|s| s.id.clone()).collect();
            let id = store().record_incident(active.incident_id, &active.started_at, &checked, &self.wearing, outcome, ended_at.as_deref());
            if let (Ok(id), Some(a)) = (id, self.active.as_mut()) {
                a.incident_id = Some(id);
            }
        }

        /// emergency_completed's and emergency_cancelled's: how long, and how many steps done.
        fn ended_properties(&self) -> nijii_core::alerts::Properties {
            let started = self.active.as_ref().and_then(|a| a.started_at_ms()).unwrap_or_else(AppClock::now_ms);
            emergency_ended_properties(started, AppClock::now_ms(), self.steps.iter().filter(|s| s.checked).count())
        }

        fn found(&mut self) {
            Analytics::track(Event::EmergencyCompleted, self.ended_properties());
            self.record(Some("found"), true);
            let _ = store().clear_active_emergency();
            let _ = away().ended();
            self.ended = true;
            self.modal = FOUND.into();
        }

        fn call(&mut self) {
            analytics::track(Event::Emergency_911_Called, json!({
                "seconds_elapsed": SEARCH_WINDOW_SECONDS - i64::from(self.seconds_left),
                "checked_count": self.steps.iter().filter(|s| s.checked).count(),
            }));
            // Calling marks the step done; a second call must not un-check it (nijii's F-17).
            if let Some(index) = self.steps.iter().position(|s| s.id == "call_911" && !s.checked) {
                self.toggle(index as u32);
            }
            analytics::dial(&tr("common", "emergencyNumber"), DialTarget::Emergency, "emergency");
            self.record(Some("911_called"), false);
        }

        fn readout(&mut self) {
            analytics::screen_viewed("readout", "emergency");
            twinui::navigation::push(crate::readout::Readout::ROUTE);
        }

        /// A text to the alert circle, through the phone's messages app.
        fn alert_circle(&mut self) {
            let phones: Vec<String> = store().emergency_contacts().unwrap_or_default().into_iter().map(|c| c.phone).collect();
            let recipients = nijii_core::phone::normalize_unique_sms_recipients(&phones);
            if recipients.is_empty() {
                self.modal = NO_CONTACTS.into();
                return;
            }
            let started = self.active.as_ref().and_then(|a| a.started_at_ms()).unwrap_or_else(AppClock::now_ms);
            let message = emergency::build_alert_sms(&translator("emergency"), self.name.as_deref(), &local_time(started), &self.wearing);
            let to: Vec<&str> = recipients.iter().map(String::as_str).collect();
            // iOS's message sheet says whether it went; Android's messages app doesn't.
            let count = to.len();
            twinui_links::compose_text(&to, &message, move |result| {
                use twinui_links::TextResult;
                let sms = match result {
                    TextResult::Sent => SmsResult::Sent,
                    TextResult::Cancelled => SmsResult::Cancelled,
                    TextResult::Failed => SmsResult::Failed,
                    TextResult::Unavailable => SmsResult::Unavailable,
                    TextResult::HandedOff => SmsResult::HandedOff,
                };
                if matches!(result, TextResult::Sent | TextResult::HandedOff) {
                    analytics::track(Event::EmergencyContactsAlerted, json!({ "recipient_count": count }));
                }
                Analytics::track(Event::EmergencySmsResult, sms_result_properties(sms, count));
                if result == TextResult::Unavailable {
                    EmergencyModel::shared().update(|e| e.modal = SMS_ERROR.into());
                }
            });
        }

        /// Back (the header's and the system's): ask first.
        fn ask_to_leave(&mut self) {
            if self.modal.is_empty() {
                self.modal = LEAVE.into();
            } else {
                self.dismiss();
            }
        }

        fn dismiss(&mut self) {
            let found = self.modal == FOUND;
            self.modal.clear();
            if found {
                self.ended = false;
            twinui::navigation::back();
            }
        }

        fn leave(&mut self) {
            analytics::event(Event::EmergencyLeave);
            self.modal.clear();
            self.ended = false;
            twinui::navigation::back();
        }

        fn end(&mut self) {
            Analytics::track(Event::EmergencyCancelled, self.ended_properties());
            self.modal.clear();
            self.record(None, true);
            let _ = store().clear_active_emergency();
            let _ = away().ended();
            self.ended = false;
            twinui::navigation::back();
        }

        fn expired(&self) -> bool {
            self.seconds_left <= 0
        }

        fn timer_label(&self) -> String {
            if self.expired() {
                trv("emergency", "timer.labelExpired", &[("emergencyNumber", json!(tr("common", "emergencyNumber")))])
            } else {
                tr("emergency", "timer.labelActive")
            }
        }

        fn timer(&self) -> String {
            emergency::format_countdown(i64::from(self.seconds_left.max(0)))
        }

        fn timer_hint(&self) -> String {
            if self.expired() {
                trv("emergency", "timer.hintExpired", &[("emergencyNumber", json!(tr("common", "emergencyNumber")))])
            } else {
                tr("emergency", "timer.hintActive")
            }
        }

        fn progress(&self) -> f64 {
            let checked = self.steps.iter().filter(|s| s.checked).count();
            if self.steps.is_empty() { 0.0 } else { checked as f64 / self.steps.len() as f64 }
        }

        fn progress_text(&self) -> String {
            let checked = self.steps.iter().filter(|s| s.checked).count();
            trv("emergency", "timer.stepsProgress", &[("checked", json!(checked)), ("total", json!(self.steps.len()))])
        }

        fn checklist_count(&self) -> String {
            format!("{}/{}", self.steps.iter().filter(|s| s.checked).count(), self.steps.len())
        }

        fn has_direction(&self) -> bool {
            self.direction().is_some()
        }

        fn direction_text(&self) -> String {
            self.direction().unwrap_or_default()
        }

        fn direction(&self) -> Option<String> {
            emergency::direction_hint(&translator("emergency"), self.dominant_hand.as_deref())
        }

        fn wearing_hint(&self) -> String {
            trv("emergency", "wearing.hint", &[("emergencyNumber", json!(tr("common", "emergencyNumber")))])
        }

        fn call_words(&self) -> String {
            trv("emergency", "actions.call911", &[("emergencyNumber", json!(tr("common", "emergencyNumber")))])
        }

        fn tips(&self) -> String {
            match &self.techniques {
                Some(t) => format!("{}\n• {t}", tr("emergency", "tips.body")),
                None => tr("emergency", "tips.body"),
            }
        }

        fn modal_found(&self) -> bool { self.modal == FOUND }
        fn modal_leave(&self) -> bool { self.modal == LEAVE }
        fn modal_catch_up(&self) -> bool { self.modal == CATCH_UP_WARNING || self.modal == CATCH_UP_EXPIRED }
        fn catch_up_expired(&self) -> bool { self.modal == CATCH_UP_EXPIRED }
        fn modal_info(&self) -> bool { self.modal == NO_CONTACTS || self.modal == SMS_ERROR }

        fn catch_up_title(&self) -> String { self.catch_up_text("title") }
        fn catch_up_body(&self) -> String { self.catch_up_text("body") }
        fn catch_up_text(&self, part: &str) -> String {
            let key = if self.modal == CATCH_UP_EXPIRED { "expired" } else { "warning" };
            trv("emergency", &format!("alerts.{key}.{part}"), &[("emergencyNumber", json!(tr("common", "emergencyNumber")))])
        }

        fn info_title(&self) -> String {
            tr("emergency", if self.modal == NO_CONTACTS { "modal.noContacts.title" } else { "modal.smsError.title" })
        }

        fn info_message(&self) -> String {
            tr("emergency", if self.modal == NO_CONTACTS { "modal.noContacts.message" } else { "modal.smsError.message" })
        }
    }

    // A modal's full-width button.
    component ModalButton(words, tag, fill, tap) {
        Card(action: tap, id: tag, radius: radius_md, background: fill, border: fill, padding_x: lg, padding_y: md,
             spacing: 0, align: center) {
            Text(words, style: body_bold, color: on_primary)
        }
    }

    view(on_appear: appeared, on_leave: left, every_second: tick, on_back: ask_to_leave) {
        Column(spacing: 0, background: background, id: "emergency-screen") {
            // ScreenHeader with the warning icon before the title.
            Column(spacing: 0, padding: md) {
                Stack(align: center, fill: true) {
                    Row(spacing: xs, justify: center) {
                        Icon("exclamationmark.triangle.fill", size: 18, color: error, decorative: true)
                        Text(t("emergency:screenTitle"), style: title, color: text, lines: 1, id: "emergency-title")
                    }
                    Row(spacing: 0) {
                        Card(action: ask_to_leave, id: "emergency-back", background: clear, border: clear, padding: 0,
                             radius: 0, rigid: true) {
                            Row(spacing: 0) {
                                Icon("chevron.left", size: 22, color: tint, label: t("common:back"))
                                Spacer(size: 22)
                            }
                        }
                        Spacer()
                    }
                }
            }
            Scroll(spacing: lg, padding: lg, background: background) {
                // The timer card.
                if expired {
                    Card(radius: radius_xl, background: error, border: error, shadow: 4, padding: xl, spacing: xs,
                         align: center) {
                        Text(timer_label, style: caption, weight: semibold, tracking: 1, upper: true, color: on_primary_75,
                             id: "emergency-timer-label")
                        Text(timer, style: countdown, color: on_primary, id: "emergency-timer")
                        Text(timer_hint, style: body, color: on_primary_90, align: center)
                        Spacer(size: sm)
                        Progress(progress, height: 6, radius: 3, color: on_primary, track: on_primary_25)
                        Text(progress_text, style: caption, color: on_primary_90, align: center, id: "emergency-progress")
                    }
                } else {
                    Card(radius: radius_xl, background: primary_700, border: primary_700, shadow: 4, padding: xl, spacing: xs,
                         align: center) {
                        Text(timer_label, style: caption, weight: semibold, tracking: 1, upper: true, color: on_primary_75,
                             id: "emergency-timer-label")
                        Text(timer, style: countdown, color: on_primary, id: "emergency-timer")
                        Text(timer_hint, style: body, color: on_primary_90, align: center)
                        Spacer(size: sm)
                        Progress(progress, height: 6, radius: 3, color: on_primary, track: on_primary_25)
                        Text(progress_text, style: caption, color: on_primary_90, align: center, id: "emergency-progress")
                    }
                }
                if has_direction {
                    Card(radius: radius_lg, background: direction_bg, border: direction_border, padding: md, spacing: 0) {
                        Text(direction_text, style: body_bold, color: direction_text)
                    }
                }
                if show_wearing {
                    Card(radius: radius_lg, background: card, border: border, padding: 17, spacing: sm) {
                        Text(t("emergency:wearing.label"), style: body_bold, color: text)
                        Text(wearing_hint, style: caption, color: text_secondary)
                        TextField(wearing, placeholder: t("emergency:wearing.placeholder"),
                                  id: "emergency-wearing-input", background: wearing_bg, border: input_border,
                                  padding_x: 13, lines: 3, height: 64, capitalize: sentences, on_change: wearing_changed)
                        Row(spacing: 0) {
                            Spacer()
                            Card(action: dismiss_wearing, id: "emergency-wearing-dismiss", background: clear, border: clear,
                                 radius: 0, padding_x: 0, padding_y: xs, rigid: true) {
                                Text(t("emergency:wearing.dismiss"), style: caption, color: text_secondary)
                            }
                        }
                    }
                }
                // The actions.
                Column(spacing: sm) {
                    Card(action: found, id: "emergency-found", radius: radius_lg, background: success, border: success, shadow: 2,
                         padding_x: xl, padding_y: lg, spacing: 0) {
                        Row(spacing: sm, justify: center) {
                            Icon("checkmark.circle.fill", size: 22, color: on_primary, decorative: true)
                            Text(t("emergency:actions.foundSafe"), style: action, color: on_primary)
                        }
                    }
                    if expired {
                        Card(action: call, id: "emergency-call-911", radius: radius_lg, background: error, border: error, shadow: 2,
                             padding_x: xl, padding_y: lg, spacing: 0, align: center) {
                            Text(call_words, style: action, color: on_primary)
                        }
                    } else {
                        Card(action: call, id: "emergency-call-911", radius: radius_lg, background: clear, border: error,
                             border_width: 2, padding_x: xl, padding_y: 18, spacing: 0, align: center) {
                            Text(call_words, style: action, color: error)
                        }
                    }
                    Row(spacing: sm) {
                        Card(action: readout, id: "emergency-readout", radius: radius_lg, background: card, border: border,
                             padding: 13, spacing: 0, align: center) {
                            Text(t("emergency:actions.infoSheet"), style: body_bold, color: text)
                        }
                        Card(action: alert_circle, id: "emergency-alert-contacts", radius: radius_lg, background: card,
                             border: border, padding: 13, spacing: 0, align: center) {
                            Text(t("emergency:actions.alertCircle"), style: body_bold, color: text)
                        }
                    }
                }
                // The search protocol.
                Column(spacing: sm) {
                    Row(spacing: 0) {
                        Text(t("emergency:checklist.title"), style: title, color: text)
                        Text(checklist_count, style: body_bold, color: text_secondary)
                    }
                    for step, index in steps {
                        if step.checked {
                            Card(action: toggle(index), id: step.tag, radius: radius_lg, background: primary_50,
                                 border: primary_300, padding: 13, spacing: 0, opacity: 0.75) {
                                Row(spacing: md, align: top) {
                                    Card(size: 32, radius: round, background: primary_600, border: primary_600, padding: 0) {
                                        Icon("checkmark", size: 14, color: on_primary, decorative: true)
                                    }
                                    Column(spacing: xs) {
                                        Text(step.title, style: body_bold, color: text_secondary, strike: true)
                                        Text(step.description, style: step_text, color: text_secondary)
                                    }
                                }
                            }
                        } else {
                            if step.urgent {
                                Card(action: toggle(index), id: step.tag, radius: radius_lg, background: card, border: error,
                                     border_width: 2, padding: 14, spacing: 0) {
                                    Row(spacing: md, align: top) {
                                        Card(size: 32, radius: round, background: urgent_wash, border: error, border_width: 1.5,
                                             padding: 0) {
                                            Text(step.number, style: caption, weight: bold, color: error)
                                        }
                                        Column(spacing: xs) {
                                            Row(spacing: sm) {
                                                Text(step.title, style: body_bold, color: text)
                                                Card(radius: radius_sm, background: error, border: error, padding_x: sm,
                                                     padding_y: xxs, rigid: true, spacing: 0) {
                                                    Text(t("emergency:checklist.priority"), style: small, weight: bold,
                                                         tracking: 0.5, color: on_primary)
                                                }
                                            }
                                            Text(step.description, style: step_text, color: text_secondary)
                                            if step.has_hint {
                                                Text(step.hint, style: caption, italic: true, color: primary_600)
                                            }
                                        }
                                    }
                                }
                            } else {
                                Card(action: toggle(index), id: step.tag, radius: radius_lg, background: card, border: border,
                                     padding: 13, spacing: 0) {
                                    Row(spacing: md, align: top) {
                                        Card(size: 32, radius: round, background: step_number_bg, border: step_number_bg,
                                             padding: 0) {
                                            Text(step.number, style: caption, weight: bold, color: step_number)
                                        }
                                        Column(spacing: xs) {
                                            Text(step.title, style: body_bold, color: text)
                                            Text(step.description, style: step_text, color: text_secondary)
                                            if step.has_hint {
                                                Text(step.hint, style: caption, italic: true, color: primary_600)
                                            }
                                            if step.show_places {
                                                Spacer(size: xs)
                                                Divider(color: border)
                                                Text(t("emergency:checklist.savedPlaces"), style: small, weight: semibold,
                                                     tracking: 0.4, upper: true, color: text_secondary)
                                                Text(step.places, style: caption, color: primary_600, lines: 2)
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                // When you find them.
                Card(radius: radius_lg, background: tips_bg, border: tips_border, padding: 17, spacing: sm) {
                    Text(t("emergency:tips.title"), style: body_bold, color: tips_title)
                    Text(tips, style: tips, color: tips_text, lines: 5)
                }
                Spacer(size: xxl)
            }
            Modal(shown: modal_found, on_dismiss: dismiss, scrim: overlay, max_width: 340, padding: xl,
                  dismiss_outside: false) {
                Card(radius: radius_xl, background: card, border: card, padding: xl, spacing: md, align: center) {
                    Card(size: 72, radius: round, background: success_wash, border: success_wash, padding: 0) {
                        Icon("checkmark.circle.fill", size: 40, color: success, decorative: true)
                    }
                    Text(t("emergency:modal.found.title"), style: title, color: text, align: center)
                    Text(t("emergency:modal.found.message"), style: modal_text, color: text_secondary, align: center)
                    ModalButton(words: t("common:ok"), tag: "emergency-modal-found-ok", fill: success, tap: dismiss)
                }
            }
            Modal(shown: modal_leave, on_dismiss: dismiss, scrim: overlay, max_width: 340, padding: xl,
                  dismiss_outside: false) {
                Card(radius: radius_xl, background: card, border: card, padding: xl, spacing: md, align: center) {
                    Text(t("emergency:modal.leave.title"), style: title, color: text, align: center)
                    Text(t("emergency:modal.leave.message"), style: modal_text, color: text_secondary, align: center)
                    Row(spacing: md) {
                        Card(action: dismiss, id: "emergency-modal-leave-stay", radius: radius_md, background: clear,
                             border: border, padding_x: lg, padding_y: md, spacing: 0, align: center) {
                            Text(t("emergency:modal.leave.stay"), style: body_bold, color: text)
                        }
                        Card(action: leave, id: "emergency-modal-leave-leave", radius: radius_md, background: primary,
                             border: primary, padding_x: lg, padding_y: md, spacing: 0, align: center) {
                            Text(t("emergency:modal.leave.leave"), style: body_bold, color: on_primary)
                        }
                    }
                    Card(action: end, id: "emergency-modal-leave-end", background: clear, border: clear, radius: 0,
                         padding_x: 0, padding_y: md, rigid: true, spacing: 0) {
                        Text(t("emergency:modal.leave.end"), style: body_bold, color: error)
                    }
                }
            }
            Modal(shown: modal_catch_up, on_dismiss: dismiss, scrim: overlay, max_width: 340, padding: xl,
                  dismiss_outside: false) {
                Card(radius: radius_xl, background: card, border: card, padding: xl, spacing: md, align: center) {
                    Text(catch_up_title, style: title, color: text, align: center)
                    Text(catch_up_body, style: modal_text, color: text_secondary, align: center)
                    if catch_up_expired {
                        ModalButton(words: t("common:ok"), tag: "emergency-modal-catchup-ok", fill: error, tap: dismiss)
                    } else {
                        ModalButton(words: t("common:ok"), tag: "emergency-modal-catchup-ok", fill: primary, tap: dismiss)
                    }
                }
            }
            Modal(shown: modal_info, on_dismiss: dismiss, scrim: overlay, max_width: 340, padding: xl,
                  dismiss_outside: false) {
                Card(radius: radius_xl, background: card, border: card, padding: xl, spacing: md, align: center) {
                    Text(info_title, style: title, color: text, align: center)
                    Text(info_message, style: modal_text, color: text_secondary, align: center)
                    ModalButton(words: t("common:ok"), tag: "emergency-modal-info-ok", fill: primary, tap: dismiss)
                }
            }
        }
    }
}

/// A countdown alert's vibration, as nijii's: a short double buzz for the warning, a long one
/// when time's up.
fn buzz(alert: CountdownAlert) {
    twinui_haptics::play(match alert {
        CountdownAlert::Warning => Haptic::Warning,
        CountdownAlert::Expired => Haptic::Alarm,
    });
}

/// An instant as nijii stores it: RFC 3339 in UTC.
fn iso(ms: i64) -> String {
    chrono_like_iso(ms)
}

/// "2026-10-06T16:00:00.000Z" without a time crate: days from the civil calendar.
fn chrono_like_iso(ms: i64) -> String {
    let secs = ms.div_euclid(1000);
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Howard Hinnant's days-to-civil.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}.{:03}Z", rem / 3600, rem / 60 % 60, rem % 60, ms.rem_euclid(1000))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A resume alone (the shade pulled down, a link opened) doesn't swallow a countdown mark:
    /// the next tick still alerts, as nijii's countdown does across ON_PAUSE/ON_RESUME.
    #[test]
    fn a_resume_keeps_the_marks_for_the_tick() {
        let dir = std::env::temp_dir().join(format!("nijii-countdown-{}", std::process::id()));
        twinui::platform::platform_started(dir.to_string_lossy().into(), "en-US".into(), false, 0, true);
        crate::start();
        AppClock::set_test_seams(true);
        AppClock::handle_link("backtosafety://debug/clock?at=2026-11-02T17:00:00Z");
        static ALERTS: AtomicUsize = AtomicUsize::new(0);
        nijii_core::analytics::Analytics::set_sink(|name, _| {
            if name == "countdown_alert" {
                ALERTS.fetch_add(1, Ordering::SeqCst);
            }
        });

        let model = EmergencyModel::shared();
        model.update(|m| m.appeared());
        model.update(|m| m.tick());
        AppClock::handle_link("backtosafety://debug/clock?advance=610");
        // The link resumes the activity: on_appear runs before the next tick.
        model.update(|m| m.appeared());
        model.update(|m| m.tick());
        assert_eq!(ALERTS.load(Ordering::SeqCst), 1, "the 5-minute warning");

        // Left (stopped) and back: the countdown is re-read, and EmergencyAway's catch-up has it.
        model.update(|m| m.left());
        AppClock::handle_link("backtosafety://debug/clock?advance=60");
        model.update(|m| m.appeared());
        model.update(|m| m.tick());
        assert_eq!(ALERTS.load(Ordering::SeqCst), 1, "no in-app alert for time spent away");
        let _ = std::fs::remove_dir_all(dir);
    }
}
