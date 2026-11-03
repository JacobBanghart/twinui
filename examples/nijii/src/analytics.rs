//! nijii's analytics (utils/analytics.ts, MainActivity.setUpAnalytics): nijii-core reports
//! events through its `Analytics`, and here they go to PostHog (twinui-posthog) with the options
//! nijii's apps use. The key comes from POSTHOG_KEY when the library is built; without one
//! (dev and test builds) nothing is sent.

use nijii_core::alerts::{dial_failed_properties, save_failed_properties, DialTarget};
use nijii_core::analytics::{Analytics, AnalyticsEvent, SCREEN};
use nijii_core::store::StoreError;
use serde_json::{Map, Value};
use std::sync::{Arc, Mutex};

pub(crate) use nijii_core::analytics::AnalyticsEvent as Event;

/// At launch, before the store reports anything (data_migrated): PostHog, and nijii-core's sink.
pub(crate) fn start() {
    let host = option_env!("POSTHOG_HOST").filter(|h| !h.is_empty()).unwrap_or("https://us.i.posthog.com");
    twinui_posthog::setup(twinui_posthog::Config {
        key: option_env!("POSTHOG_KEY").unwrap_or("").into(),
        host: host.into(),
        session_replay: true,
        error_tracking: true,
    });
    Analytics::set_sink(|name, properties| {
        // Debuggable builds write each event to logcat too, for checking without a PostHog project.
        if twinui::platform::debuggable() {
            log::info!("analytics {name} {}", Value::Object(properties.clone()));
        }
        if name == SCREEN {
            let mut properties = properties.clone();
            let path = properties.remove("$screen_name").and_then(|p| p.as_str().map(str::to_owned)).unwrap_or_default();
            twinui_posthog::screen(&path, &properties);
        } else {
            twinui_posthog::capture(name, properties);
        }
    });
    // app/_layout.tsx reports each screen as its route path, on every navigation.
    let views = Arc::new(ScreenViews(Mutex::new(None)));
    twinui::navigation::navigation_observe(views.clone());
    // The screen already showing, if the stack started first.
    twinui::navigation::NavigationObserver::changed(&*views, twinui::navigation::stack());
}

/// The device is the analytics identity (as on iOS).
pub(crate) fn identify(device_id: &str) {
    twinui_posthog::identify(device_id);
}

/// An event with properties: `track(Event::ContactSaved, json!({ "is_edit": true }))`.
pub(crate) fn track(event: AnalyticsEvent, properties: Value) {
    Analytics::track(event, properties.as_object().cloned().unwrap_or_default());
}

pub(crate) fn event(event: AnalyticsEvent) {
    Analytics::track_bare(event);
}

/// screen_viewed, the explicit one some taps report (with where it came from).
pub(crate) fn screen_viewed(screen: &str, source: &str) {
    track(Event::ScreenViewed, serde_json::json!({ "screen": screen, "source": source }));
}

/// A named screen view some screens report themselves ("home", "settings").
pub(crate) fn screen(path: &str, properties: Value) {
    Analytics::screen(path, properties.as_object().cloned().unwrap_or_default());
}

/// onboarding_step_completed / _skipped.
pub(crate) fn step(completed: bool, step: &str) {
    let event = if completed { Event::OnboardingStepCompleted } else { Event::OnboardingStepSkipped };
    track(event, serde_json::json!({ "step": step }));
}

/// save_failed: the screen, what it was doing, and the error's type (never its message).
pub(crate) fn save_failed(screen: &str, action: &str, error: &StoreError) {
    Analytics::track(Event::SaveFailed, save_failed_properties(screen, action, Some(error.type_name())));
}

/// dial_failed, when nothing on the phone could dial.
pub(crate) fn dial_failed(target: DialTarget, screen: &str) {
    Analytics::track(Event::DialFailed, dial_failed_properties(target, screen));
}

/// Failures.kt dial: the dialer with `number`; when nothing on the phone dials, dial_failed and
/// an alert saying so.
pub(crate) fn dial(number: &str, target: DialTarget, screen: &str) -> bool {
    let opened = twinui_links::dial(number);
    if !opened {
        dial_failed(target, screen);
        let formatted = nijii_core::phone::format_phone_number(number);
        twinui::dialog::alert(
            &crate::tr("common", "callUnavailable.title"),
            &crate::trv("common", "callUnavailable.message", &[("number", serde_json::json!(formatted))]),
            &crate::tr("common", "ok"),
        );
    }
    opened
}

/// The RN route path of each screen, as nijii reports screen views.
fn path(route: &str) -> Option<&'static str> {
    Some(match route {
        "Welcome" => "/onboarding",
        "Name" => "/onboarding/name",
        "Photo" => "/onboarding/photo",
        "Appearance" => "/onboarding/appearance",
        "Contact" => "/onboarding/contact",
        "Complete" => "/onboarding/complete",
        "Home" => "/",
        "Emergency" => "/emergency",
        "Readout" => "/readout",
        "Settings" => "/settings",
        "Contacts" => "/contacts",
        "Places" => "/destinations",
        "Profile" => "/profile",
        _ => return None,
    })
}

/// Reports the screen on top each time it changes.
struct ScreenViews(Mutex<Option<String>>);

impl twinui::navigation::NavigationObserver for ScreenViews {
    fn changed(&self, stack: Vec<String>) {
        let top = stack.last().cloned();
        let mut last = self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if *last == top {
            return;
        }
        last.clone_from(&top);
        drop(last);
        if let Some(path) = top.as_deref().and_then(path) {
            Analytics::screen(path, Map::new());
        }
        // What screens report as they open: Home's and Settings' named views
        // (HomeScreen.kt, SettingsScreen.kt), each onboarding step's view (TrackStepViewed).
        let step = match top.as_deref() {
            Some("Home") => return Analytics::screen("home", Map::new()),
            Some("Settings") => return Analytics::screen("settings", Map::new()),
            Some("Welcome") => "welcome",
            Some("Name") => "profile_name",
            Some("Photo") => "profile_photo",
            Some("Appearance") => "profile_appearance",
            Some("Contact") => "emergency_contact",
            Some("Complete") => "complete",
            _ => return,
        };
        track(Event::OnboardingStepViewed, serde_json::json!({ "step": step }));
    }
}
