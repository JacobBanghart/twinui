//! Hand a link to the platform: the browser for `https:`, the dialer for a phone number, the
//! messages app for a text. Each returns whether something on the phone took it.
//!
//! ```ignore
//! twinui_links::dial("911");
//! twinui_links::sms("+15551234567", "Running late");
//! ```
//!
//! The URLs are canonical here; the adapters translate where a platform differs (Android
//! texts go through `ACTION_SENDTO` with an extra, iOS writes `sms:NUMBER&body=…`).

use std::sync::{Arc, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// The native side: twinui-links' Kotlin and Swift implement it, and install it at startup.
#[uniffi::export(with_foreign)]
pub trait LinksPlatform: Send + Sync {
    /// Opens `url` with whatever handles it; false if nothing does.
    fn open(&self, url: String) -> bool;
}

static PLATFORM: RwLock<Option<Arc<dyn LinksPlatform>>> = RwLock::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_links_platform(platform: Arc<dyn LinksPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Opens `url` with the app that handles its scheme.
pub fn open(url: &str) -> bool {
    let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
    match platform {
        Some(platform) => platform.open(url.to_owned()),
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

    #[derive(Default)]
    struct Recorder(Mutex<Vec<String>>);

    impl LinksPlatform for Recorder {
        fn open(&self, url: String) -> bool {
            self.0.lock().unwrap().push(url);
            true
        }
    }

    #[test]
    fn canonical_urls() {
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
}
