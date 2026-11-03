//! Hand a link to the platform: the browser for `https:`, the dialer for a phone number, the
//! messages app for a text. Each returns whether something on the phone took it.
//!
//! ```ignore
//! twinui_links::dial("911");
//! twinui_links::sms("+15551234567", "Running late");
//! twinui_links::compose_text(&["+15551234567", "+15557654321"], "Running late", |result| { … });
//! ```
//!
//! The URLs are canonical here; the adapters translate where a platform differs (Android
//! texts go through `ACTION_SENDTO` with an extra, iOS writes `sms:NUMBER&body=…`).

use std::sync::{Arc, Mutex, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// The native side: twinui-links' Kotlin and Swift implement it, and install it at startup.
#[uniffi::export(with_foreign)]
pub trait LinksPlatform: Send + Sync {
    /// Opens `url` with whatever handles it; false if nothing does. (Not `open`: UniFFI writes a
    /// Swift keyword into the C header's vtable as `` `open` ``, which clang rejects.)
    fn open_url(&self, url: String) -> bool;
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
static TEXT_ANSWER: Mutex<Option<Box<dyn FnOnce(TextResult) + Send>>> = Mutex::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_links_platform(platform: Arc<dyn LinksPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Opens `url` with the app that handles its scheme.
pub fn open(url: &str) -> bool {
    let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
    match platform {
        Some(platform) => platform.open_url(url.to_owned()),
        None => {
            log::warn!("twinui-links: no platform installed; not opening {url}");
            false
        }
    }
}

/// The dialer with `number` filled in; the user still places the call.
pub fn dial(number: &str) -> bool {
    open(&format!("tel:{}", phone(number)))
}

/// The messages app with a text to `number` started.
pub fn sms(number: &str, body: &str) -> bool {
    if body.is_empty() {
        open(&format!("sms:{}", phone(number)))
    } else {
        open(&format!("sms:{}?body={}", phone(number), percent_encode(body)))
    }
}

/// The messages app with one text started to several people (a group text where the platform
/// makes one).
pub fn sms_to(numbers: &[&str], body: &str) -> bool {
    let to: Vec<String> = numbers.iter().map(|n| phone(n)).filter(|n| !n.is_empty()).collect();
    if to.is_empty() {
        return false;
    }
    let to = to.join(";");
    if body.is_empty() { open(&format!("sms:{to}")) } else { open(&format!("sms:{to}?body={}", percent_encode(body))) }
}

/// One text to several people, in the platform's composer: iOS's message sheet (a group
/// text, and it says whether it was sent), Android's messages app. `answer` gets how it ended,
/// on the UI thread: later for iOS's sheet, but before this returns when there's nothing to
/// show (no numbers, no composer) and on Android (handed off as the app opens), so don't hold a
/// lock it takes.
pub fn compose_text(numbers: &[&str], body: &str, answer: impl FnOnce(TextResult) + Send + 'static) {
    let to: Vec<String> = numbers.iter().map(|n| phone(n).replace("%23", "#")).filter(|n| !n.is_empty()).collect();
    if to.is_empty() {
        return answer(TextResult::Failed);
    }
    *TEXT_ANSWER.lock().unwrap_or_else(PoisonError::into_inner) = Some(Box::new(answer));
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
        answer(result);
    }
}

/// The digits, `+`, `*` and `#` of a phone number; spaces and punctuation go.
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

    #[derive(Default)]
    struct Recorder(Mutex<Vec<String>>);

    impl LinksPlatform for Recorder {
        fn open_url(&self, url: String) -> bool {
            self.0.lock().unwrap().push(url);
            true
        }

        fn compose_text(&self, recipients: Vec<String>, body: String) {
            self.0.lock().unwrap().push(format!("text {} {body}", recipients.join(",")));
            links_text_finished(TextResult::Sent);
        }
    }

    #[test]
    fn canonical_urls() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let recorder = Arc::new(Recorder::default());
        install_links_platform(recorder.clone());
        assert!(dial("(555) 010-9999"));
        assert!(sms("+1 555 0100", "Running late & sorry"));
        assert!(open("https://example.com"));
        assert_eq!(
            *recorder.0.lock().unwrap(),
            ["tel:5550109999", "sms:+15550100?body=Running%20late%20%26%20sorry", "https://example.com"]
        );
    }

    #[test]
    fn a_composed_text_answers() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let recorder = Arc::new(Recorder::default());
        install_links_platform(recorder.clone());
        let got = Arc::new(Mutex::new(None));
        let seen = got.clone();
        compose_text(&["(555) 010-0001", "", "+1 555 0100"], "Help & now", move |r| *seen.lock().unwrap() = Some(r));
        assert_eq!(*got.lock().unwrap(), Some(TextResult::Sent));
        assert_eq!(recorder.0.lock().unwrap().last().unwrap(), "text 5550100001,+15550100 Help & now");
        // Nobody to text: Failed, without the composer.
        compose_text(&["", "-"], "x", move |r| assert_eq!(r, TextResult::Failed));
    }
}
