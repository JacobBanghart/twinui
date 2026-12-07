//! Product analytics through PostHog's own Android and iOS SDKs (their batching, offline queue,
//! app lifecycle events, session replay and crash reports), driven from Rust. Nothing is sent
//! until [`setup`] runs with a project key, so builds without one send nothing.
//!
//! ```ignore
//! twinui_posthog::setup(Config { key: option_env!("POSTHOG_KEY").unwrap_or("").into(), ..Config::default() });
//! twinui_posthog::identify(&device_id);
//! twinui_posthog::capture("note_saved", &json!({ "folder": "inbox" }));
//! twinui_posthog::screen("/notes", &json!({}));
//! ```

use serde_json::{Map, Value};
use std::sync::{Arc, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// How the SDK runs. Screens aren't captured by the SDK itself: the app reports them ([`screen`]).
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Config {
    /// The project's API key; empty sends nothing.
    pub key: String,
    pub host: String,
    /// Session replay, with every text input and image masked.
    pub session_replay: bool,
    /// Crashes and uncaught exceptions as `$exception` events.
    pub error_tracking: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config { key: String::new(), host: "https://us.i.posthog.com".into(), session_replay: false, error_tracking: true }
    }
}

/// The native side: twinui-posthog's Kotlin and Swift implement it over the SDKs. Properties
/// travel as a JSON object.
#[uniffi::export(with_foreign)]
pub trait PostHogPlatform: Send + Sync {
    fn setup(&self, config: Config);
    fn capture(&self, event: String, properties_json: String);
    fn screen(&self, name: String, properties_json: String);
    fn identify(&self, distinct_id: String);
    /// Sends what's queued now.
    fn flush(&self);
    /// Forgets the identity and the stored properties; a new anonymous id follows.
    fn reset(&self);
}

static PLATFORM: RwLock<Option<Arc<dyn PostHogPlatform>>> = RwLock::new(None);
static ON: RwLock<bool> = RwLock::new(false);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_posthog_platform(platform: Arc<dyn PostHogPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

fn platform() -> Option<Arc<dyn PostHogPlatform>> {
    if !*ON.read().unwrap_or_else(PoisonError::into_inner) {
        return None;
    }
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Starts the SDK; without a key it stays off and every call below does nothing.
pub fn setup(config: Config) {
    if config.key.is_empty() {
        return;
    }
    let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
    match platform {
        Some(platform) => {
            *ON.write().unwrap_or_else(PoisonError::into_inner) = true;
            platform.setup(config);
        }
        None => log::warn!("twinui-posthog: no platform installed"),
    }
}

/// An event; null properties are left out (as PostHog's calls drop them).
pub fn capture(event: &str, properties: &Map<String, Value>) {
    if let Some(platform) = platform() {
        platform.capture(event.to_owned(), json(properties));
    }
}

/// A screen view, by name (a route path, say).
pub fn screen(name: &str, properties: &Map<String, Value>) {
    if let Some(platform) = platform() {
        platform.screen(name.to_owned(), json(properties));
    }
}

/// Ties what follows to `distinct_id` (a device or account ID).
pub fn identify(distinct_id: &str) {
    if let Some(platform) = platform() {
        platform.identify(distinct_id.to_owned());
    }
}

/// Sends the queued events now, rather than with the SDK's next batch: for an event that must
/// arrive even if the app ends right after (a crash may follow, or the user is leaving).
pub fn flush() {
    if let Some(platform) = platform() {
        platform.flush();
    }
}

/// Forgets who this is: the identity [`identify`] set, the SDK's anonymous id and its stored
/// properties, so what follows can't be tied to what came before (when an account is deleted).
pub fn reset() {
    if let Some(platform) = platform() {
        platform.reset();
    }
}

fn json(properties: &Map<String, Value>) -> String {
    let kept: Map<String, Value> = properties.iter().filter(|(_, v)| !v.is_null()).map(|(k, v)| (k.clone(), v.clone())).collect();
    Value::Object(kept).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Recorder(Mutex<Vec<String>>);

    impl PostHogPlatform for Recorder {
        fn setup(&self, config: Config) {
            self.0.lock().unwrap().push(format!("setup {}", config.key));
        }
        fn capture(&self, event: String, properties_json: String) {
            self.0.lock().unwrap().push(format!("capture {event} {properties_json}"));
        }
        fn screen(&self, name: String, properties_json: String) {
            self.0.lock().unwrap().push(format!("screen {name} {properties_json}"));
        }
        fn identify(&self, distinct_id: String) {
            self.0.lock().unwrap().push(format!("identify {distinct_id}"));
        }
        fn flush(&self) {
            self.0.lock().unwrap().push("flush".into());
        }
        fn reset(&self) {
            self.0.lock().unwrap().push("reset".into());
        }
    }


    #[test]
    fn off_without_a_key_then_events_with_nulls_dropped() {
        let recorder = Arc::new(Recorder::default());
        install_posthog_platform(recorder.clone());
        capture("early", &Map::new());
        setup(Config::default());
        capture("still_off", &Map::new());
        setup(Config { key: "phc_test".into(), ..Config::default() });
        let mut properties = Map::new();
        properties.insert("folder".into(), Value::from("inbox"));
        properties.insert("gone".into(), Value::Null);
        capture("note_saved", &properties);
        screen("/notes", &Map::new());
        identify("device-1");
        flush();
        reset();
        assert_eq!(
            *recorder.0.lock().unwrap(),
            ["setup phc_test", "capture note_saved {\"folder\":\"inbox\"}", "screen /notes {}", "identify device-1", "flush", "reset"]
        );
    }
}
