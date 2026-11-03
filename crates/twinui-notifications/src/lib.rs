//! Notifications from Rust: channels, alerts due at a time, and an ongoing notification that
//! counts down while something is under way.
//!
//! ```ignore
//! use twinui_notifications::{Alert, Channel, Importance};
//!
//! twinui_notifications::channel(Channel::new("reminders", "Reminders", Importance::High));
//! twinui_notifications::schedule(Alert {
//!     id: 1,
//!     channel: "reminders".into(),
//!     title: "Reminder".into(),
//!     body: "Buy milk".into(),
//!     at_ms: twinui_notifications::now_ms() + 10_000,
//!     time_sensitive: true,
//! });
//! ```
//!
//! The adapters own delivery: on Android an in-process timer under a wake lock with an
//! inexact alarm as the backstop, persisted and re-armed after a restart; on iOS the
//! notification center, which keeps them itself.

use std::sync::{Arc, Mutex, PoisonError, RwLock};

uniffi::setup_scaffolding!();

#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Importance {
    /// Silent, in the shade only.
    Low,
    /// Sound, no heads-up.
    Default,
    /// Sound and a heads-up banner.
    High,
}

/// A kind of notification. Android lists channels in the app's settings and decides sound and
/// vibration per channel; iOS has no channels and ignores them.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Channel {
    pub id: String,
    pub name: String,
    pub importance: Importance,
    /// Android vibration pattern: off and on durations in ms, starting with a pause.
    pub vibration_ms: Vec<i64>,
}

impl Channel {
    pub fn new(id: &str, name: &str, importance: Importance) -> Self {
        Channel { id: id.into(), name: name.into(), importance, vibration_ms: vec![] }
    }
}

/// A notification due at `at_ms` (ms since the Unix epoch). Scheduling an alert with the id of
/// one that's pending replaces it.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Alert {
    pub id: u32,
    pub channel: String,
    pub title: String,
    pub body: String,
    pub at_ms: i64,
    /// Breaks through Focus on iOS (the time-sensitive level); high priority on Android.
    pub time_sensitive: bool,
}

/// A notification that stays while something is under way. On Android it's a foreground
/// service: it counts down to `ends_at_ms` when set, switches to the `ended_` texts then, and
/// comes back after the process is killed or the phone restarts. iOS has nothing like it
/// without Live Activities, so there [`show_ongoing`] returns false.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Ongoing {
    pub channel: String,
    pub title: String,
    pub body: String,
    pub ends_at_ms: Option<i64>,
    pub ended_title: String,
    pub ended_body: String,
}

/// The native side: twinui-notifications' Kotlin and Swift implement it, and install it at
/// startup.
#[uniffi::export(with_foreign)]
pub trait NotificationsPlatform: Send + Sync {
    fn enabled(&self) -> bool;
    /// Whether alarms ring on the minute (Android 12+ asks); none where there's no such thing (iOS).
    fn exact_alarms(&self) -> Option<bool>;
    /// Shows the prompt; the answer comes back through [`notifications_permission_answered`].
    fn request_permission(&self);
    fn create_channel(&self, channel: Channel);
    fn schedule(&self, alert: Alert);
    fn cancel(&self, id: u32);
    fn cancel_all(&self);
    fn show_ongoing(&self, ongoing: Ongoing) -> bool;
    fn hide_ongoing(&self);
}

static PLATFORM: RwLock<Option<Arc<dyn NotificationsPlatform>>> = RwLock::new(None);
static OPENED: Mutex<Option<u32>> = Mutex::new(None);
static PERMISSION_ANSWER: Mutex<Option<Box<dyn FnOnce(bool) + Send>>> = Mutex::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_notifications_platform(platform: Arc<dyn NotificationsPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// The native adapter reports a tapped alert here; [`take_opened`] hands it to the app.
#[uniffi::export]
pub fn notification_opened(id: u32) {
    *OPENED.lock().unwrap_or_else(PoisonError::into_inner) = Some(id);
}

fn platform() -> Option<Arc<dyn NotificationsPlatform>> {
    let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
    if platform.is_none() {
        log::warn!("twinui-notifications: no platform installed");
    }
    platform
}

/// Whether the app may post notifications.
pub fn enabled() -> bool {
    platform().is_some_and(|p| p.enabled())
}

/// Whether alerts can be scheduled to the exact minute: Android 12 and up let the user turn
/// that off. None on iOS, which has no such setting.
pub fn exact_alarms() -> Option<bool> {
    platform().and_then(|p| p.exact_alarms())
}

/// Asks the user to allow notifications (where the platform asks, and they haven't answered);
/// `answer` gets whether they're allowed now, on the UI thread: once they answer, or before this
/// returns when nothing was asked (already answered, no prompt on this version), so don't hold
/// a lock it takes.
pub fn request_permission(answer: impl FnOnce(bool) + Send + 'static) {
    *PERMISSION_ANSWER.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(answer));
    match platform() {
        Some(p) => p.request_permission(),
        None => notifications_permission_answered(false),
    }
}

/// The native adapter, with the answer to [`request_permission`].
#[uniffi::export]
pub fn notifications_permission_answered(granted: bool) {
    let answer = PERMISSION_ANSWER.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(answer) = answer {
        answer(granted);
    }
}

/// Creates or updates a channel; do it before scheduling on it.
pub fn channel(channel: Channel) {
    if let Some(p) = platform() {
        p.create_channel(channel);
    }
}

pub fn schedule(alert: Alert) {
    if let Some(p) = platform() {
        p.schedule(alert);
    }
}

pub fn cancel(id: u32) {
    if let Some(p) = platform() {
        p.cancel(id);
    }
}

pub fn cancel_all() {
    if let Some(p) = platform() {
        p.cancel_all();
    }
}

/// Shows (or replaces) the ongoing notification; false where the platform has none.
pub fn show_ongoing(ongoing: Ongoing) -> bool {
    platform().is_some_and(|p| p.show_ongoing(ongoing))
}

pub fn hide_ongoing() {
    if let Some(p) = platform() {
        p.hide_ongoing();
    }
}

/// The alert the user tapped to open the app, once.
pub fn take_opened() -> Option<u32> {
    OPENED.lock().unwrap_or_else(PoisonError::into_inner).take()
}

/// Now, in the ms since the Unix epoch that [`Alert::at_ms`] and [`Ongoing::ends_at_ms`] use.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}
