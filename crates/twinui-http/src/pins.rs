//! Certificate pins: which keys a host's certificate chain must contain.
//!
//! The pins are the app's platform config (twinui.toml `[[http.pins]]`, which the CLI writes into
//! Android's network security config and iOS's Info.plist `NSPinnedDomains`). The platform's
//! client enforces them itself. The adapters read the same config back at startup and hand it to
//! [`install_http_pins`], so the Rust client enforces the same pins with the same meaning on each
//! platform: what a request may reach doesn't depend on the client.

// Without the `rust` feature only the platform's client enforces pins; the matching is unused.
#![cfg_attr(not(feature = "rust"), allow(dead_code))]

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{PoisonError, RwLock};

/// Which certificates of the chain a pin set's keys may match.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum PinScope {
    /// Any certificate, leaf to trust anchor: Android's `<pin-set>`.
    Chain,
    /// A CA's: an intermediate or the trust anchor (iOS's `NSPinnedCAIdentities`).
    Ca,
    /// The server's own (iOS's `NSPinnedLeafIdentities`).
    Leaf,
}

/// One domain's pins.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct PinSet {
    /// A host name, lowercase ("api.example.com"), or an address.
    pub domain: String,
    /// Its subdomains too ("eu.api.example.com").
    pub include_subdomains: bool,
    /// SHA-256 of each pinned SubjectPublicKeyInfo, base64. The chain must contain one of them.
    pub pins: Vec<String>,
    pub scope: PinScope,
    /// "YYYY-MM-DD": not enforced from that day (UTC) on, as Android's `expiration`. Empty for
    /// never (iOS has no expiry).
    pub expires: String,
}

/// Where a certificate sits in the chain the client verified.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Position {
    Leaf,
    Ca,
}

impl PinSet {
    /// Whether the chain (each certificate's place, and its key's SHA-256) has a pinned key
    /// where this set allows it.
    pub(crate) fn matches(&self, chain: &[(Position, [u8; 32])]) -> bool {
        chain.iter().any(|(position, digest)| {
            let allowed = match self.scope {
                PinScope::Chain => true,
                PinScope::Ca => *position == Position::Ca,
                PinScope::Leaf => *position == Position::Leaf,
            };
            allowed && self.pins.iter().any(|pin| pin.trim() == base64(digest))
        })
    }

    fn covers(&self, host: &str) -> bool {
        let domain = self.domain.trim_end_matches('.').to_ascii_lowercase();
        host == domain || (self.include_subdomains && host.strip_suffix(domain.as_str()).is_some_and(|rest| rest.ends_with('.')))
    }

    fn expired(&self, today: i64) -> bool {
        parse_date(&self.expires).is_some_and(|day| today >= day)
    }
}

static PINS: RwLock<Vec<PinSet>> = RwLock::new(Vec::new());
/// Counts [`install_http_pins`] calls: the Rust client starts its TLS afresh when it moves, as
/// a resumed session isn't verified again.
static GENERATION: AtomicU64 = AtomicU64::new(0);

pub(crate) fn generation() -> u64 {
    GENERATION.load(Ordering::SeqCst)
}

/// The pins the Rust client enforces. The adapters call it at startup with the platform's config;
/// tests and tools off the phone call it themselves. Replaces any pins set before.
#[uniffi::export]
pub fn install_http_pins(pins: Vec<PinSet>) {
    if !pins.is_empty() {
        let domains: Vec<&str> = pins.iter().map(|p| p.domain.as_str()).collect();
        log::info!("twinui-http: pins for {}", domains.join(", "));
    }
    *PINS.write().unwrap_or_else(PoisonError::into_inner) = pins;
    GENERATION.fetch_add(1, Ordering::SeqCst);
}

/// The pin set that applies to `host` (a name, or an address, bracketed or not) now: the most
/// specific domain that covers it, unless its pins have expired (then nothing is pinned, as on
/// Android).
pub(crate) fn for_host(host: &str) -> Option<PinSet> {
    let host = host.trim_start_matches('[').trim_end_matches(']').trim_end_matches('.').to_ascii_lowercase();
    // An address has more than one spelling, a name one.
    let host = host.parse::<std::net::IpAddr>().map_or(host, |address| address.to_string());
    let pins = PINS.read().unwrap_or_else(PoisonError::into_inner);
    let best = pins.iter().filter(|set| set.covers(&host)).max_by_key(|set| set.domain.len())?;
    (!best.expired(today())).then(|| best.clone())
}

/// Days since 1970-01-01, UTC.
fn today() -> i64 {
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    (seconds / 86_400) as i64
}

/// "YYYY-MM-DD" as days since 1970-01-01.
fn parse_date(date: &str) -> Option<i64> {
    let mut parts = date.trim().splitn(3, '-').map(|p| p.parse::<i64>().ok());
    let (y, m, d) = (parts.next()??, parts.next()??, parts.next()??);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Howard Hinnant's days_from_civil.
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    Some(era * 146_097 + doe - 719_468)
}

/// Standard base64, padded: how pins are written.
pub(crate) fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16) | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8) | u32::from(*chunk.get(2).unwrap_or(&0));
        for i in 0..4 {
            if i <= chunk.len() {
                out.push(ALPHABET[(n >> (18 - 6 * i) & 63) as usize] as char);
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set(domain: &str, include_subdomains: bool, expires: &str) -> PinSet {
        PinSet { domain: domain.into(), include_subdomains, pins: vec![base64(&[7; 32])], scope: PinScope::Chain, expires: expires.into() }
    }

    #[test]
    fn base64_as_openssl_writes_it() {
        assert_eq!(base64(b""), "");
        assert_eq!(base64(b"f"), "Zg==");
        assert_eq!(base64(b"fo"), "Zm8=");
        assert_eq!(base64(b"foobar"), "Zm9vYmFy");
        assert_eq!(base64(&[0xff; 32]).len(), 44);
    }

    #[test]
    fn dates_count_days() {
        assert_eq!(parse_date("1970-01-01"), Some(0));
        assert_eq!(parse_date("2000-03-01"), Some(11_017));
        assert_eq!(parse_date("2026-11-03"), Some(20_760));
        assert_eq!(parse_date(""), None);
        assert_eq!(parse_date("2026-13-01"), None);
    }

    #[test]
    fn the_most_specific_domain_applies() {
        let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let mut wide = set("example.com", true, "");
        wide.pins = vec!["wide".into()];
        let exact = set("api.example.com", false, "");
        install_http_pins(vec![wide, exact]);
        assert_eq!(for_host("API.example.com.").unwrap().domain, "api.example.com");
        assert_eq!(for_host("eu.example.com").unwrap().pins, ["wide"]);
        assert_eq!(for_host("example.com").unwrap().pins, ["wide"]);
        assert!(for_host("eu.api.example.com").unwrap().pins == ["wide"], "api's pins don't cover its subdomains");
        assert!(for_host("notexample.com").is_none());
        install_http_pins(Vec::new());
    }

    #[test]
    fn expired_pins_pin_nothing() {
        let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_http_pins(vec![set("old.example", false, "2020-01-01"), set("new.example", false, "2999-01-01")]);
        assert!(for_host("old.example").is_none());
        assert!(for_host("new.example").is_some());
        install_http_pins(Vec::new());
    }

    #[test]
    fn a_scope_limits_where_a_key_may_be() {
        let digest = [7; 32];
        let mut pins = set("example.com", false, "");
        assert!(pins.matches(&[(Position::Leaf, [1; 32]), (Position::Ca, digest)]));
        pins.scope = PinScope::Leaf;
        assert!(!pins.matches(&[(Position::Leaf, [1; 32]), (Position::Ca, digest)]));
        assert!(pins.matches(&[(Position::Leaf, digest)]));
        pins.scope = PinScope::Ca;
        assert!(!pins.matches(&[(Position::Leaf, digest)]));
        assert!(!pins.matches(&[]));
    }
}
