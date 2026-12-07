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
//! The adapters own delivery: on Android an in-process timer under a wake lock and an alarm, exact
//! where the phone allows it, persisted and re-armed after a restart; on iOS the notification
//! center, which keeps them itself. With the phone locked, Android stops a wake lock and may hold
//! an inexact alarm for minutes, unless the process is in the foreground: for an alert that must
//! be on time, keep an [`Ongoing`] up until it's over, and ask for exact alarms ahead of time
//! ([`open_exact_alarm_settings`]).
//!
//! A tapped alert is pushed to the app, on the UI thread ([`on_opened`]):
//!
//! ```ignore
//! #[uniffi::export]
//! pub fn start() {
//!     // twinui.toml `start = "start"`: before any screen, so a tap that launched the app lands too.
//!     twinui_notifications::on_opened(|id| {
//!         NotesModel::shared().update(|notes| notes.status = format!("Opened from alert {id}"));
//!     });
//! }
//! ```

use std::collections::HashMap;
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

/// Notifications the app posted without twinui (an earlier version of the app, which scheduled
/// its own), by the platform's own ids: what [`cancel_legacy`] removes.
#[derive(uniffi::Record, Clone, Debug, Default, PartialEq, Eq)]
pub struct LegacyIds {
    /// Android notification ids, as given to `NotificationManager.notify(id, …)` without a tag:
    /// taken down from the shade.
    pub android: Vec<i32>,
    /// iOS request identifiers (`UNNotificationRequest.identifier`): pending ones cancelled and
    /// delivered ones taken down.
    pub ios: Vec<String>,
}

/// A tapped notification that twinui didn't post (see [`on_legacy_opened`]).
#[derive(uniffi::Record, Clone, Debug, Default, PartialEq, Eq)]
pub struct LegacyTap {
    /// The tapped request's identifier on iOS. None on Android, where the intent a notification
    /// opens doesn't say which notification it was.
    pub identifier: Option<String>,
    /// Of the extras [`on_legacy_opened`] names, those the tap carried, as text: the launch
    /// intent's extras on Android (`true`, `42`), the notification's `userInfo` on iOS.
    pub extras: HashMap<String, String>,
}

/// The native side: twinui-notifications' Kotlin and Swift implement it, and install it at
/// startup.
#[uniffi::export(with_foreign)]
pub trait NotificationsPlatform: Send + Sync {
    fn enabled(&self) -> bool;
    /// Whether alarms ring on the minute (Android 12+ asks); none where there's no such thing (iOS).
    fn exact_alarms(&self) -> Option<bool>;
    /// Opens the system's setting for exact alarms; false if there's nothing to open.
    fn open_exact_alarm_settings(&self) -> bool;
    /// Shows the prompt; the answer comes back through [`notifications_permission_answered`].
    fn request_permission(&self);
    fn create_channel(&self, channel: Channel);
    fn schedule(&self, alert: Alert);
    fn cancel(&self, id: u32);
    fn cancel_all(&self);
    fn show_ongoing(&self, ongoing: Ongoing) -> bool;
    fn hide_ongoing(&self);
    /// Opens the system's notification settings for this app; false if nothing opened.
    fn open_settings(&self) -> bool;
    fn cancel_legacy(&self, ids: LegacyIds);
    /// Deletes an Android channel (iOS has none).
    fn delete_channel(&self, id: String);
    /// The intent extras that mark a legacy tap (Android): an intent the app is opened with that
    /// carries one is reported through [`notification_legacy_opened`], and they're removed from
    /// it. Called with every name so far, each time one is added.
    fn watch_extras(&self, names: Vec<String>);
}

static PLATFORM: RwLock<Option<Arc<dyn NotificationsPlatform>>> = RwLock::new(None);
static OPENED: Mutex<Opened> = Mutex::new(Opened { handle: None, waiting: Vec::new() });
static LEGACY: Mutex<Legacy> = Mutex::new(Legacy { handle: None, names: Vec::new(), waiting: Vec::new() });
/// The answer of the prompt that's showing.
static PERMISSION_ANSWER: Mutex<Option<Box<dyn FnOnce(bool) + Send>>> = Mutex::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_notifications_platform(platform: Arc<dyn NotificationsPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Taps, and who hears of them: one lock, so a tap can't fall between the two.
struct Opened {
    handle: Option<Arc<dyn Fn(u32) + Send + Sync>>,
    /// Tapped before there was a handler (a cold start whose app sets it late).
    waiting: Vec<u32>,
}

/// Legacy taps, and who hears of them, as [`Opened`].
struct Legacy {
    handle: Option<Arc<dyn Fn(LegacyTap) + Send + Sync>>,
    names: Vec<String>,
    waiting: Vec<LegacyTap>,
}

/// Calls `handle` with the id of each alert the user taps (0 for the ongoing notification): with
/// the app in front, in the background, or started by the tap. It runs on the UI thread, outside any action (through
/// `twinui::task::on_main`), so it may update a screen's model. Taps before there's a handler
/// wait for one. Set it once at startup (twinui.toml `start`); a second call replaces it.
pub fn on_opened(handle: impl Fn(u32) + Send + Sync + 'static) {
    let handle: Arc<dyn Fn(u32) + Send + Sync> = Arc::new(handle);
    let waiting = {
        let mut opened = OPENED.lock().unwrap_or_else(PoisonError::into_inner);
        opened.handle = Some(handle.clone());
        std::mem::take(&mut opened.waiting)
    };
    for id in waiting {
        let handle = handle.clone();
        twinui::task::on_main(move || handle(id));
    }
}

/// The native adapter, when the user taps an alert (from whatever thread it's told on).
#[uniffi::export]
pub fn notification_opened(id: u32) {
    let mut opened = OPENED.lock().unwrap_or_else(PoisonError::into_inner);
    match opened.handle.clone() {
        Some(handle) => twinui::task::on_main(move || handle(id)),
        None => opened.waiting.push(id),
    }
}

/// Calls `handle` when the user taps a notification twinui didn't post: one an earlier version
/// of the app posted itself, from before it was on twinui, still in the shade after the update.
/// `extras` names what marks one (the extras its intent carried on Android, its `userInfo` keys
/// on iOS), and [`LegacyTap::extras`] has those it carried.
///
/// - **Android** can't tell which notification opened the app, only what its intent carried: an
///   intent the app is opened with that has any of `extras` is a legacy tap, and they're taken
///   off it, so it isn't one twice. A notification's intent goes to the activity class it
///   names; twinui's is `.MainActivity`, in the app's package.
/// - **iOS** knows: every tapped notification that isn't twinui's is one, with its identifier,
///   whatever it carries.
///
/// Like [`on_opened`]: on the UI thread outside any action, and a tap that came first (the one
/// that started the app) waits for the handler. Set it in the app's start (twinui.toml `start`)
/// so the tap that launched the app is seen; a second call replaces the handler and adds its
/// names.
pub fn on_legacy_opened(extras: &[&str], handle: impl Fn(LegacyTap) + Send + Sync + 'static) {
    let handle: Arc<dyn Fn(LegacyTap) + Send + Sync> = Arc::new(handle);
    let (waiting, names) = {
        let mut legacy = LEGACY.lock().unwrap_or_else(PoisonError::into_inner);
        for name in extras {
            if !legacy.names.iter().any(|n| n == name) {
                legacy.names.push((*name).to_owned());
            }
        }
        legacy.handle = Some(handle.clone());
        let names = legacy.names.clone();
        let waiting: Vec<LegacyTap> = std::mem::take(&mut legacy.waiting).into_iter().map(|tap| named(tap, &names)).collect();
        (waiting, names)
    };
    if let Some(p) = platform() {
        p.watch_extras(names);
    }
    for tap in waiting {
        let handle = handle.clone();
        twinui::task::on_main(move || handle(tap));
    }
}

/// The tap's extras that `names` has.
fn named(mut tap: LegacyTap, names: &[String]) -> LegacyTap {
    tap.extras.retain(|key, _| names.contains(key));
    tap
}

/// The native adapter, when the user taps a notification twinui didn't post.
#[uniffi::export]
pub fn notification_legacy_opened(tap: LegacyTap) {
    let mut legacy = LEGACY.lock().unwrap_or_else(PoisonError::into_inner);
    match legacy.handle.clone() {
        Some(handle) => {
            let tap = named(tap, &legacy.names);
            twinui::task::on_main(move || handle(tap));
        }
        None => legacy.waiting.push(tap),
    }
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

/// Whether alerts can be scheduled to the exact minute: Android 12 and up let the user turn that
/// off, and from Android 14 it starts off (Settings › Alarms & reminders). None on iOS, which has
/// no such setting.
pub fn exact_alarms() -> Option<bool> {
    platform().and_then(|p| p.exact_alarms())
}

/// Takes the user to the system's page where they allow this app's exact alarms (Settings › Alarms
/// & reminders, Android 12 and up); false if it didn't open: they're allowed already, or the phone
/// has no such page (iOS). Say why first: the system's page doesn't. It's the user's to answer and
/// they may never come back from it, so nothing should wait on this. Read [`exact_alarms`] again
/// when the app comes back (a view's `on_resume`); alerts already scheduled turn exact by
/// themselves the moment it's allowed.
pub fn open_exact_alarm_settings() -> bool {
    platform().is_some_and(|p| p.open_exact_alarm_settings())
}

/// Takes the user to the system's notification settings for this app (Android's page for the
/// app's notifications and channels, iOS's Settings › Notifications › the app), where they turn
/// them on after saying no to the prompt; false if nothing opened. Say why first, and read
/// [`enabled`] again when the app comes back (a view's `on_resume`): nothing should wait on it.
pub fn open_settings() -> bool {
    platform().is_some_and(|p| p.open_settings())
}

/// Removes notifications this app posted without twinui, by the platform's ids: pending ones
/// (iOS's requests) are cancelled and delivered ones taken down. For the notifications an
/// earlier version of the app scheduled itself, before it was on twinui: run it once after the
/// update. Android's alarms from that version can't be cancelled from here (only the exact
/// intent they were set with could), but they go to receivers that version had; if this one
/// doesn't, Android drops them.
pub fn cancel_legacy(ids: LegacyIds) {
    if let Some(p) = platform() {
        p.cancel_legacy(ids);
    }
}

/// Deletes an Android notification channel, by id: one an earlier version created that this
/// one no longer posts on, so it stops showing in the app's settings. Creating it again later
/// brings back the user's settings for it, as Android keeps them. Nothing on iOS.
pub fn delete_channel(id: &str) {
    if let Some(p) = platform() {
        p.delete_channel(id.to_owned());
    }
}

/// Asks the user to allow notifications (where the platform asks, and they haven't answered);
/// `answer` gets whether they're allowed now, on the UI thread and outside any action, never
/// before this returns: once they answer, or at once when nothing was asked (already answered,
/// no prompt on this version). One prompt at a time: while one is showing, this asks nothing and
/// answers whether they're allowed now ([`enabled`]); the prompt that's up keeps its answer.
pub fn request_permission(answer: impl FnOnce(bool) + Send + 'static) {
    {
        let mut waiting = PERMISSION_ANSWER.lock().unwrap_or_else(PoisonError::into_inner);
        if waiting.is_some() {
            drop(waiting);
            log::warn!("twinui-notifications: the prompt is showing already; this request answers enabled()");
            let now = enabled();
            return twinui::task::on_main(move || answer(now));
        }
        *waiting = Some(Box::new(answer));
    }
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
        twinui::task::on_main(move || answer(granted));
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

/// Cancels every alert still to come, and takes down those that went off.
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

/// Now, in the ms since the Unix epoch that [`Alert::at_ms`] and [`Ongoing::ends_at_ms`] use.
pub fn now_ms() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[test]
    fn taps_come_on_the_ui_thread_and_wait_for_a_handler() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        static SEEN: Mutex<Vec<(u32, std::thread::ThreadId)>> = Mutex::new(Vec::new());
        // A cold start: the tap arrives before the app has said who hears of it.
        notification_opened(7);
        twinui::task::settle();
        assert!(SEEN.lock().unwrap().is_empty());

        on_opened(|id| SEEN.lock().unwrap().push((id, std::thread::current().id())));
        assert!(SEEN.lock().unwrap().is_empty(), "never before on_opened returns");
        // A tap with the app open, told from another thread (iOS's delegate, a binder thread).
        std::thread::spawn(|| notification_opened(8)).join().unwrap();
        // settle() runs the UI thread's queue on this thread, as the main loop would.
        twinui::task::settle();
        let main = std::thread::current().id();
        assert_eq!(*SEEN.lock().unwrap(), [(7, main), (8, main)]);
    }

    /// The platform and the UI thread's queue are global: one test at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    /// Shows the prompt and leaves it up until the test answers; counts the prompts.
    #[derive(Default)]
    struct Prompt {
        shown: Mutex<u32>,
        enabled: Mutex<bool>,
        calls: Mutex<Vec<String>>,
    }

    impl NotificationsPlatform for Prompt {
        fn enabled(&self) -> bool {
            *self.enabled.lock().unwrap()
        }
        fn exact_alarms(&self) -> Option<bool> {
            None
        }
        fn open_exact_alarm_settings(&self) -> bool {
            false
        }
        fn request_permission(&self) {
            *self.shown.lock().unwrap() += 1;
        }
        fn create_channel(&self, _: Channel) {}
        fn schedule(&self, _: Alert) {}
        fn cancel(&self, _: u32) {}
        fn cancel_all(&self) {}
        fn show_ongoing(&self, _: Ongoing) -> bool {
            false
        }
        fn hide_ongoing(&self) {}
        fn open_settings(&self) -> bool {
            self.calls.lock().unwrap().push("settings".into());
            true
        }
        fn cancel_legacy(&self, ids: LegacyIds) {
            self.calls.lock().unwrap().push(format!("cancel {:?} {:?}", ids.android, ids.ios));
        }
        fn delete_channel(&self, id: String) {
            self.calls.lock().unwrap().push(format!("delete {id}"));
        }
        fn watch_extras(&self, names: Vec<String>) {
            self.calls.lock().unwrap().push(format!("watch {}", names.join(",")));
        }
    }

    /// Two screens ask while the prompt is up: one prompt; the second hears whether they're
    /// allowed now, the first what the user answers. Neither before its call returns.
    #[test]
    fn a_second_request_while_the_prompt_shows_asks_nothing() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let prompt = Arc::new(Prompt::default());
        install_notifications_platform(prompt.clone());
        let got = Arc::new(Mutex::new(Vec::new()));
        let (first, second) = (got.clone(), got.clone());
        request_permission(move |granted| first.lock().unwrap().push(("first", granted)));
        request_permission(move |granted| second.lock().unwrap().push(("second", granted)));
        assert_eq!(*prompt.shown.lock().unwrap(), 1, "one prompt");
        assert!(got.lock().unwrap().is_empty(), "never before request_permission returns");
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [("second", false)]);

        *prompt.enabled.lock().unwrap() = true;
        notifications_permission_answered(true);
        assert_eq!(got.lock().unwrap().len(), 1, "on the UI thread's turn");
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [("second", false), ("first", true)]);

        // Answered: the next request reaches the platform (which answers at once, as Android
        // does when there's nothing to ask).
        let third = got.clone();
        request_permission(move |granted| third.lock().unwrap().push(("third", granted)));
        assert_eq!(*prompt.shown.lock().unwrap(), 2);
        notifications_permission_answered(true);
        twinui::task::settle();
        assert_eq!(got.lock().unwrap().last(), Some(&("third", true)));
    }

    #[test]
    fn settings_and_legacy_notifications_reach_the_platform() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = Arc::new(Prompt::default());
        install_notifications_platform(phone.clone());
        assert!(open_settings());
        cancel_legacy(LegacyIds { android: vec![100, 101], ios: vec!["reminder-1".into()] });
        delete_channel("old_reminders");
        assert_eq!(*phone.calls.lock().unwrap(), ["settings", "cancel [100, 101] [\"reminder-1\"]", "delete old_reminders"]);
    }

    /// The tap that started the app comes before the app's start names its extras: it waits,
    /// and gets only the extras named. Later taps go straight to the handler, on the UI thread.
    #[test]
    fn a_legacy_tap_waits_for_its_handler_and_keeps_the_named_extras() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let phone = Arc::new(Prompt::default());
        install_notifications_platform(phone.clone());
        static SEEN: Mutex<Vec<LegacyTap>> = Mutex::new(Vec::new());
        let extras = |pairs: &[(&str, &str)]| pairs.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect::<HashMap<_, _>>();
        notification_legacy_opened(LegacyTap { identifier: None, extras: extras(&[("open_note", "true"), ("profile", "0")]) });
        twinui::task::settle();

        on_legacy_opened(&["open_note"], |tap| SEEN.lock().unwrap().push(tap));
        assert_eq!(*phone.calls.lock().unwrap(), ["watch open_note"], "the platform watches for the names");
        assert!(SEEN.lock().unwrap().is_empty(), "never before on_legacy_opened returns");
        std::thread::spawn(|| notification_legacy_opened(LegacyTap { identifier: Some("reminder-1".into()), extras: HashMap::new() })).join().unwrap();
        twinui::task::settle();
        assert_eq!(
            *SEEN.lock().unwrap(),
            [
                LegacyTap { identifier: None, extras: extras(&[("open_note", "true")]) },
                LegacyTap { identifier: Some("reminder-1".into()), extras: HashMap::new() },
            ]
        );
    }
}
