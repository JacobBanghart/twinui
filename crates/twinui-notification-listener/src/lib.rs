//! Other apps' notifications from Rust: each one posted and removed, with its messages, and its
//! Reply and open actions. Android only: iOS doesn't let an app read other apps' notifications, so
//! there every call answers [`ListenerError::Unavailable`] (or false, or nothing).
//!
//! ```ignore
//! use twinui_notification_listener::ListenerEvent;
//!
//! #[uniffi::export]
//! pub fn start() {
//!     twinui_notification_listener::set_packages(vec!["com.example.chat".into()]);
//!     twinui_notification_listener::on_event(|event| match event {
//!         ListenerEvent::Posted { notification } if notification.can_reply => {
//!             // later, after the user says yes:
//!             let _ = twinui_notification_listener::reply(&notification.key, "On my way");
//!         }
//!         _ => {}
//!     });
//! }
//! ```
//!
//! **Turning it on.** The user allows the app in Settings › Notifications › Device & app
//! notifications ([`open_settings`]). Sideloaded apps on Android 13+ must first be allowed
//! "restricted settings" in the app's info page. Until then [`enabled`] is false.
//!
//! **What survives.** The system binds the listener while it's allowed, so it starts the app's
//! process at boot and after an update ([`ListenerEvent::Connected`] lists what's showing then).
//! Reply actions and content intents are Android `PendingIntent`s, which can't be stored: they're
//! kept in memory and die with the process. A content intent is kept after its notification is
//! removed (the last 500), so [`open`] can still open that chat; a Reply works only while the
//! notification shows.
//!
//! **Locked phone.** [`reply`] works with the phone locked: it fills in the app's own Reply
//! action, and no screen is involved. [`open`] starts an activity, which a locked phone shows
//! only after unlocking.

use std::sync::{Arc, Mutex, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// One message of a conversation notification (Android's MessagingStyle).
#[derive(uniffi::Record, Clone, Debug, Default, PartialEq, Eq)]
pub struct ListenerMessage {
    /// Who wrote it; None for the phone's user (a reply sent from the notification).
    pub sender: Option<String>,
    pub text: String,
    pub time_ms: i64,
}

/// A notification as another app posted it.
#[derive(uniffi::Record, Clone, Debug, Default, PartialEq, Eq)]
pub struct ListenerNotification {
    /// Android's key: the same for every update of one notification.
    pub key: String,
    pub package_name: String,
    pub id: i32,
    pub tag: Option<String>,
    /// When it was posted (or last updated), ms since the Unix epoch.
    pub post_time_ms: i64,
    /// A group's summary, which repeats its children.
    pub group_summary: bool,
    pub ongoing: bool,
    /// `msg` for a message, `call`, `email`, … when the app says.
    pub category: Option<String>,
    /// The notification channel's id.
    pub channel_id: Option<String>,
    /// The conversation shortcut's id: a chat app's id for the chat.
    pub shortcut_id: Option<String>,
    pub title: Option<String>,
    pub text: Option<String>,
    pub sub_text: Option<String>,
    /// MessagingStyle's conversation title (a group's or channel's name).
    pub conversation_title: Option<String>,
    pub group_conversation: bool,
    /// MessagingStyle's messages, oldest first; empty for a notification without that style.
    pub messages: Vec<ListenerMessage>,
    /// It has an action that takes typed text (see [`reply`]).
    pub can_reply: bool,
    /// It has a content intent (see [`open`]).
    pub can_open: bool,
}

impl ListenerNotification {
    /// The conversation's name: MessagingStyle's title, else the notification's title.
    pub fn conversation(&self) -> Option<&str> {
        [&self.conversation_title, &self.title].into_iter().flatten().map(|s| s.trim()).find(|s| !s.is_empty())
    }

    /// A message notification: MessagingStyle, or the `msg` category. A group summary isn't.
    pub fn is_message(&self) -> bool {
        !self.group_summary && (!self.messages.is_empty() || self.category.as_deref() == Some("msg"))
    }
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq)]
pub enum ListenerEvent {
    /// The listener is bound, with the notifications showing now (filtered by [`set_packages`]).
    Connected { active: Vec<ListenerNotification> },
    /// Unbound: the user took the permission away, or Android stopped it.
    Disconnected,
    /// Posted, or updated (the same key).
    Posted { notification: ListenerNotification },
    /// Gone from the shade: dismissed, read elsewhere, or replaced.
    Removed { notification: ListenerNotification },
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq)]
pub enum ListenerError {
    /// No notification listener on this platform (iOS), or none installed.
    Unavailable,
    /// The user hasn't allowed it, or Android unbound it.
    NotEnabled,
    /// No such notification now (for [`reply`]), or never seen (for [`open`]).
    Gone,
    /// It has no action that takes typed text, or no content intent.
    NoAction,
    /// The app cancelled the action's PendingIntent.
    Expired,
    /// Android refused (an activity start from the background).
    Denied,
    Failed { message: String },
}

impl std::fmt::Display for ListenerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ListenerError::Unavailable => f.write_str("no notification listener on this platform"),
            ListenerError::NotEnabled => f.write_str("notification access is off"),
            ListenerError::Gone => f.write_str("that notification is gone"),
            ListenerError::NoAction => f.write_str("that notification has no such action"),
            ListenerError::Expired => f.write_str("the app cancelled that action"),
            ListenerError::Denied => f.write_str("Android refused"),
            ListenerError::Failed { message } => write!(f, "failed: {message}"),
        }
    }
}

impl std::error::Error for ListenerError {}

/// The native side: twinui-notification-listener's Kotlin implements it and installs it at
/// startup. Every method returns at once.
#[uniffi::export(with_foreign)]
pub trait NotificationListenerPlatform: Send + Sync {
    fn connected(&self) -> bool;
    /// The user has allowed it (it may not be bound yet).
    fn access_granted(&self) -> bool;
    fn open_settings(&self) -> bool;
    /// None when not connected.
    fn active(&self) -> Option<Vec<ListenerNotification>>;
    /// None when it was sent.
    fn reply(&self, key: String, text: String) -> Option<ListenerError>;
    /// None when it was sent.
    fn open_content(&self, key: String) -> Option<ListenerError>;
    fn forget(&self, key: String);
    /// Empty: every app.
    fn set_packages(&self, packages: Vec<String>);
}

static PLATFORM: RwLock<Option<Arc<dyn NotificationListenerPlatform>>> = RwLock::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_notification_listener_platform(platform: Arc<dyn NotificationListenerPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

fn platform() -> Option<Arc<dyn NotificationListenerPlatform>> {
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// The listener is bound and hearing notifications.
pub fn enabled() -> bool {
    platform().is_some_and(|p| p.connected())
}

/// The user has allowed notification access (the listener may still be binding).
pub fn access_granted() -> bool {
    platform().is_some_and(|p| p.access_granted())
}

/// Opens Settings at this app's notification access (Android 11+; the list before); false if
/// nothing opened. Say why first. Wait for [`ListenerEvent::Connected`], or read [`enabled`] on
/// resume.
pub fn open_settings() -> bool {
    platform().is_some_and(|p| p.open_settings())
}

/// Only these apps' notifications reach the app (an empty list: every app's). The adapter drops
/// the others before they're copied. Kept in memory: set it in `start`.
pub fn set_packages(packages: Vec<String>) {
    if let Some(p) = platform() {
        p.set_packages(packages);
    }
}

/// The notifications showing now, from the apps [`set_packages`] allows.
pub fn active() -> Result<Vec<ListenerNotification>, ListenerError> {
    platform().ok_or(ListenerError::Unavailable)?.active().ok_or(ListenerError::NotEnabled)
}

/// Sends `text` through the notification's Reply: the action marked as a reply, else the first
/// that takes typed text, else one in its Wear extension. It goes to the app's own
/// PendingIntent, so it works with the phone locked. The notification must be showing.
pub fn reply(key: &str, text: &str) -> Result<(), ListenerError> {
    match platform().ok_or(ListenerError::Unavailable)?.reply(key.into(), text.into()) {
        None => Ok(()),
        Some(error) => Err(error),
    }
}

/// Sends the notification's content intent, which opens what it's about (the chat), with this
/// app's right to start activities from the background (Android 14+ asks for it explicitly). That
/// right comes from a bound accessibility service or the assistant role; without one Android may
/// block the start silently. Works after the notification is gone, until the process ends or
/// [`forget`].
pub fn open(key: &str) -> Result<(), ListenerError> {
    match platform().ok_or(ListenerError::Unavailable)?.open_content(key.into()) {
        None => Ok(()),
        Some(error) => Err(error),
    }
}

/// Drops the kept content intent of a notification.
pub fn forget(key: &str) {
    if let Some(p) = platform() {
        p.forget(key.into());
    }
}

/// Events, and who hears of them: one lock, so an event can't fall between the two.
struct Events {
    handle: Option<Arc<dyn Fn(ListenerEvent) + Send + Sync>>,
    /// Before there was a handler (the system binds the listener at boot): the newest
    /// [`MAX_WAITING`].
    waiting: Vec<ListenerEvent>,
}

const MAX_WAITING: usize = 200;

static EVENTS: Mutex<Events> = Mutex::new(Events { handle: None, waiting: Vec::new() });

/// Calls `handle` with each event, on the UI thread, outside any action, in the order Android
/// told them. Events before there's a handler wait for one (the newest 200). Set it in
/// twinui.toml's `start`; a second call replaces it.
pub fn on_event(handle: impl Fn(ListenerEvent) + Send + Sync + 'static) {
    let handle: Arc<dyn Fn(ListenerEvent) + Send + Sync> = Arc::new(handle);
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

/// The native adapter, for each event (from the listener's thread).
#[uniffi::export]
pub fn notification_listener_event(event: ListenerEvent) {
    let mut events = EVENTS.lock().unwrap_or_else(PoisonError::into_inner);
    match events.handle.clone() {
        Some(handle) => twinui::task::on_main(move || handle(event)),
        None => {
            events.waiting.push(event);
            let over = events.waiting.len().saturating_sub(MAX_WAITING);
            events.waiting.drain(..over);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static SERIAL: Mutex<()> = Mutex::new(());

    fn posted(key: &str) -> ListenerNotification {
        ListenerNotification {
            key: key.into(),
            package_name: "com.example.chat".into(),
            conversation_title: Some("#general".into()),
            title: Some("Sierra".into()),
            messages: vec![ListenerMessage { sender: Some("Sierra".into()), text: "hi".into(), time_ms: 1 }],
            can_reply: true,
            can_open: true,
            ..Default::default()
        }
    }

    #[test]
    fn the_conversation_is_the_styles_title_then_the_notifications() {
        let mut n = posted("k");
        assert_eq!(n.conversation(), Some("#general"));
        n.conversation_title = Some("  ".into());
        assert_eq!(n.conversation(), Some("Sierra"));
        n.title = None;
        assert_eq!(n.conversation(), None);
    }

    #[test]
    fn a_message_is_messaging_style_or_the_msg_category_but_never_a_summary() {
        let mut n = posted("k");
        assert!(n.is_message());
        n.messages.clear();
        assert!(!n.is_message());
        n.category = Some("msg".into());
        assert!(n.is_message());
        n.group_summary = true;
        assert!(!n.is_message());
    }

    #[test]
    fn events_wait_for_a_handler_in_order_on_the_ui_thread() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        static SEEN: Mutex<Vec<(String, std::thread::ThreadId)>> = Mutex::new(Vec::new());
        fn name(e: &ListenerEvent) -> String {
            match e {
                ListenerEvent::Connected { active } => format!("connected {}", active.len()),
                ListenerEvent::Disconnected => "disconnected".into(),
                ListenerEvent::Posted { notification } => format!("posted {}", notification.key),
                ListenerEvent::Removed { notification } => format!("removed {}", notification.key),
            }
        }
        // Bound at boot, before the app's start.
        notification_listener_event(ListenerEvent::Connected { active: vec![posted("a")] });
        notification_listener_event(ListenerEvent::Posted { notification: posted("b") });
        twinui::task::settle();
        on_event(|e| SEEN.lock().unwrap().push((name(&e), std::thread::current().id())));
        assert!(SEEN.lock().unwrap().is_empty());
        std::thread::spawn(|| {
            notification_listener_event(ListenerEvent::Removed { notification: posted("b") });
            notification_listener_event(ListenerEvent::Disconnected);
        })
        .join()
        .unwrap();
        twinui::task::settle();
        let main = std::thread::current().id();
        let seen: Vec<_> = SEEN.lock().unwrap().iter().map(|(n, t)| (n.clone(), *t == main)).collect();
        assert_eq!(
            seen,
            [("connected 1".into(), true), ("posted b".into(), true), ("removed b".into(), true), ("disconnected".into(), true)]
        );
    }

    #[test]
    fn waiting_events_keep_only_the_newest() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let saved = EVENTS.lock().unwrap().handle.take();
        for i in 0..MAX_WAITING + 5 {
            notification_listener_event(ListenerEvent::Posted { notification: posted(&i.to_string()) });
        }
        let waiting = std::mem::take(&mut EVENTS.lock().unwrap().waiting);
        assert_eq!(waiting.len(), MAX_WAITING);
        assert_eq!(waiting[0], ListenerEvent::Posted { notification: posted("5") });
        EVENTS.lock().unwrap().handle = saved;
    }

    #[derive(Default)]
    struct Fake {
        calls: Mutex<Vec<String>>,
        connected: Mutex<bool>,
    }

    impl NotificationListenerPlatform for Fake {
        fn connected(&self) -> bool {
            *self.connected.lock().unwrap()
        }
        fn access_granted(&self) -> bool {
            true
        }
        fn open_settings(&self) -> bool {
            true
        }
        fn active(&self) -> Option<Vec<ListenerNotification>> {
            self.connected().then(|| vec![posted("a")])
        }
        fn reply(&self, key: String, text: String) -> Option<ListenerError> {
            self.calls.lock().unwrap().push(format!("reply {key} {text}"));
            (key != "a").then_some(ListenerError::Gone)
        }
        fn open_content(&self, key: String) -> Option<ListenerError> {
            self.calls.lock().unwrap().push(format!("open {key}"));
            None
        }
        fn forget(&self, key: String) {
            self.calls.lock().unwrap().push(format!("forget {key}"));
        }
        fn set_packages(&self, packages: Vec<String>) {
            self.calls.lock().unwrap().push(format!("packages {}", packages.join(",")));
        }
    }

    #[test]
    fn calls_reach_the_platform() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Arc::new(Fake::default());
        install_notification_listener_platform(fake.clone());
        assert_eq!(active(), Err(ListenerError::NotEnabled));
        *fake.connected.lock().unwrap() = true;
        assert!(enabled() && access_granted());
        assert_eq!(active().unwrap().len(), 1);
        set_packages(vec!["com.example.chat".into()]);
        assert_eq!(reply("a", "test: hi"), Ok(()));
        assert_eq!(reply("z", "test: hi"), Err(ListenerError::Gone));
        assert_eq!(open("a"), Ok(()));
        forget("a");
        assert_eq!(
            *fake.calls.lock().unwrap(),
            ["packages com.example.chat", "reply a test: hi", "reply z test: hi", "open a", "forget a"]
        );
    }

    #[test]
    fn without_a_platform_it_answers_unavailable() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let saved = PLATFORM.write().unwrap().take();
        assert!(!enabled());
        assert_eq!(active(), Err(ListenerError::Unavailable));
        assert_eq!(reply("a", "x"), Err(ListenerError::Unavailable));
        assert_eq!(open("a"), Err(ListenerError::Unavailable));
        *PLATFORM.write().unwrap() = saved;
    }
}
