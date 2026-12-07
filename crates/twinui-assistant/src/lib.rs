//! Be the phone's digital assistant from Rust. Once the user picks the app as the assistant
//! (Settings › Apps › Default apps › Digital assistant, [`open_settings`]), the assist gesture (a
//! long press of power, a corner swipe, `KEYCODE_ASSIST`) opens a session: a card at the bottom of
//! the screen with a line of status text, over whatever app is open, which stays usable and
//! readable (twinui-accessibility still sees it). While the card shows the app counts as in front,
//! so it may use the microphone. Android only: an iOS app can't be the assistant, so there every
//! call answers false (or [`AssistantError::Unavailable`]).
//!
//! ```ignore
//! // twinui.toml:  [assistant]  status = "Listening…"
//! use twinui_assistant::{AssistantEvent, AssistantSource};
//!
//! #[uniffi::export]
//! pub fn start() {
//!     twinui_assistant::on_event(|event| match event {
//!         AssistantEvent::Shown { .. } => {
//!             twinui_assistant::set_status("Reading the chat…");
//!             // … then twinui_assistant::hide() when done
//!         }
//!         AssistantEvent::Hidden { .. } => { /* the user dismissed it: stop */ }
//!         AssistantEvent::Preparing { .. } => {}
//!     });
//! }
//! ```
//!
//! The same card also comes as an activity ([`show_fallback`]) for an app that isn't the
//! assistant: started from an accessibility-button press (twinui-accessibility's `on_button`),
//! it's on screen, so it may use the microphone too. Starting an activity from the background
//! needs the right to: Android gives it while the app's accessibility service is bound or while
//! it's the assistant.
//!
//! **Lifecycle.** The system binds the assistant service while the app holds the role, so the
//! process starts at boot; a session lasts until [`hide`], a tap outside the card's app (Home,
//! Back) or the screen going off. Nothing persists.

use std::sync::{Arc, Mutex, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// Which card is showing.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssistantSource {
    /// The assistant session, from the assist gesture (or [`show_session`]).
    Session,
    /// The fallback activity ([`show_fallback`]).
    Fallback,
}

#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AssistantEvent {
    /// The gesture came; the card isn't on screen yet (the session's `onPrepareShow`). The app may
    /// note what's on screen now, but the handler runs on the UI thread's next turn, so the card
    /// may be up by then.
    Preparing { source: AssistantSource },
    /// The card is on screen.
    Shown { source: AssistantSource },
    /// The card is gone: [`hide`], or the user left it (Home, Back, the screen off).
    Hidden { source: AssistantSource },
}

/// An activity to start from the session: another app's (a chat link) or this app's own.
#[derive(uniffi::Record, Clone, Debug, Default, PartialEq, Eq)]
pub struct AssistantIntent {
    /// `android.intent.action.VIEW` when None and there's a `uri`; MAIN otherwise.
    pub action: Option<String>,
    pub uri: Option<String>,
    pub package_name: Option<String>,
    /// A class in `package_name` (or in this app, when that's None).
    pub class_name: Option<String>,
}

impl AssistantIntent {
    /// Opens a link, in `package_name` when given.
    pub fn view(uri: &str, package_name: Option<&str>) -> Self {
        AssistantIntent { uri: Some(uri.into()), package_name: package_name.map(Into::into), ..Default::default() }
    }
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq)]
pub enum AssistantError {
    /// No such thing on this platform (iOS), or no platform installed.
    Unavailable,
    /// No app handles it.
    NotFound,
    /// Android refused the start (no right to start an activity from the background).
    Denied,
    Failed { message: String },
}

impl std::fmt::Display for AssistantError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AssistantError::Unavailable => f.write_str("no assistant on this platform"),
            AssistantError::NotFound => f.write_str("no app handles it"),
            AssistantError::Denied => f.write_str("Android refused to start it"),
            AssistantError::Failed { message } => write!(f, "failed: {message}"),
        }
    }
}

impl std::error::Error for AssistantError {}

/// The native side: twinui-assistant's Kotlin implements it and installs it at startup. Every
/// method returns at once.
#[uniffi::export(with_foreign)]
pub trait AssistantPlatform: Send + Sync {
    /// The app holds the assistant role.
    fn is_assistant(&self) -> bool;
    fn open_settings(&self) -> bool;
    /// Asks the system to show this app's session; false when the app isn't the assistant.
    fn show_session(&self) -> bool;
    fn show_fallback(&self) -> bool;
    fn set_status(&self, text: String);
    fn hide(&self);
    /// None when it started.
    fn start_activity(&self, intent: AssistantIntent) -> Option<AssistantError>;
}

static PLATFORM: RwLock<Option<Arc<dyn AssistantPlatform>>> = RwLock::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_assistant_platform(platform: Arc<dyn AssistantPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

fn platform() -> Option<Arc<dyn AssistantPlatform>> {
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Whether the user has picked this app as the phone's digital assistant.
pub fn is_assistant() -> bool {
    platform().is_some_and(|p| p.is_assistant())
}

/// Opens Settings at the default apps, where the user picks the assistant (Android doesn't let
/// an app ask for that role); false if nothing opened. Say why first. Read [`is_assistant`] again
/// when the app comes back.
pub fn open_settings() -> bool {
    platform().is_some_and(|p| p.open_settings())
}

/// Shows the session as the assist gesture would; false when the app isn't the assistant.
pub fn show_session() -> bool {
    platform().is_some_and(|p| p.show_session())
}

/// Shows the fallback card (an activity); false if Android wouldn't start it.
pub fn show_fallback() -> bool {
    platform().is_some_and(|p| p.show_fallback())
}

/// The card's text, on whichever card shows (and the next, until it's set again).
pub fn set_status(text: &str) {
    if let Some(p) = platform() {
        p.set_status(text.into());
    }
}

/// Takes the card down; [`AssistantEvent::Hidden`] follows.
pub fn hide() {
    if let Some(p) = platform() {
        p.hide();
    }
}

/// Which card is on screen, from the events the adapter reported.
pub fn showing() -> Option<AssistantSource> {
    EVENTS.lock().unwrap_or_else(PoisonError::into_inner).showing
}

/// Starts an activity: this app's own through the session when one shows (Android's
/// `startAssistantActivity`), anything else as a new task, with the right to start from the
/// background that the assistant role and a bound accessibility service give.
pub fn start_activity(intent: AssistantIntent) -> Result<(), AssistantError> {
    match platform().ok_or(AssistantError::Unavailable)?.start_activity(intent) {
        None => Ok(()),
        Some(error) => Err(error),
    }
}

/// The session's events, and who hears of them: one lock, so an event can't fall between.
struct Events {
    handle: Option<Arc<dyn Fn(AssistantEvent) + Send + Sync>>,
    /// Events before there was a handler (a gesture that started the process).
    waiting: Vec<AssistantEvent>,
    showing: Option<AssistantSource>,
}

static EVENTS: Mutex<Events> = Mutex::new(Events { handle: None, waiting: Vec::new(), showing: None });

/// Calls `handle` with each session event, on the UI thread, outside any action. Events before
/// there's a handler wait for one (the gesture can start the process). Set it in twinui.toml's
/// `start`; a second call replaces it.
pub fn on_event(handle: impl Fn(AssistantEvent) + Send + Sync + 'static) {
    let handle: Arc<dyn Fn(AssistantEvent) + Send + Sync> = Arc::new(handle);
    let waiting = {
        let mut events = EVENTS.lock().unwrap_or_else(PoisonError::into_inner);
        events.handle = Some(handle.clone());
        std::mem::take(&mut events.waiting)
    };
    for event in waiting {
        let handle = handle.clone();
        twinui::task::on_main(move || handle(event));
    }
}

/// The native adapter, for each session event (from whatever thread it's told on).
#[uniffi::export]
pub fn assistant_event(event: AssistantEvent) {
    let mut events = EVENTS.lock().unwrap_or_else(PoisonError::into_inner);
    match event {
        AssistantEvent::Shown { source } => events.showing = Some(source),
        AssistantEvent::Hidden { source } if events.showing == Some(source) => events.showing = None,
        _ => {}
    }
    match events.handle.clone() {
        Some(handle) => twinui::task::on_main(move || handle(event)),
        None => events.waiting.push(event),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static SERIAL: Mutex<()> = Mutex::new(());

    #[derive(Default)]
    struct Fake {
        calls: Mutex<Vec<String>>,
    }

    impl AssistantPlatform for Fake {
        fn is_assistant(&self) -> bool {
            true
        }
        fn open_settings(&self) -> bool {
            true
        }
        fn show_session(&self) -> bool {
            self.calls.lock().unwrap().push("session".into());
            true
        }
        fn show_fallback(&self) -> bool {
            self.calls.lock().unwrap().push("fallback".into());
            true
        }
        fn set_status(&self, text: String) {
            self.calls.lock().unwrap().push(format!("status {text}"));
        }
        fn hide(&self) {
            self.calls.lock().unwrap().push("hide".into());
        }
        fn start_activity(&self, intent: AssistantIntent) -> Option<AssistantError> {
            self.calls.lock().unwrap().push(format!("start {:?}", intent.uri));
            intent.uri.is_none().then_some(AssistantError::NotFound)
        }
    }

    #[test]
    fn events_wait_for_a_handler_and_track_the_card() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        static SEEN: Mutex<Vec<(AssistantEvent, std::thread::ThreadId)>> = Mutex::new(Vec::new());
        // The gesture started the process: events before the app's start set a handler.
        assistant_event(AssistantEvent::Preparing { source: AssistantSource::Session });
        assistant_event(AssistantEvent::Shown { source: AssistantSource::Session });
        assert_eq!(showing(), Some(AssistantSource::Session));
        twinui::task::settle();
        on_event(|e| SEEN.lock().unwrap().push((e, std::thread::current().id())));
        assert!(SEEN.lock().unwrap().is_empty(), "never before on_event returns");
        std::thread::spawn(|| assistant_event(AssistantEvent::Hidden { source: AssistantSource::Session })).join().unwrap();
        assert_eq!(showing(), None);
        twinui::task::settle();
        let main = std::thread::current().id();
        assert_eq!(
            *SEEN.lock().unwrap(),
            [
                (AssistantEvent::Preparing { source: AssistantSource::Session }, main),
                (AssistantEvent::Shown { source: AssistantSource::Session }, main),
                (AssistantEvent::Hidden { source: AssistantSource::Session }, main),
            ]
        );
        // A late Hidden of the other card leaves the one showing alone.
        assistant_event(AssistantEvent::Shown { source: AssistantSource::Fallback });
        assistant_event(AssistantEvent::Hidden { source: AssistantSource::Session });
        assert_eq!(showing(), Some(AssistantSource::Fallback));
        assistant_event(AssistantEvent::Hidden { source: AssistantSource::Fallback });
        twinui::task::settle();
    }

    #[test]
    fn calls_reach_the_platform() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Arc::new(Fake::default());
        install_assistant_platform(fake.clone());
        assert!(is_assistant() && show_session() && show_fallback());
        set_status("Listening…");
        hide();
        assert_eq!(start_activity(AssistantIntent::view("https://example.com/c/1", Some("com.example.chat"))), Ok(()));
        assert_eq!(start_activity(AssistantIntent::default()), Err(AssistantError::NotFound));
        assert_eq!(
            *fake.calls.lock().unwrap(),
            ["session", "fallback", "status Listening…", "hide", "start Some(\"https://example.com/c/1\")", "start None"]
        );
    }

    #[test]
    fn without_a_platform_nothing_shows() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let saved = PLATFORM.write().unwrap().take();
        assert!(!is_assistant() && !show_session() && !show_fallback() && !open_settings());
        assert_eq!(start_activity(AssistantIntent::default()), Err(AssistantError::Unavailable));
        *PLATFORM.write().unwrap() = saved;
    }
}
