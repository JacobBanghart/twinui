//! Send a text message from Rust, without the messages app: Android's `SmsManager`, split into
//! parts when it's long, with whether it was sent and whether it was delivered. The app needn't
//! be the default SMS app: Android writes what it sends into the messages provider, so it shows
//! in the person's messages app as theirs. iOS doesn't let apps send texts: [`send`] answers
//! [`SmsUpdate::Failed`] with [`SmsError::Unavailable`] there (twinui-links' `compose_text` is
//! the composer both have).
//!
//! ```ignore
//! twinui_sms::send("+15551234567", "Running late, there in 10", |update| match update {
//!     SmsUpdate::Sent { parts } => say("Sent."),
//!     SmsUpdate::Delivered => {}
//!     SmsUpdate::Failed { error } => say("It didn't send."),
//! });
//! ```
//!
//! **Permission.** `SEND_SMS`, asked by [`request_permission`] from the app's action; [`send`]
//! never prompts (without it, it answers `Failed { error: Denied }`). Play only allows `SEND_SMS`
//! for apps whose core use is texting (its SMS and Call Log policy): a sideloaded or
//! assistant app should check the policy before shipping to Play.
//!
//! **Lifecycle.** The status arrives while the process lives. The message itself is the
//! system's once it's handed over: it's sent even if the app dies straight after.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// Whether the app may send texts.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SmsPermission {
    Granted,
    /// Asked and refused (or refused by policy).
    Denied,
    /// Not asked yet.
    Undetermined,
}

/// Why a text didn't go.
#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq)]
pub enum SmsError {
    /// The app may not send texts ([`permission`] isn't Granted).
    Denied,
    /// This phone can't send texts (no telephony, iOS, no platform installed).
    Unavailable,
    /// No mobile service right now.
    NoService,
    /// The radio is off (airplane mode).
    RadioOff,
    /// The number or text was refused before sending (empty, or not a number).
    Invalid,
    /// Sent, but the network says it wasn't delivered.
    NotDelivered,
    /// Anything else, with the platform's words for the log.
    Failed { message: String },
}

impl std::fmt::Display for SmsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SmsError::Denied => f.write_str("the app may not send texts"),
            SmsError::Unavailable => f.write_str("this phone can't send texts"),
            SmsError::NoService => f.write_str("there's no mobile service"),
            SmsError::RadioOff => f.write_str("the phone's radio is off"),
            SmsError::Invalid => f.write_str("the number or text isn't one that can be sent"),
            SmsError::NotDelivered => f.write_str("the text wasn't delivered"),
            SmsError::Failed { message } => write!(f, "the text failed: {message}"),
        }
    }
}

impl std::error::Error for SmsError {}

/// Where a text is, in order: `Sent` once every part has gone, then `Delivered` if the network
/// reports delivery (not every carrier does, so it may never come). `Failed` instead, at most
/// once, ends it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SmsUpdate {
    Sent { parts: u32 },
    Delivered,
    Failed { error: SmsError },
}

/// The native side: twinui-sms's Kotlin implements it, and installs it at startup.
#[uniffi::export(with_foreign)]
pub trait SmsPlatform: Send + Sync {
    fn permission(&self) -> SmsPermission;
    /// The system's prompt; the answer comes back through [`sms_permission_answered`].
    fn request_permission(&self);
    /// Sends `body` to `to`, split into parts as the network needs; answers the number of parts
    /// (0 when it couldn't start: [`sms_part_sent`] then says why). Each part's sent and
    /// delivered reports come back through [`sms_part_sent`] and [`sms_part_delivered`].
    fn send_text(&self, id: u64, to: String, body: String) -> u32;
}

static PLATFORM: RwLock<Option<Arc<dyn SmsPlatform>>> = RwLock::new(None);
type PermissionAnswer = Box<dyn FnOnce(SmsPermission) + Send>;
static PERMISSION_ANSWER: Mutex<Option<PermissionAnswer>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(1);

type Updates = Arc<Mutex<dyn FnMut(SmsUpdate) + Send>>;

/// A text on its way: its parts' reports so far.
struct Sending {
    updates: Updates,
    parts: u32,
    sent: u32,
    delivered: u32,
    /// Reports that came before `send_text` answered the number of parts.
    early: Vec<(bool, Option<SmsError>)>,
    done: bool,
}

static SENDING: Mutex<Option<HashMap<u64, Sending>>> = Mutex::new(None);

fn platform() -> Option<Arc<dyn SmsPlatform>> {
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_sms_platform(platform: Arc<dyn SmsPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Whether the app may send texts now. Never prompts. Undetermined with no platform.
pub fn permission() -> SmsPermission {
    platform().map_or(SmsPermission::Undetermined, |p| p.permission())
}

/// Asks to send texts (the system's prompt) when it hasn't been answered; `answer` gets the
/// permission after, on the UI thread and outside any action, never before this returns. Granted
/// already, or Android won't prompt again: that, without a prompt. One prompt at a time.
pub fn request_permission(answer: impl FnOnce(SmsPermission) + Send + 'static) {
    let Some(platform) = platform() else {
        return twinui::task::on_main(move || answer(SmsPermission::Denied));
    };
    let now = platform.permission();
    if now == SmsPermission::Granted {
        return twinui::task::on_main(move || answer(now));
    }
    {
        let mut waiting = PERMISSION_ANSWER.lock().unwrap_or_else(PoisonError::into_inner);
        if waiting.is_some() {
            return twinui::task::on_main(move || answer(now));
        }
        *waiting = Some(Box::new(answer));
    }
    platform.request_permission();
}

/// The native adapter, with the permission after the prompt.
#[uniffi::export]
pub fn sms_permission_answered(permission: SmsPermission) {
    let answer = PERMISSION_ANSWER.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(answer) = answer {
        twinui::task::on_main(move || answer(permission));
    }
}

fn emit(updates: &Updates, update: SmsUpdate) {
    let updates = updates.clone();
    twinui::task::on_main(move || (updates.lock().unwrap_or_else(PoisonError::into_inner))(update));
}

/// Sends a text to `to` (a phone number, spaces and dashes allowed) without any UI. `updates`
/// gets its progress (see [`SmsUpdate`]), on the UI thread and outside any action, never before
/// this returns. Never prompts.
pub fn send(to: &str, body: &str, updates: impl FnMut(SmsUpdate) + Send + 'static) {
    let updates: Updates = Arc::new(Mutex::new(updates));
    let fail = |error| emit(&updates, SmsUpdate::Failed { error });
    let Some(platform) = platform() else {
        log::warn!("twinui-sms: no platform installed; not sending");
        return fail(SmsError::Unavailable);
    };
    let to = number(to);
    if to.is_empty() || body.is_empty() {
        return fail(SmsError::Invalid);
    }
    if platform.permission() != SmsPermission::Granted {
        return fail(SmsError::Denied);
    }
    let id = NEXT.fetch_add(1, Ordering::SeqCst);
    let sending = Sending { updates: updates.clone(), parts: 0, sent: 0, delivered: 0, early: Vec::new(), done: false };
    SENDING.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default().insert(id, sending);
    let parts = platform.send_text(id, to, body.to_owned());
    let early = {
        let mut all = SENDING.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(sending) = all.get_or_insert_default().get_mut(&id) else { return };
        sending.parts = parts;
        std::mem::take(&mut sending.early)
    };
    if parts == 0 {
        // It didn't start: the adapter's reason, if it gave one.
        SENDING.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default().remove(&id);
        let error = early.into_iter().find_map(|(_, error)| error).unwrap_or(SmsError::Failed { message: "nothing was sent".into() });
        return emit(&updates, SmsUpdate::Failed { error });
    }
    for (delivery, error) in early {
        report(id, delivery, error);
    }
}

/// The native adapter, when one part was sent (`error` None) or wasn't.
#[uniffi::export]
pub fn sms_part_sent(id: u64, error: Option<SmsError>) {
    report(id, false, error);
}

/// The native adapter, when the network reports one part delivered (`error` None) or not
/// (`Some(NotDelivered)`).
#[uniffi::export]
pub fn sms_part_delivered(id: u64, error: Option<SmsError>) {
    report(id, true, error);
}

fn report(id: u64, delivery: bool, error: Option<SmsError>) {
    let mut all = SENDING.lock().unwrap_or_else(PoisonError::into_inner);
    let all = all.get_or_insert_default();
    let Some(sending) = all.get_mut(&id) else { return };
    if sending.parts == 0 {
        // Before send_text answered how many parts: kept until it does.
        sending.early.push((delivery, error));
        return;
    }
    if sending.done {
        return;
    }
    if let Some(error) = error {
        sending.done = true;
        emit(&sending.updates, SmsUpdate::Failed { error });
        all.remove(&id);
        return;
    }
    if delivery {
        sending.delivered += 1;
        if sending.delivered == sending.parts && sending.sent == sending.parts {
            emit(&sending.updates, SmsUpdate::Delivered);
            all.remove(&id);
        }
    } else {
        sending.sent += 1;
        if sending.sent == sending.parts {
            emit(&sending.updates, SmsUpdate::Sent { parts: sending.parts });
            // Deliveries that came first (an emulator's are prompt) finish it now.
            if sending.delivered == sending.parts {
                emit(&sending.updates, SmsUpdate::Delivered);
                all.remove(&id);
            }
        }
    }
}

/// A number as the network takes it: digits, with a leading `+`, and `*`/`#` for short codes.
pub fn number(text: &str) -> String {
    let mut out = String::new();
    for (i, c) in text.trim().chars().enumerate() {
        if c.is_ascii_digit() || c == '*' || c == '#' || (c == '+' && i == 0) {
            out.push(c);
        }
    }
    if out == "+" { String::new() } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    static SERIAL: Mutex<()> = Mutex::new(());

    #[derive(Default)]
    struct Fake {
        sent: Mutex<Vec<(u64, String, String)>>,
        parts: u32,
        /// Reports the fake makes inside send_text, before answering.
        early: bool,
    }

    impl SmsPlatform for Fake {
        fn permission(&self) -> SmsPermission {
            SmsPermission::Granted
        }
        fn request_permission(&self) {}
        fn send_text(&self, id: u64, to: String, body: String) -> u32 {
            self.sent.lock().unwrap().push((id, to, body));
            if self.early {
                sms_part_sent(id, None);
            }
            self.parts
        }
    }

    fn recorder() -> (Arc<Mutex<Vec<SmsUpdate>>>, impl FnMut(SmsUpdate) + Send + 'static) {
        let got = Arc::new(Mutex::new(Vec::new()));
        let seen = got.clone();
        (got, move |u| seen.lock().unwrap().push(u))
    }

    #[test]
    fn sent_after_every_part_then_delivered() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Arc::new(Fake { parts: 2, ..Default::default() });
        install_sms_platform(fake.clone());
        let (got, updates) = recorder();
        send("+1 (555) 123-4567", "a long text", updates);
        let (id, to, body) = fake.sent.lock().unwrap()[0].clone();
        assert_eq!((to.as_str(), body.as_str()), ("+15551234567", "a long text"));
        sms_part_sent(id, None);
        sms_part_delivered(id, None);
        twinui::task::settle();
        assert!(got.lock().unwrap().is_empty(), "one part of two");
        sms_part_sent(id, None);
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [SmsUpdate::Sent { parts: 2 }]);
        sms_part_delivered(id, None);
        sms_part_delivered(id, None);
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [SmsUpdate::Sent { parts: 2 }, SmsUpdate::Delivered]);
    }

    #[test]
    fn a_failed_part_fails_it_once() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Arc::new(Fake { parts: 3, ..Default::default() });
        install_sms_platform(fake.clone());
        let (got, updates) = recorder();
        send("5551234567", "hi", updates);
        let id = fake.sent.lock().unwrap()[0].0;
        sms_part_sent(id, None);
        sms_part_sent(id, Some(SmsError::NoService));
        sms_part_sent(id, Some(SmsError::RadioOff));
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [SmsUpdate::Failed { error: SmsError::NoService }]);
    }

    #[test]
    fn reports_before_the_part_count_wait_for_it() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_sms_platform(Arc::new(Fake { parts: 1, early: true, ..Default::default() }));
        let (got, updates) = recorder();
        send("5551234567", "hi", updates);
        assert!(got.lock().unwrap().is_empty(), "never before send returns");
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [SmsUpdate::Sent { parts: 1 }]);
    }

    #[test]
    fn refused_before_sending() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Arc::new(Fake { parts: 1, ..Default::default() });
        install_sms_platform(fake.clone());
        let (got, updates) = recorder();
        send("  +  ", "hi", updates);
        let (_, updates) = recorder();
        send("123", "", updates);
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [SmsUpdate::Failed { error: SmsError::Invalid }]);
        assert!(fake.sent.lock().unwrap().is_empty());
        *PLATFORM.write().unwrap() = None;
        let (got, updates) = recorder();
        send("123", "hi", updates);
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [SmsUpdate::Failed { error: SmsError::Unavailable }]);
        assert_eq!(permission(), SmsPermission::Undetermined);
    }

    #[test]
    fn a_send_that_doesnt_start_says_why() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        // Another test's send that never ended (one still waiting for its delivery report).
        *SENDING.lock().unwrap() = None;
        struct Refuses;
        impl SmsPlatform for Refuses {
            fn permission(&self) -> SmsPermission {
                SmsPermission::Granted
            }
            fn request_permission(&self) {}
            fn send_text(&self, id: u64, _to: String, _body: String) -> u32 {
                sms_part_sent(id, Some(SmsError::Unavailable));
                0
            }
        }
        install_sms_platform(Arc::new(Refuses));
        let (got, updates) = recorder();
        send("123", "hi", updates);
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [SmsUpdate::Failed { error: SmsError::Unavailable }]);
        assert!(SENDING.lock().unwrap().as_ref().unwrap().is_empty());
    }

    #[test]
    fn numbers() {
        assert_eq!(number(" +1 555-010-0100 "), "+15550100100");
        assert_eq!(number("*#06#"), "*#06#");
        assert_eq!(number("555+1"), "5551");
        assert_eq!(number("call me"), "");
    }
}
