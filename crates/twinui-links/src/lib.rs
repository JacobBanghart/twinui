//! Hand a link to the platform: the browser for `https:`, the dialer for a phone number, the
//! messages app for a text. Each answers whether something on the phone took it, on the UI thread
//! and outside any action, so the answer may update a screen. Only the phone knows: iOS says once
//! it has tried, and an iPad has no dialer.
//!
//! ```ignore
//! twinui_links::dial("+15550100100", |opened| if !opened { … });
//! twinui_links::sms("+15551234567", "Running late", |_| ());
//! twinui_links::compose_text(&["+15551234567", "+15557654321"], "Running late", |result| { … });
//! ```
//!
//! The URLs are canonical here; the adapters translate where a platform differs (Android
//! texts go through `ACTION_SENDTO` with an extra, iOS writes `sms:NUMBER&body=…`).

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// The native side: twinui-links' Kotlin and Swift implement it, and install it at startup.
#[uniffi::export(with_foreign)]
pub trait LinksPlatform: Send + Sync {
    /// Opens `url` with whatever handles it; whether anything did comes back through
    /// [`links_open_finished`] with `id`. (Not `open`: UniFFI writes a Swift keyword into the C
    /// header's vtable as `` `open` ``, which clang rejects.)
    fn open_url(&self, id: u64, url: String);
    /// The platform's text composer, to `recipients` with `body` written; the answer comes back
    /// through [`links_text_finished`].
    fn compose_text(&self, recipients: Vec<String>, body: String);
}

/// How a text from [`compose_text`] ended.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq)]
pub enum TextResult {
    Sent,
    Cancelled,
    Failed,
    /// The phone can't send texts.
    Unavailable,
    /// Handed to the messages app, which doesn't say what happened (Android).
    HandedOff,
}

static PLATFORM: RwLock<Option<Arc<dyn LinksPlatform>>> = RwLock::new(None);
/// The answer of the composer that's showing.
static TEXT_ANSWER: Mutex<Option<Box<dyn FnOnce(TextResult) + Send>>> = Mutex::new(None);
/// What's waiting to hear whether its link opened.
static OPENING: Mutex<Option<HashMap<u64, Box<dyn FnOnce(bool) + Send>>>> = Mutex::new(None);
static NEXT_OPEN: AtomicU64 = AtomicU64::new(1);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_links_platform(platform: Arc<dyn LinksPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Opens `url` with the app that handles its scheme; `answer` gets whether one took it.
pub fn open(url: &str, answer: impl FnOnce(bool) + Send + 'static) {
    let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
    let Some(platform) = platform else {
        log::warn!("twinui-links: no platform installed; not opening {url}");
        return twinui::task::on_main(move || answer(false));
    };
    let id = NEXT_OPEN.fetch_add(1, Ordering::SeqCst);
    OPENING.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default().insert(id, Box::new(answer));
    platform.open_url(id, url.to_owned());
}

/// The native adapter, with whether the link in [`LinksPlatform::open_url`] opened.
#[uniffi::export]
pub fn links_open_finished(id: u64, opened: bool) {
    let answer = OPENING.lock().unwrap_or_else(PoisonError::into_inner).as_mut().and_then(|waiting| waiting.remove(&id));
    if let Some(answer) = answer {
        twinui::task::on_main(move || answer(opened));
    }
}

/// The dialer with `number` filled in; the user still places the call. A `,` (a pause) and a `;`
/// (wait for the user) stay in, as RFC 3966's dialer extensions, so an extension after the
/// number (`"+15550100100,,123"`) reaches the dialer; both dialers then send it as tones once
/// the call connects.
pub fn dial(number: &str, answer: impl FnOnce(bool) + Send + 'static) {
    let dialed: String = number.chars().filter(|c| c.is_ascii_digit() || matches!(c, '+' | '*' | '#' | ',' | ';')).collect();
    open(&format!("tel:{}", dialed.replace('#', "%23")), answer);
}

/// The messages app with a text to `number` started.
pub fn sms(number: &str, body: &str, answer: impl FnOnce(bool) + Send + 'static) {
    if body.is_empty() {
        open(&format!("sms:{}", phone(number)), answer);
    } else {
        open(&format!("sms:{}?body={}", phone(number), percent_encode(body)), answer);
    }
}

/// The messages app with one text started to several people (a group text where the platform
/// makes one).
pub fn sms_to(numbers: &[&str], body: &str, answer: impl FnOnce(bool) + Send + 'static) {
    let to: Vec<String> = numbers.iter().map(|n| phone(n)).filter(|n| !n.is_empty()).collect();
    if to.is_empty() {
        return twinui::task::on_main(move || answer(false));
    }
    let to = to.join(";");
    if body.is_empty() {
        open(&format!("sms:{to}"), answer);
    } else {
        open(&format!("sms:{to}?body={}", percent_encode(body)), answer);
    }
}

/// One text to several people, in the platform's composer: iOS's message sheet (a group
/// text, and it says whether it was sent), Android's messages app. `answer` gets how it ended,
/// on the UI thread and outside any action, never before this returns. One composer at a time:
/// while one is showing (a double tap), this shows nothing and answers [`TextResult::Cancelled`];
/// the composer that's up keeps its answer.
pub fn compose_text(numbers: &[&str], body: &str, answer: impl FnOnce(TextResult) + Send + 'static) {
    let to: Vec<String> = numbers.iter().map(|n| phone(n).replace("%23", "#")).filter(|n| !n.is_empty()).collect();
    if to.is_empty() {
        return twinui::task::on_main(move || answer(TextResult::Failed));
    }
    {
        let mut waiting = TEXT_ANSWER.lock().unwrap_or_else(PoisonError::into_inner);
        if waiting.is_some() {
            log::warn!("twinui-links: a composer is showing already; this text answers Cancelled");
            return twinui::task::on_main(move || answer(TextResult::Cancelled));
        }
        *waiting = Some(Box::new(answer));
    }
    let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
    match platform {
        Some(platform) => platform.compose_text(to, body.to_owned()),
        None => {
            log::warn!("twinui-links: no platform installed; not texting");
            links_text_finished(TextResult::Unavailable);
        }
    }
}

/// The native adapter, when the composer is done.
#[uniffi::export]
pub fn links_text_finished(result: TextResult) {
    let answer = TEXT_ANSWER.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(answer) = answer {
        twinui::task::on_main(move || answer(result));
    }
}

/// The digits, `+`, `*` and `#` of a phone number; spaces and punctuation go (a texted number
/// has no pauses: `;` separates recipients).
fn phone(number: &str) -> String {
    number.chars().filter(|c| c.is_ascii_digit() || matches!(c, '+' | '*' | '#')).collect::<String>().replace('#', "%23")
}

fn percent_encode(text: &str) -> String {
    let mut out = String::new();
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => out.push(byte as char),
            _ => out.push_str(&format!("%{byte:02X}")),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    /// The platform is global: one test at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    /// Answers as iOS does: after the call that asked has returned, from another thread.
    #[derive(Default)]
    struct Recorder {
        seen: Mutex<Vec<String>>,
        /// What the phone says about each link; nothing set: it opened.
        refuses: bool,
        /// The composer stays up until the test answers, as with a person writing.
        composing: bool,
    }

    impl LinksPlatform for Recorder {
        fn open_url(&self, id: u64, url: String) {
            self.seen.lock().unwrap().push(url);
            let opened = !self.refuses;
            std::thread::spawn(move || links_open_finished(id, opened));
        }

        fn compose_text(&self, recipients: Vec<String>, body: String) {
            self.seen.lock().unwrap().push(format!("text {} {body}", recipients.join(",")));
            if !self.composing {
                links_text_finished(TextResult::Sent);
            }
        }
    }

    fn opened(open: impl FnOnce(Box<dyn FnOnce(bool) + Send>)) -> Option<bool> {
        let got = Arc::new(Mutex::new(None));
        let seen = got.clone();
        open(Box::new(move |opened| *seen.lock().unwrap() = Some(opened)));
        std::thread::sleep(std::time::Duration::from_millis(20));
        twinui::task::settle();
        let answer = *got.lock().unwrap();
        answer
    }

    #[test]
    fn canonical_urls() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let recorder = Arc::new(Recorder::default());
        install_links_platform(recorder.clone());
        assert_eq!(opened(|a| dial("(555) 010-9999", a)), Some(true));
        assert_eq!(opened(|a| sms("+1 555 0100", "Running late & sorry", a)), Some(true));
        assert_eq!(opened(|a| open("https://example.com", a)), Some(true));
        assert_eq!(opened(|a| dial("+1 (555) 010-0100,,123;4#", a)), Some(true));
        assert_eq!(
            *recorder.seen.lock().unwrap(),
            ["tel:5550109999", "sms:+15550100?body=Running%20late%20%26%20sorry", "https://example.com", "tel:+15550100100,,123;4%23"]
        );
    }

    /// An iPad has no dialer, and says so only once it has tried: the call that dials has
    /// long returned by then, so the fallback has to hang on the answer.
    #[test]
    fn the_answer_is_the_phones_not_a_guess() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_links_platform(Arc::new(Recorder { refuses: true, ..Recorder::default() }));
        assert_eq!(opened(|a| dial("+15550100100", a)), Some(false));
        assert_eq!(opened(|a| sms_to(&["", "-"], "x", a)), Some(false), "nobody to text");
    }

    /// An action can start one and update its own screen with the answer.
    #[test]
    fn answers_wait_for_the_action_to_end() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_links_platform(Arc::new(Recorder::default()));
        let got = Arc::new(Mutex::new(None));
        let seen = got.clone();
        compose_text(&["5550100"], "x", move |r| *seen.lock().unwrap() = Some(r));
        assert_eq!(*got.lock().unwrap(), None, "the platform finished at once; the answer waits");
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), Some(TextResult::Sent));
    }

    #[test]
    fn a_composed_text_answers() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let recorder = Arc::new(Recorder::default());
        install_links_platform(recorder.clone());
        let got = Arc::new(Mutex::new(None));
        let seen = got.clone();
        compose_text(&["(555) 010-0001", "", "+1 555 0100"], "Help & now", move |r| *seen.lock().unwrap() = Some(r));
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), Some(TextResult::Sent));
        assert_eq!(recorder.seen.lock().unwrap().last().unwrap(), "text 5550100001,+15550100 Help & now");
        // Nobody to text: Failed, without the composer.
        let seen = got.clone();
        compose_text(&["", "-"], "x", move |r| *seen.lock().unwrap() = Some(r));
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), Some(TextResult::Failed));
    }

    /// A double tap on "text everyone": one composer; the second answers Cancelled, and the
    /// first gets how the composer ended.
    #[test]
    fn a_second_text_while_one_composes_is_cancelled() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let recorder = Arc::new(Recorder { composing: true, ..Recorder::default() });
        install_links_platform(recorder.clone());
        let got = Arc::new(Mutex::new(Vec::new()));
        let (first, second) = (got.clone(), got.clone());
        compose_text(&["5550100"], "first", move |r| first.lock().unwrap().push(("first", r)));
        compose_text(&["5550100"], "second", move |r| second.lock().unwrap().push(("second", r)));
        assert_eq!(*recorder.seen.lock().unwrap(), ["text 5550100 first"], "one composer");
        assert!(got.lock().unwrap().is_empty(), "never before compose_text returns");
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [("second", TextResult::Cancelled)]);

        links_text_finished(TextResult::Sent);
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [("second", TextResult::Cancelled), ("first", TextResult::Sent)]);

        // Answered: the next text shows the composer again.
        let third = got.clone();
        compose_text(&["5550100"], "third", move |r| third.lock().unwrap().push(("third", r)));
        links_text_finished(TextResult::Failed);
        twinui::task::settle();
        assert_eq!(recorder.seen.lock().unwrap().len(), 2);
        assert_eq!(got.lock().unwrap().last(), Some(&("third", TextResult::Failed)));
    }
}
