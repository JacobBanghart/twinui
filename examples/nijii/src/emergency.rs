//! The emergency search (android/app/.../emergency/EmergencyScreen.kt): the 15-minute
//! countdown, what they're wearing, the actions (found, call 911, the info sheet, alert the
//! circle), the search protocol and the tips. nijii-core decides everything (the steps, the
//! countdown, its alerts, the alert text, alerts while away); the screen shows it, and the
//! phone vibrates with each alert. An ongoing notification runs with the search, which the
//! hand-written app doesn't have: it's what keeps alerts on time with the phone locked, where
//! exact alarms are off, as they are by default from Android 14.

use nijii_core::clock::AppClock;
use nijii_core::emergency::{self, ActiveEmergency, CountdownAlert};
use twinui_haptics::Haptic;
use serde_json::json;

use nijii_core::alerts::{alerts_to_schedule, emergency_ended_properties, sms_result_properties, DialTarget, SmsResult};
use nijii_core::analytics::Analytics;
use nijii_core::emergency_away::AlertScheduler;
use nijii_core::store::StoreError;

use crate::analytics::{self, Event};
use crate::{away, local_time, store, translator};
use twinui::t;

const SEARCH_WINDOW_SECONDS: i64 = 15 * 60;
/// The running search's own channel: silent, unlike the alerts'.
pub(crate) const ONGOING_CHANNEL: &str = "emergency-search";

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
        steps: Vec<Step>,
        wearing: String,
        show_wearing: bool,
        seconds_left: i32,
        name: Option<String>,
        techniques: Option<String>,
        dominant_hand: Option<String>,
        places: Vec<String>,
        modal: String,
        /// A failed save was reported, until one works: not once per keystroke.
        save_failing: bool,
    }

    /// A checklist row, with what it shows and its test ID.
    pub struct Step {
        pub id: String,
        pub number: String,
        pub title: String,
        pub description: String,
        pub hint: String,
        pub checked: bool,
        pub urgent: bool,
        pub places: String,
    }

    impl Emergency {
        /// On the screen (nijii's mount effect): the running emergency, or a new one.
        fn entered(&mut self) {
            let store = store();
            let profile = store.profile().ok().flatten();
            self.name = profile.as_ref().map(|p| p.name.clone());
            self.techniques = profile.as_ref().and_then(|p| p.deescalation_techniques.clone()).filter(|t| !t.is_empty());
            self.dominant_hand = profile.and_then(|p| p.dominant_hand);
            self.places = store.destinations().unwrap_or_default().into_iter().map(|d| d.name).collect();
            let active = match store.active_emergency().ok().flatten() {
                Some(saved) => saved,
                None => {
                    analytics::event(Event::EmergencyStarted);
                    let started_at = iso(AppClock::now_ms());
                    let incident_id = store.create_incident(&started_at).ok();
                    let new = ActiveEmergency { started_at, wearing: String::new(), checked_steps: Vec::new(), incident_id };
                    if let Err(e) = store.save_active_emergency(&new) {
                        self.save_failed(&e);
                    }
                    twinui_haptics::play(Haptic::Warning);
                    new
                }
            };
            show_countdown(&active);
            self.wearing = active.wearing.clone();
            let loaded = self.steps.is_empty() || self.active.as_ref().map(|a| &a.started_at) != Some(&active.started_at);
            if loaded {
                self.show_wearing = true;
                self.modal.clear();
            }
            self.active = Some(active);
            self.rebuild_steps();
            // Opened on a search whose time is already up.
            if loaded && self.remaining(AppClock::now_ms()) <= 0 {
                twinui_haptics::play(Haptic::Error);
            }
        }

        /// Showing (nijii's ON_START: entered, or back from another screen or app): the
        /// countdown picks up from now, and an alert that came due while away is caught up.
        fn shown(&mut self) {
            let now = AppClock::now_ms();
            self.seconds_left = self.remaining(now) as i32;
            if let Ok(Some(alert)) = away().shown(now) {
                buzz(alert);
                self.modal = match alert {
                    CountdownAlert::Warning => CATCH_UP_WARNING,
                    CountdownAlert::Expired => CATCH_UP_EXPIRED,
                }
                .into();
            }
        }

        /// Not showing (another screen on top, the app in the background): the countdown's
        /// alerts become notifications. EmergencyAway arms from what's saved, so what didn't save
        /// gets another try; if the store still can't help, they go out from what's here.
        fn left(&mut self) {
            let now = AppClock::now_ms();
            if !self.save() || away().left(now).is_err() {
                if let Some(started) = self.active.as_ref().and_then(|a| a.started_at_ms()) {
                    crate::Notifier.schedule(alerts_to_schedule(started, now));
                }
            }
        }

        /// Every second on the screen: the countdown, re-derived from the start (alerts fire on
        /// crossing a mark).
        fn tick(&mut self) {
            // Over, under the found dialog: nothing more comes due.
            if self.active.is_none() {
                return;
            }
            let now = AppClock::now_ms();
            let next = self.remaining(now);
            let prev = i64::from(self.seconds_left);
            for alert in away().in_app_alerts(prev, next, now) {
                buzz(alert);
            }
            self.seconds_left = next as i32;
        }

        fn remaining(&self, now: i64) -> i64 {
            // Over: the countdown stays where it stopped.
            let Some(active) = &self.active else { return i64::from(self.seconds_left) };
            active.started_at_ms().map_or(SEARCH_WINDOW_SECONDS, |s| emergency::seconds_remaining(s, now))
        }

        fn rebuild_steps(&mut self) {
            let checked = self.active.as_ref().map(|a| a.checked_steps.clone()).unwrap_or_default();
            let number = t!("common:emergencyNumber");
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
                        number: s.step.to_string(),
                        hint: s.hint.map(|h| format!("💡 {h}")).unwrap_or_default(),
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

        /// Whether the running search is saved (a search that's over has nothing to save).
        fn save(&mut self) -> bool {
            let Some(active) = self.active.as_mut() else { return true };
            active.wearing = self.wearing.clone();
            active.checked_steps = self.steps.iter().filter(|s| s.checked).map(|s| s.id.clone()).collect();
            match store().save_active_emergency(active) {
                Ok(()) => {
                    self.save_failing = false;
                    true
                }
                Err(e) => {
                    self.save_failed(&e);
                    false
                }
            }
        }

        /// A search that isn't saved won't survive a restart: the caregiver has to know.
        fn save_failed(&mut self, error: &StoreError) {
            analytics::save_failed("emergency", "save", error);
            if !self.save_failing {
                self.save_failing = true;
                twinui::dialog::alert(&t!("common:error"), &t!("common:saveFailed"), &t!("common:ok"));
            }
        }

        fn toggle(&mut self, index: u32) {
            // A tap on the way out: a save here would bring back a search that's over.
            if self.active.is_none() {
                return;
            }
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
            // A second tap, or one on the way out.
            if self.active.is_none() {
                return;
            }
            Analytics::track(Event::EmergencyCompleted, self.ended_properties());
            self.record(Some("found"), true);
            self.finish();
            self.modal = FOUND.into();
        }

        /// Nothing of the search is left to come back: not saved, not armed, not on this screen.
        fn finish(&mut self) {
            if let Err(e) = store().clear_active_emergency() {
                self.save_failed(&e);
            }
            search_over();
            self.active = None;
        }

        /// Everything was deleted under the running search.
        pub(crate) fn forget(&mut self) {
            self.active = None;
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
            analytics::dial(&t!("common:emergencyNumber"), DialTarget::Emergency, "emergency");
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
                if matches!(result, TextResult::Unavailable | TextResult::Failed) {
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
                twinui::navigation::back();
            }
        }

        fn leave(&mut self) {
            // A second tap, on the way out.
            if self.modal != LEAVE {
                return;
            }
            analytics::event(Event::EmergencyLeave);
            self.modal.clear();
            twinui::navigation::back();
        }

        fn end(&mut self) {
            if self.modal != LEAVE {
                return;
            }
            Analytics::track(Event::EmergencyCancelled, self.ended_properties());
            self.modal.clear();
            self.record(None, true);
            self.finish();
            twinui::navigation::back();
        }

        fn expired(&self) -> bool {
            self.seconds_left <= 0
        }

        fn timer_label(&self) -> String {
            if self.expired() {
                t!("emergency:timer.labelExpired")
            } else {
                t!("emergency:timer.labelActive")
            }
        }

        fn timer(&self) -> String {
            emergency::format_countdown(i64::from(self.seconds_left.max(0)))
        }

        fn timer_hint(&self) -> String {
            if self.expired() {
                t!("emergency:timer.hintExpired")
            } else {
                t!("emergency:timer.hintActive")
            }
        }

        fn steps_done(&self) -> usize {
            self.steps.iter().filter(|s| s.checked).count()
        }

        fn progress(&self) -> f64 {
            if self.steps.is_empty() { 0.0 } else { self.steps_done() as f64 / self.steps.len() as f64 }
        }

        fn direction(&self) -> Option<String> {
            emergency::direction_hint(&translator("emergency"), self.dominant_hand.as_deref())
        }

        fn tips(&self) -> String {
            match &self.techniques {
                Some(t) => format!("{}\n• {t}", t!("emergency:tips.body")),
                None => t!("emergency:tips.body"),
            }
        }

        fn catch_up_title(&self) -> String {
            if self.modal == CATCH_UP_EXPIRED { t!("emergency:alerts.expired.title") } else { t!("emergency:alerts.warning.title") }
        }

        fn catch_up_body(&self) -> String {
            if self.modal == CATCH_UP_EXPIRED { t!("emergency:alerts.expired.body") } else { t!("emergency:alerts.warning.body") }
        }

        fn info_title(&self) -> String {
            if self.modal == NO_CONTACTS { t!("emergency:modal.noContacts.title") } else { t!("emergency:modal.smsError.title") }
        }

        fn info_message(&self) -> String {
            if self.modal == NO_CONTACTS { t!("emergency:modal.noContacts.message") } else { t!("emergency:modal.smsError.message") }
        }
    }

    // A dialog (nijii's modal): heading and message over what it's given (its buttons); `top`
    // above the heading.
    component Dialog(shown, heading, message, top?) {
        Modal(look: dialog, shown: shown, on_dismiss: dismiss) {
            Card(look: dialog_card) {
                top
                Text(heading, look: dialog_title)
                Text(message, look: dialog_message)
                children
            }
        }
    }

    // A modal's full-width button.
    component ModalButton(words, tag, tone, tap) {
        Row(look: [card, dialog_button], gap: 0, justify: center, action: tap, id: tag, background: tone) {
            Text(words, style: body_bold, color: on_primary)
        }
    }

    view(on_enter: entered, on_start: shown, on_stop: left, every_second: tick, on_back: ask_to_leave) {
        Column(background: background, id: "emergency-screen") {
            // ScreenHeader with the warning icon before the title.
            Box(align: center, fill: true, margin: md) {
                Row(gap: xs, justify: center) {
                    Icon("exclamationmark.triangle.fill", size: 18, color: error, decorative: true)
                    Text(t("emergency:screenTitle"), style: title, color: text, lines: 1, id: "emergency-title")
                }
                Row(gap: 0, fill: true) {
                    Row(gap: 0, padding_end: 22, action: ask_to_leave, id: "emergency-back") {
                        Icon("chevron.left", size: 22, color: tint, label: t("common:back"))
                    }
                    Spacer()
                }
            }
            Scroll(gap: lg, padding: lg, background: background, padding_bottom: xxxl) {
                // The timer card: red when time's up.
                Card(look: timer, background: if expired { error } else { timer }) {
                    Text(timer_label, style: caption, weight: semibold, tracking: 1, upper: true, color: on_primary_75,
                         id: "emergency-timer-label")
                    Text(timer, style: countdown, color: on_primary, id: "emergency-timer")
                    Text(timer_hint, color: on_primary_90, align: center, margin_bottom: md)
                    Progress(progress, height: 6, radius: 3, color: on_primary, track: on_primary_25)
                    Text(t("emergency:timer.stepsProgress", checked: self.steps_done(), total: steps.len()), style: caption, color: on_primary_90, align: center, id: "emergency-progress")
                }
                if self.direction().is_some() {
                    Card(look: direction) {
                        Text(self.direction(), look: direction_text)
                    }
                }
                if show_wearing {
                    Card(look: panel) {
                        Text(t("emergency:wearing.label"), style: body_bold, color: text)
                        Text(t("emergency:wearing.hint"), style: caption, color: text_secondary)
                        TextField(wearing, placeholder: t("emergency:wearing.placeholder"),
                                  id: "emergency-wearing-input", background: surface_variant, border: input_border,
                                  padding_x: 13, lines: 3, height: 64, capitalize: sentences, on_change: wearing_changed)
                        Row(gap: 0) {
                            Spacer()
                            Text(t("emergency:wearing.dismiss"), style: caption, color: text_secondary,
                                 action: dismiss_wearing, id: "emergency-wearing-dismiss", padding_y: xs)
                        }
                    }
                }
                // The actions.
                Column(gap: sm) {
                    Row(look: [card, big_action], gap: sm, justify: center, action: found, id: "emergency-found",
                        background: success) {
                        Icon("checkmark.circle.fill", size: 22, color: on_primary, decorative: true)
                        Text(t("emergency:actions.foundSafe"), style: action, color: on_primary)
                    }
                    // Outlined until time's up, then filled (big_action's shadow and padding).
                    Text(t("emergency:actions.call911"), look: card, style: action,
                         color: if expired { on_primary } else { error }, action: call, id: "emergency-call-911",
                         background: if expired { error } else { clear }, border: error,
                         border_width: if expired { 1 } else { 2 }, shadow: if expired { 2 } else { 0 }, padding_x: xl,
                         padding_y: if expired { lg } else { 18 }, align: center)
                    Row(gap: sm) {
                        Row(look: [card, tile], gap: 0, justify: center, action: readout, id: "emergency-readout") {
                            Text(t("emergency:actions.infoSheet"), style: body_bold, color: text)
                        }
                        Row(look: [card, tile], gap: 0, justify: center, action: alert_circle, id: "emergency-alert-contacts") {
                            Text(t("emergency:actions.alertCircle"), style: body_bold, color: text)
                        }
                    }
                }
                // The search protocol.
                Column(gap: sm) {
                    Row(gap: 0) {
                        Text(t("emergency:checklist.title"), style: title, color: text, fill: true)
                        Text(format!("{}/{}", self.steps_done(), steps.len()), style: body_bold, color: text_secondary)
                    }
                    for step, index in steps {
                        if step.checked {
                            Row(look: [card, tile, step_done], gap: md, align: top, action: toggle(index),
                                id: format!("emergency-step-{}", step.id), opacity: 0.75) {
                                Icon("checkmark", look: [card, badge], size: 14, color: on_primary, decorative: true,
                                     background: accent)
                                Column(gap: xs, fill: true) {
                                    Text(step.title, style: body_bold, color: text_secondary, strike: true)
                                    Text(step.description, style: step_text, color: text_secondary)
                                }
                            }
                        } else {
                            // Urgent: a red border, a red number and a PRIORITY badge.
                            Row(look: [card, tile], gap: md, align: top, action: toggle(index),
                                id: format!("emergency-step-{}", step.id),
                                border: if step.urgent { error } else { border },
                                border_width: if step.urgent { 2 } else { 1 },
                                padding: if step.urgent { 14 } else { 13 }) {
                                Text(step.number, look: [card, badge], style: caption, weight: bold,
                                     color: if step.urgent { error } else { step_number },
                                     background: if step.urgent { urgent_wash } else { step_number_bg },
                                     border: if step.urgent { error } else { step_number_bg },
                                     border_width: if step.urgent { 1.5 } else { 1 })
                                Column(gap: xs, fill: true) {
                                    if step.urgent {
                                        Row(gap: sm) {
                                            Text(step.title, style: body_bold, color: text, fill: true)
                                            Text(t("emergency:checklist.priority"), style: small, weight: bold,
                                                 tracking: 0.5, color: on_primary, radius: radius_sm,
                                                 background: error, padding_x: sm, padding_y: xxs)
                                        }
                                    } else {
                                        Text(step.title, style: body_bold, color: text)
                                    }
                                    Text(step.description, style: step_text, color: text_secondary)
                                    if !step.hint.is_empty() {
                                        Text(step.hint, style: caption, italic: true, color: accent)
                                    }
                                    // "Check familiar places" with saved places: lists them.
                                    if step.id == "familiar_places" && !places.is_empty() {
                                        Divider(color: border, margin_top: sm)
                                        Text(t("emergency:checklist.savedPlaces"), style: small, weight: semibold,
                                             tracking: 0.4, upper: true, color: text_secondary)
                                        Text(step.places, style: caption, color: accent, lines: 2)
                                    }
                                }
                            }
                        }
                    }
                }
                // When you find them.
                Card(look: [panel, tips]) {
                    Text(t("emergency:tips.title"), style: body_bold, color: tips_title)
                    Text(tips, style: tips, color: tips_text, lines: 5)
                }
            }
            Dialog(shown: modal == FOUND, heading: t("emergency:modal.found.title"), message: t("emergency:modal.found.message")) {
                top {
                    Icon("checkmark.circle.fill", look: [card, found], size: 40, color: success, decorative: true)
                }
                ModalButton(words: t("common:ok"), tag: "emergency-modal-found-ok", tone: success, tap: dismiss)
            }
            Dialog(shown: modal == LEAVE, heading: t("emergency:modal.leave.title"), message: t("emergency:modal.leave.message")) {
                Row(gap: md, fill: true) {
                    Row(look: [card, dialog_button], gap: 0, justify: center, action: dismiss, id: "emergency-modal-leave-stay",
                        background: clear, border: border) {
                        Text(t("emergency:modal.leave.stay"), style: body_bold, color: text)
                    }
                    Row(look: [card, dialog_button], gap: 0, justify: center, action: leave, id: "emergency-modal-leave-leave",
                        background: primary) {
                        Text(t("emergency:modal.leave.leave"), style: body_bold, color: on_primary)
                    }
                }
                Text(t("emergency:modal.leave.end"), style: body_bold, color: error, action: end,
                     id: "emergency-modal-leave-end", padding_y: md)
            }
            Dialog(shown: modal == CATCH_UP_WARNING || modal == CATCH_UP_EXPIRED, heading: self.catch_up_title(),
                   message: self.catch_up_body()) {
                ModalButton(words: t("common:ok"), tag: "emergency-modal-catchup-ok",
                            tone: if modal == CATCH_UP_EXPIRED { error } else { primary }, tap: dismiss)
            }
            Dialog(shown: modal == NO_CONTACTS || modal == SMS_ERROR, heading: info_title, message: info_message) {
                ModalButton(words: t("common:ok"), tag: "emergency-modal-info-ok", tone: primary, tap: dismiss)
            }
        }
    }
}

/// The search's countdown on the lock screen and in the shade, as a foreground service: with it
/// the process stays up, and the alerts' timer runs, while the phone sleeps. It ends when the
/// window does, wherever the app's clock says that is (the test seam moves it).
pub(crate) fn show_countdown(active: &ActiveEmergency) {
    let Some(started) = active.started_at_ms() else { return };
    let left_ms = started + SEARCH_WINDOW_SECONDS * 1000 - AppClock::now_ms();
    twinui_notifications::show_ongoing(twinui_notifications::Ongoing {
        channel: ONGOING_CHANNEL.into(),
        title: t!("emergency:screenTitle"),
        body: t!("emergency:timer.hintActive"),
        ends_at_ms: Some(twinui_notifications::now_ms() + left_ms),
        ended_title: t!("emergency:alerts.expired.title"),
        ended_body: t!("emergency:alerts.expired.body"),
    });
}

/// At launch, with a search the last process left running.
pub(crate) fn resume(active: &ActiveEmergency) {
    let now = AppClock::now_ms();
    if away().left(now).is_err() {
        if let Some(started) = active.started_at_ms() {
            crate::Notifier.schedule(alerts_to_schedule(started, now));
        }
    }
    show_countdown(active);
}

/// The search is over: nothing more goes off, and the countdown comes down.
pub(crate) fn search_over() {
    let _ = away().ended();
    twinui_notifications::hide_ongoing();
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
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex, MutexGuard, OnceLock};

    use nijii_core::emergency_away::AlertScheduler as _;
    use crate::home::{should_ask_for_exact_alarms, HomeModel};
    use twinui_links::{LinksPlatform, TextResult};
    use twinui_notifications::{Alert, Channel, NotificationsPlatform, Ongoing};

    /// What the app asked the phone for.
    struct Phone {
        alerts: Mutex<Vec<Alert>>,
        ongoing: Mutex<Option<Ongoing>>,
        /// Calls to cancel_all, which takes down what went off too.
        cleared: AtomicUsize,
        /// Whether a dialer takes a call: an iPad's doesn't.
        dials: AtomicBool,
        text: Mutex<TextResult>,
        /// Whether notifications are allowed.
        notifications: AtomicBool,
        /// What exact_alarms answers: Android's setting, or none on iOS.
        exact: Mutex<Option<bool>>,
        /// Times the system's exact-alarm page opened.
        exact_pages: AtomicUsize,
    }

    impl LinksPlatform for Phone {
        fn open_url(&self, id: u64, _url: String) {
            twinui_links::links_open_finished(id, self.dials.load(Ordering::SeqCst));
        }
        fn compose_text(&self, _: Vec<String>, _: String) {
            twinui_links::links_text_finished(*self.text.lock().unwrap());
        }
    }

    impl NotificationsPlatform for Phone {
        fn enabled(&self) -> bool {
            self.notifications.load(Ordering::SeqCst)
        }
        fn exact_alarms(&self) -> Option<bool> {
            *self.exact.lock().unwrap()
        }
        fn open_exact_alarm_settings(&self) -> bool {
            let opens = *self.exact.lock().unwrap() == Some(false);
            self.exact_pages.fetch_add(opens as usize, Ordering::SeqCst);
            opens
        }
        fn request_permission(&self) {}
        fn create_channel(&self, _: Channel) {}
        fn schedule(&self, alert: Alert) {
            let mut alerts = self.alerts.lock().unwrap();
            alerts.retain(|a| a.id != alert.id);
            alerts.push(alert);
        }
        fn cancel(&self, id: u32) {
            self.alerts.lock().unwrap().retain(|a| a.id != id);
        }
        fn cancel_all(&self) {
            self.alerts.lock().unwrap().clear();
            self.cleared.fetch_add(1, Ordering::SeqCst);
        }
        fn show_ongoing(&self, ongoing: Ongoing) -> bool {
            *self.ongoing.lock().unwrap() = Some(ongoing);
            true
        }
        fn hide_ongoing(&self) {
            *self.ongoing.lock().unwrap() = None;
        }
    }

    /// One app in the process, so one test at a time: the app started, no search running, and a
    /// clock frozen at the same moment.
    struct App {
        phone: Arc<Phone>,
        _serial: MutexGuard<'static, ()>,
    }

    fn app() -> App {
        static SERIAL: Mutex<()> = Mutex::new(());
        static PHONE: OnceLock<Arc<Phone>> = OnceLock::new();
        let serial = SERIAL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        let phone = PHONE
            .get_or_init(|| {
                let dir = std::env::temp_dir().join(format!("nijii-countdown-{}", std::process::id()));
                twinui::platform::platform_started(dir.to_string_lossy().into(), "en-US".into(), false, 0, true);
                let phone = Arc::new(Phone {
                    alerts: Mutex::default(),
                    ongoing: Mutex::default(),
                    cleared: AtomicUsize::new(0),
                    dials: AtomicBool::new(true),
                    text: Mutex::new(TextResult::HandedOff),
                    notifications: AtomicBool::new(true),
                    exact: Mutex::new(Some(true)),
                    exact_pages: AtomicUsize::new(0),
                });
                twinui_notifications::install_notifications_platform(phone.clone());
                twinui_links::install_links_platform(phone.clone());
                crate::start();
                phone
            })
            .clone();
        AppClock::set_test_seams(true);
        AppClock::handle_link("backtosafety://debug/clock?at=2026-11-02T17:00:00Z");
        let _ = store().clear_active_emergency();
        let _ = away().ended();
        EmergencyModel::shared().update(|m| m.active = None);
        twinui::navigation::reset(crate::home::Home::ROUTE);
        phone.alerts.lock().unwrap().clear();
        *phone.ongoing.lock().unwrap() = None;
        phone.dials.store(true, Ordering::SeqCst);
        phone.notifications.store(true, Ordering::SeqCst);
        *phone.exact.lock().unwrap() = Some(true);
        phone.exact_pages.store(0, Ordering::SeqCst);
        App { phone, _serial: serial }
    }

    /// TwinLifecycle's order on the screen: enter, start, then a tick each second.
    fn open_search() -> Arc<EmergencyModel> {
        let model = EmergencyModel::shared();
        model.update(|m| m.entered());
        model.update(|m| m.shown());
        model.update(|m| m.tick());
        model
    }

    /// Onboarded, with no answer yet: what Home's dialog about exact alarms needs from the store.
    fn onboarded_and_unasked() {
        store().clear_all_data().unwrap();
        for step in nijii_core::Store::ONBOARDING_STEPS {
            store().complete_step(step).unwrap();
        }
    }

    /// Home asks about exact alarms only when it has something to say and nothing's in the way.
    #[test]
    fn home_asks_about_exact_alarms_only_when_it_helps() {
        let app = app();
        store().clear_all_data().unwrap();
        *app.phone.exact.lock().unwrap() = Some(false);
        assert!(!should_ask_for_exact_alarms(true), "over onboarding");

        onboarded_and_unasked();
        assert!(should_ask_for_exact_alarms(true));
        assert!(!should_ask_for_exact_alarms(false), "on the first Home of the process");
        *app.phone.exact.lock().unwrap() = Some(true);
        assert!(!should_ask_for_exact_alarms(true), "they're allowed");
        *app.phone.exact.lock().unwrap() = None;
        assert!(!should_ask_for_exact_alarms(true), "iOS has no such setting");
        *app.phone.exact.lock().unwrap() = Some(false);
        app.phone.notifications.store(false, Ordering::SeqCst);
        assert!(!should_ask_for_exact_alarms(true), "notifications aren't allowed yet");
        app.phone.notifications.store(true, Ordering::SeqCst);

        open_search();
        assert!(store().active_emergency().unwrap().is_some());
        assert!(!should_ask_for_exact_alarms(true), "during a search");
    }

    /// Not on the Home that opening the app shows, resumed or not: only once Home is back from
    /// another screen.
    #[test]
    fn home_asks_about_exact_alarms_only_back_from_another_screen() {
        let _app = app();
        let home = HomeModel::new();
        let back = || home.with_state(|m| m.back_on_home());
        home.appeared();
        assert!(!back(), "the first Home of the process");
        home.check_exact_alarms();
        assert!(!back(), "resumed");
        home.appeared();
        assert!(back(), "back from another screen");
        home.check_exact_alarms();
        assert!(back(), "and resumed there");
    }

    /// Either answer ends it: it's stored, so it doesn't come back after a restart.
    #[test]
    fn home_asks_about_exact_alarms_once() {
        let app = app();
        *app.phone.exact.lock().unwrap() = Some(false);
        let home = HomeModel::shared();

        onboarded_and_unasked();
        home.allow_exact_alarms();
        assert_eq!(app.phone.exact_pages.load(Ordering::SeqCst), 1);
        assert!(!should_ask_for_exact_alarms(true));

        onboarded_and_unasked();
        home.exact_alarms_answered();
        assert_eq!(app.phone.exact_pages.load(Ordering::SeqCst), 1, "not now opens nothing");
        assert!(!should_ask_for_exact_alarms(true));
    }

    /// With exact alarms off, as they start from Android 14, a search starts and its countdown and
    /// alerts go out all the same, and nothing opens the system's page over it.
    #[test]
    fn a_search_never_waits_on_exact_alarms() {
        let app = app();
        *app.phone.exact.lock().unwrap() = Some(false);

        let model = open_search();
        assert!(model.with_state(|m| m.active.is_some()), "the search started");
        assert!(app.phone.ongoing.lock().unwrap().is_some(), "with its countdown");
        model.update(|m| m.left());
        assert_eq!(app.phone.alerts.lock().unwrap().len(), 2, "both alerts are set, on time or late");
        assert_eq!(app.phone.exact_pages.load(Ordering::SeqCst), 0);
    }

    /// A resume alone (the shade pulled down, a link opened) calls none of the screen's hooks,
    /// so the next tick still alerts on a mark passed meanwhile, as nijii's countdown does
    /// across ON_PAUSE/ON_RESUME. Stopped and started again, the countdown is re-read and what
    /// came due is EmergencyAway's catch-up, not an in-app alert.
    #[test]
    fn a_mark_passed_while_paused_alerts_once() {
        let _app = app();
        static ALERTS: AtomicUsize = AtomicUsize::new(0);
        nijii_core::analytics::Analytics::set_sink(|name, _| {
            if name == "countdown_alert" {
                ALERTS.fetch_add(1, Ordering::SeqCst);
            }
        });

        let model = open_search();
        // The link pauses and resumes the activity: no hook runs, only the next tick.
        AppClock::handle_link("backtosafety://debug/clock?advance=610");
        model.update(|m| m.tick());
        assert_eq!(ALERTS.load(Ordering::SeqCst), 1, "the 5-minute warning");

        // Stopped (the app in the background) and started again.
        model.update(|m| m.left());
        AppClock::handle_link("backtosafety://debug/clock?advance=60");
        model.update(|m| m.shown());
        model.update(|m| m.tick());
        assert_eq!(ALERTS.load(Ordering::SeqCst), 1, "no in-app alert for time spent away");
        nijii_core::analytics::Analytics::clear_sink();
    }

    /// The process died with the search on the screen (a panic aborts by design), or the phone
    /// restarted: nothing was armed, as only leaving the screen arms. A new process has to.
    #[test]
    fn a_new_process_arms_a_running_search() {
        let app = app();
        open_search();
        assert!(app.phone.alerts.lock().unwrap().is_empty(), "on the screen, the screen alerts");

        crate::start();

        let alerts = app.phone.alerts.lock().unwrap().clone();
        assert_eq!(alerts.len(), 2, "the warning and time's up: {alerts:?}");
        assert!(app.phone.ongoing.lock().unwrap().is_some(), "the countdown is back on the lock screen");
    }

    /// A launch re-arms by replacing, not cancelling: "time to call 911" may be in the shade
    /// already, and iOS's cancel_all finishes after what's scheduled next, so it could take that.
    #[test]
    fn arming_again_replaces_and_clears_nothing() {
        let app = app();
        let model = open_search();
        model.update(|m| m.left());
        let cleared = app.phone.cleared.load(Ordering::SeqCst);
        crate::start();
        crate::start();
        assert_eq!(app.phone.alerts.lock().unwrap().len(), 2);
        assert_eq!(app.phone.cleared.load(Ordering::SeqCst), cleared);
    }

    /// With the search on, the ongoing countdown holds the process in Doze: without it the
    /// alerts' timer stops with the phone locked.
    #[test]
    fn the_ongoing_countdown_runs_with_the_search() {
        let app = app();
        let model = open_search();
        let ongoing = app.phone.ongoing.lock().unwrap().clone().expect("started with the search");
        let left = ongoing.ends_at_ms.unwrap() - twinui_notifications::now_ms();
        assert!((14 * 60_000..=15 * 60_000 + 1000).contains(&left), "{left} ms left");

        // Back again: still the same search, still the same end.
        model.update(|m| m.left());
        model.update(|m| m.entered());
        assert!(app.phone.ongoing.lock().unwrap().is_some());

        model.update(|m| m.ask_to_leave());
        model.update(|m| m.end());
        assert!(app.phone.ongoing.lock().unwrap().is_none(), "gone with the search");
    }

    /// A save that failed leaves EmergencyAway nothing to arm: the alerts still go out, from
    /// what the screen holds.
    #[test]
    fn leaving_a_search_the_store_never_saved_still_arms() {
        let app = app();
        let model = open_search();
        // What a failed save leaves: the search on the screen, not in the store.
        store().clear_active_emergency().unwrap();
        model.update(|m| m.left());
        assert_eq!(app.phone.alerts.lock().unwrap().len(), 2);
        assert!(store().active_emergency().unwrap().is_some(), "saved on the second try");
    }

    #[test]
    fn found_stops_the_countdown() {
        let app = app();
        static ALERTS: AtomicUsize = AtomicUsize::new(0);
        nijii_core::analytics::Analytics::set_sink(|name, _| {
            if name == "countdown_alert" {
                ALERTS.fetch_add(1, Ordering::SeqCst);
            }
        });
        let model = open_search();
        let shown = model.with_state(|m| m.seconds_left);
        model.update(|m| m.found());
        assert!(store().active_emergency().unwrap().is_none());

        // The found dialog stays up across the 5-minute mark.
        AppClock::handle_link("backtosafety://debug/clock?advance=610");
        model.update(|m| m.tick());
        assert_eq!(ALERTS.load(Ordering::SeqCst), 0, "no alert for a search that's over");
        assert_eq!(model.with_state(|m| m.seconds_left), shown, "the countdown stays where it stopped");
        assert!(app.phone.alerts.lock().unwrap().is_empty());
        nijii_core::analytics::Analytics::clear_sink();
    }

    /// The old screen keeps taking taps while AnimatedContent slides it out.
    #[test]
    fn a_tap_on_the_way_out_doesnt_bring_the_search_back() {
        let _app = app();
        let model = open_search();
        model.update(|m| m.found());
        model.update(|m| m.toggle(0));
        assert!(store().active_emergency().unwrap().is_none(), "a checklist tap's save");
        model.update(|m| m.wearing_changed());
        assert!(store().active_emergency().unwrap().is_none(), "typing's save");
        model.update(|m| m.left());
        assert!(store().active_emergency().unwrap().is_none(), "leaving's save");

        let model = open_search();
        model.update(|m| m.ask_to_leave());
        model.update(|m| m.end());
        model.update(|m| m.toggle(0));
        assert!(store().active_emergency().unwrap().is_none(), "after ending, too");
    }

    #[test]
    fn a_second_tap_on_found_does_nothing() {
        let _app = app();
        static ENDED: AtomicUsize = AtomicUsize::new(0);
        nijii_core::analytics::Analytics::set_sink(|name, _| {
            if name == "emergency_completed" {
                ENDED.fetch_add(1, Ordering::SeqCst);
            }
        });
        let model = open_search();
        model.update(|m| m.found());
        model.update(|m| m.found());
        assert_eq!(ENDED.load(Ordering::SeqCst), 1);
        nijii_core::analytics::Analytics::clear_sink();
    }

    /// Deleting everything mid-search: a "call 911" alert for a person who's been deleted.
    #[test]
    fn deleting_everything_ends_the_search() {
        let app = app();
        let model = open_search();
        model.update(|m| m.left());
        assert_eq!(app.phone.alerts.lock().unwrap().len(), 2);

        crate::settings::SettingsModel::shared().update(|s| s.delete_everything());

        assert!(app.phone.alerts.lock().unwrap().is_empty(), "no alert fires after deletion");
        assert!(app.phone.ongoing.lock().unwrap().is_none());
    }

    /// The 911 fallback hangs on the phone's answer, which an iPad gives only after trying.
    #[test]
    fn a_phone_that_cant_dial_says_so() {
        let app = app();
        static FAILED: AtomicUsize = AtomicUsize::new(0);
        nijii_core::analytics::Analytics::set_sink(|name, _| {
            if name == "dial_failed" {
                FAILED.fetch_add(1, Ordering::SeqCst);
            }
        });
        let model = open_search();
        model.update(|m| m.call());
        twinui::task::settle();
        assert_eq!(FAILED.load(Ordering::SeqCst), 0);
        app.phone.dials.store(false, Ordering::SeqCst);
        model.update(|m| m.call());
        twinui::task::settle();
        assert_eq!(FAILED.load(Ordering::SeqCst), 1);
        nijii_core::analytics::Analytics::clear_sink();
    }

    /// iOS's sheet can say a text failed, and the caregiver thinks the circle knows.
    #[test]
    fn a_text_that_failed_says_so() {
        let app = app();
        store().add_contact(nijii_core::store::ContactEntity { name: "Ana".into(), phone: "+15550100".into(), ..Default::default() }, None).unwrap();
        let model = open_search();
        for (result, shown) in [(TextResult::Failed, SMS_ERROR), (TextResult::Unavailable, SMS_ERROR), (TextResult::HandedOff, ""), (TextResult::Cancelled, ""), (TextResult::Sent, "")] {
            *app.phone.text.lock().unwrap() = result;
            model.update(|m| m.modal.clear());
            model.update(|m| m.alert_circle());
            twinui::task::settle();
            assert_eq!(model.with_state(|m| m.modal.clone()), shown, "{result:?}");
        }
    }

    /// A tapped alert goes to the search, if it's still running (nijii's App.kt).
    #[test]
    fn a_tapped_alert_opens_the_search() {
        let _app = app();
        twinui_notifications::notification_opened(2);
        twinui::task::settle();
        assert_eq!(twinui::navigation::current().as_deref(), Some(crate::home::Home::ROUTE), "no search to open");
        open_search();
        twinui_notifications::notification_opened(2);
        twinui::task::settle();
        assert_eq!(twinui::navigation::current().as_deref(), Some(Emergency::ROUTE));
    }

    /// EmergencyAway leans on nothing here but its scheduler: alerts keep their distance from
    /// now, on the phone's clock, whatever the app's says.
    #[test]
    fn alerts_keep_their_distance_on_the_phones_clock() {
        let app = app();
        let started = AppClock::now_ms();
        crate::Notifier.schedule(nijii_core::alerts::alerts_to_schedule(started, started));
        let alerts = app.phone.alerts.lock().unwrap().clone();
        let left = alerts.last().unwrap().at_ms - twinui_notifications::now_ms();
        assert!((14 * 60_000..=15 * 60_000 + 1000).contains(&left), "{left} ms left");
    }
}
