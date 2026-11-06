//! Certificate pins: twinui.toml's `[[http.pins]]`, written into each platform's own config so
//! its HTTP client enforces them (Android's network security config, iOS's Info.plist
//! `NSPinnedDomains`). twinui-http's adapters read the same config back at startup for the Rust
//! client.
//!
//! ```toml
//! [[http.pins]]
//! domain = "api.example.com"
//! include-subdomains = false
//! # Not enforced from this day on (Android); left out of iOS builds made after it.
//! expires = 2027-06-01
//! # SHA-256 of the SubjectPublicKeyInfo, base64, of a CA in the chain (an intermediate or the
//! # root): at least two, the second a backup. Or `leaf = […]` for the server's own key.
//! ca = ["…", "…"]
//! ```

use serde::Deserialize;

use crate::util::xml;

/// The command that prints a certificate's pin, for the messages.
const HOW: &str = "openssl x509 -in cert.pem -pubkey -noout | openssl pkey -pubin -outform der | openssl dgst -sha256 -binary | base64";

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct Entry {
    domain: String,
    #[serde(default)]
    include_subdomains: bool,
    expires: Option<toml::Value>,
    #[serde(default)]
    ca: Vec<String>,
    #[serde(default)]
    leaf: Vec<String>,
}

/// One domain's pins, checked.
#[derive(Debug, Clone, PartialEq)]
pub struct Pins {
    pub domain: String,
    pub include_subdomains: bool,
    /// "YYYY-MM-DD", if set.
    pub expires: Option<String>,
    /// The pins are for the leaf's key (iOS's NSPinnedLeafIdentities), not a CA's.
    pub leaf: bool,
    pub pins: Vec<String>,
    /// The expiry has passed: Android ignores them, iOS builds leave them out.
    pub expired: bool,
}

/// The app's pins from its twinui.toml `[http]` section: errors for anything Android or iOS would
/// refuse or misread, and warnings (printed) for expiries that are missing or past.
pub fn load(sections: &std::collections::BTreeMap<String, toml::Table>) -> Result<Vec<Pins>, String> {
    // A misspelling would be an app that thinks it's pinned and isn't.
    if let Some(key) = sections.get("http").and_then(|http| http.keys().find(|key| *key != "pins")) {
        return Err(format!("twinui.toml: [http] has no `{key}`: certificate pins are `[[http.pins]]`, and there's nothing else in it"));
    }
    let Some(value) = sections.get("http").and_then(|http| http.get("pins")) else { return Ok(Vec::new()) };
    let (pins, warnings) = check(value.clone(), today())?;
    for warning in warnings {
        eprintln!("twinui: warning: {warning}");
    }
    Ok(pins)
}

/// [`load`]'s work, on a given day (days since 1970-01-01): the pins and the warnings.
fn check(value: toml::Value, today: i64) -> Result<(Vec<Pins>, Vec<String>), String> {
    let entries: Vec<Entry> = value
        .try_into()
        .map_err(|e: toml::de::Error| format!("twinui.toml: [[http.pins]]: {}", e.message()))?;
    let mut pins: Vec<Pins> = Vec::new();
    let mut warnings = Vec::new();
    for entry in entries {
        let domain = entry.domain.trim().trim_end_matches('.').to_ascii_lowercase();
        let at = format!("twinui.toml: [[http.pins]] for \"{}\"", entry.domain);
        if domain.is_empty() || domain.contains(['/', ':', '*', ' ']) || !domain.contains('.') {
            return Err(format!(
                "{at}: `domain` is a host name, like \"api.example.com\" (no scheme, port, path or wildcard; `include-subdomains = true` covers subdomains)"
            ));
        }
        if pins.iter().any(|p| p.domain == domain) {
            return Err(format!("{at}: the domain is pinned twice; put its pins in one entry"));
        }
        let (leaf, keys) = match (entry.ca.is_empty(), entry.leaf.is_empty()) {
            (false, true) => (false, entry.ca),
            (true, false) => (true, entry.leaf),
            (true, true) => return Err(format!("{at}: no pins: `ca = [\"…\", \"…\"]` (a CA's key in the chain) or `leaf = […]` (the server's own); each is `{HOW}`")),
            // iOS would need both a CA and the leaf to match; Android, either.
            (false, false) => return Err(format!("{at}: `ca` or `leaf`, not both: iOS would require a match in each, and Android in either")),
        };
        for key in &keys {
            if decode_base64(key.trim()).is_none_or(|bytes| bytes.len() != 32) {
                return Err(format!("{at}: \"{key}\" isn't a pin: a pin is the base64 SHA-256 (44 characters) of a key's SubjectPublicKeyInfo, as `{HOW}` prints it"));
            }
        }
        let mut unique = keys.iter().map(|k| k.trim()).collect::<Vec<_>>();
        unique.sort();
        unique.dedup();
        if unique.len() < 2 {
            return Err(format!(
                "{at}: one pin, and no backup: when that key changes, every installed copy of the app stops reaching {domain}. Pin a second key too (another CA the server may move to, or a spare key held offline)"
            ));
        }
        let expires = match &entry.expires {
            None => None,
            Some(toml::Value::Datetime(date)) if date.date.is_some() && date.time.is_none() => {
                let d = date.date.unwrap();
                Some(format!("{:04}-{:02}-{:02}", d.year, d.month, d.day))
            }
            Some(toml::Value::String(text)) if parse_date(text).is_some() => Some(text.trim().to_owned()),
            Some(other) => return Err(format!("{at}: `expires` is a date, like `expires = 2027-06-01`, not {other}")),
        };
        let expired = expires.as_deref().and_then(parse_date).is_some_and(|day| today >= day);
        match &expires {
            None => warnings.push(format!(
                "{at} have no `expires`: pins are enforced until the app is updated, and a phone that never updates it can't reach {domain} once the keys change. Set `expires = YYYY-MM-DD` (Android stops enforcing them then; iOS has no expiry)"
            )),
            Some(date) if expired => warnings.push(format!(
                "{at} expired on {date}: Android doesn't enforce them, and they're left out of the iOS app (which has no expiry). Renew them or remove the entry"
            )),
            Some(_) => {}
        }
        pins.push(Pins { domain, include_subdomains: entry.include_subdomains, expires, leaf, pins: keys.iter().map(|k| k.trim().to_owned()).collect(), expired });
    }
    Ok((pins, warnings))
}

/// The network security config's name in res/xml (twinui-http's adapter looks it up by it).
pub const ANDROID_CONFIG: &str = "twinui_network_security";

/// `res/xml/twinui_network_security.xml`: one `<domain-config>` per domain, then what the
/// capabilities add (`extra`: twinui-http's for the platform verifier's revocation checks, when
/// that feature is on, whose library declared a config this one replaces). Everything else
/// (cleartext, trust anchors) is inherited from the platform's defaults.
pub fn android_config(pins: &[Pins], extra: &[(String, String)]) -> Result<String, String> {
    for (source, fragment) in extra {
        // Android refuses a config that names a domain twice.
        if let Some(p) = pins.iter().find(|p| fragment.contains(&format!(">{}</domain>", p.domain))) {
            return Err(format!("twinui.toml: [[http.pins]] for \"{}\": {source} already configures that domain in the network security config", p.domain));
        }
    }
    let domains: String = pins
        .iter()
        .map(|p| {
            let expiration = p.expires.as_ref().map_or(String::new(), |date| format!(" expiration=\"{}\"", xml(date)));
            let keys: String = p.pins.iter().map(|k| format!("            <pin digest=\"SHA-256\">{}</pin>\n", xml(k))).collect();
            format!(
                "    <domain-config>\n        <domain includeSubdomains=\"{}\">{}</domain>\n        <pin-set{expiration}>\n{keys}        </pin-set>\n    </domain-config>\n",
                p.include_subdomains,
                xml(&p.domain)
            )
        })
        .collect();
    let extra: String = extra.iter().map(|(source, fragment)| format!("    <!-- From {source}. -->\n{}\n", fragment.trim_end())).collect();
    Ok(format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<!-- Generated by twinui from twinui.toml [[http.pins]]. Do not edit. -->\n<network-security-config>\n{domains}{extra}</network-security-config>\n"
    ))
}

/// The elements inside a capability's `android/network-security.xml` (its root element, after
/// any comments ahead of it).
pub fn fragment(document: &str) -> Option<&str> {
    let mut from = 0;
    while let Some(comment) = document[from..].find("<!--").map(|at| from + at) {
        if document[..comment].contains("<network-security-config") {
            break;
        }
        from = comment + document[comment..].find("-->")? + 3;
    }
    let start = from + document[from..].find("<network-security-config>")? + "<network-security-config>".len();
    let end = document.rfind("</network-security-config>")?;
    (start <= end).then(|| document[start..end].trim_matches('\n'))
}

/// Info.plist's `NSAppTransportSecurity` (its keys, for a partial Info.plist), or None when
/// there's nothing to pin: expired pins are left out, since iOS would enforce them forever.
pub fn ios_keys(pins: &[Pins]) -> Option<String> {
    let live: Vec<&Pins> = pins.iter().filter(|p| !p.expired).collect();
    if live.is_empty() {
        return None;
    }
    let domains: String = live
        .iter()
        .map(|p| {
            let kind = if p.leaf { "NSPinnedLeafIdentities" } else { "NSPinnedCAIdentities" };
            let keys: String = p
                .pins
                .iter()
                .map(|k| format!("                    <dict>\n                        <key>SPKI-SHA256-BASE64</key>\n                        <string>{}</string>\n                    </dict>\n", xml(k)))
                .collect();
            format!(
                "            <key>{}</key>\n            <dict>\n                <key>NSIncludesSubdomains</key>\n                <{}/>\n                <key>{kind}</key>\n                <array>\n{keys}                </array>\n            </dict>\n",
                xml(&p.domain),
                p.include_subdomains
            )
        })
        .collect();
    Some(format!("    <key>NSAppTransportSecurity</key>\n    <dict>\n        <key>NSPinnedDomains</key>\n        <dict>\n{domains}        </dict>\n    </dict>\n"))
}

/// Days since 1970-01-01, UTC.
fn today() -> i64 {
    let seconds = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    (seconds / 86_400) as i64
}

/// "YYYY-MM-DD" as days since 1970-01-01 (Howard Hinnant's days_from_civil).
fn parse_date(date: &str) -> Option<i64> {
    let date = date.trim();
    let mut parts = date.splitn(3, '-');
    let (y, m, d) = (parts.next()?, parts.next()?, parts.next()?);
    if y.len() != 4 || m.len() != 2 || d.len() != 2 {
        return None;
    }
    let (y, m, d): (i64, i64, i64) = (y.parse().ok()?, m.parse().ok()?, d.parse().ok()?);
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + d - 1;
    Some(era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468)
}

/// Standard base64 (padded), or None.
fn decode_base64(text: &str) -> Option<Vec<u8>> {
    if !text.len().is_multiple_of(4) {
        return None;
    }
    let value = |c: u8| match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' => Some(62),
        b'/' => Some(63),
        _ => None,
    };
    let mut out = Vec::new();
    for chunk in text.as_bytes().chunks(4) {
        let pad = chunk.iter().rev().take_while(|&&c| c == b'=').count();
        if pad > 2 || chunk[..4 - pad].contains(&b'=') {
            return None;
        }
        let mut n = 0u32;
        for &c in &chunk[..4 - pad] {
            n = (n << 6) | u32::from(value(c)?);
        }
        n <<= 6 * pad as u32;
        out.extend_from_slice(&n.to_be_bytes()[1..4 - pad]);
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: &str = "mEflZT5enoR1FuXLgYYGqnVEoZvmf9c2bVBpiOjYQ0c=";
    const B: &str = "hxqRlPTu1bMS/0DITB1SSu0vd4u/8l8TjPgfaAp63Gc=";
    /// 2026-11-03.
    const TODAY: i64 = 20_760;

    fn pins(toml: &str) -> Result<(Vec<Pins>, Vec<String>), String> {
        let table: toml::Table = toml::from_str(toml).unwrap();
        check(table["http"]["pins"].clone(), TODAY)
    }

    fn sections(toml: &str) -> std::collections::BTreeMap<String, toml::Table> {
        let table: toml::Table = toml::from_str(toml).unwrap();
        table.into_iter().map(|(name, value)| (name, value.as_table().unwrap().clone())).collect()
    }

    /// An app that thinks it's pinned and isn't is worse than one that knows it isn't.
    #[test]
    fn a_misspelled_http_key_is_an_error_not_zero_pins() {
        let error = load(&sections(&format!("[[http.pin]]\ndomain = \"example.com\"\nca = [\"{A}\", \"{B}\"]\n"))).unwrap_err();
        assert!(error.contains("`pin`") && error.contains("[[http.pins]]"), "{error}");
        assert!(load(&sections("[http]\npinned = true\n")).unwrap_err().contains("`pinned`"));
        assert_eq!(load(&sections("[notifications]\nongoing-reason = \"x\"\n")), Ok(Vec::new()));
        let (right, _) = pins(&format!("[[http.pins]]\ndomain = \"example.com\"\nexpires = 2999-01-01\nca = [\"{A}\", \"{B}\"]\n")).unwrap();
        assert_eq!(load(&sections(&format!("[[http.pins]]\ndomain = \"example.com\"\nexpires = 2999-01-01\nca = [\"{A}\", \"{B}\"]\n"))), Ok(right));
    }

    #[test]
    fn a_domain_with_two_pins_and_an_expiry() {
        let (pins, warnings) = pins(&format!(
            "[[http.pins]]\ndomain = \"API.example.com\"\ninclude-subdomains = true\nexpires = 2027-06-01\nca = [\"{A}\", \"{B}\"]\n"
        ))
        .unwrap();
        assert!(warnings.is_empty(), "{warnings:?}");
        assert_eq!(pins, [Pins { domain: "api.example.com".into(), include_subdomains: true, expires: Some("2027-06-01".into()), leaf: false, pins: vec![A.into(), B.into()], expired: false }]);

        let android = android_config(&pins, &[]).unwrap();
        assert!(android.contains("<domain includeSubdomains=\"true\">api.example.com</domain>"), "{android}");
        assert!(android.contains("<pin-set expiration=\"2027-06-01\">"), "{android}");
        assert!(android.contains(&format!("<pin digest=\"SHA-256\">{A}</pin>")), "{android}");

        let ios = ios_keys(&pins).unwrap();
        assert!(ios.contains("<key>NSPinnedDomains</key>"), "{ios}");
        assert!(ios.contains("<key>api.example.com</key>"), "{ios}");
        assert!(ios.contains("<key>NSIncludesSubdomains</key>\n                <true/>"), "{ios}");
        assert!(ios.contains("<key>NSPinnedCAIdentities</key>"), "{ios}");
        assert!(ios.contains(&format!("<key>SPKI-SHA256-BASE64</key>\n                        <string>{B}</string>")), "{ios}");
    }

    #[test]
    fn leaf_pins_and_a_string_date() {
        let (pins, _) = pins(&format!("[[http.pins]]\ndomain = \"example.com\"\nexpires = \"2027-01-31\"\nleaf = [\"{A}\", \"{B}\"]\n")).unwrap();
        assert!(pins[0].leaf);
        assert_eq!(pins[0].expires.as_deref(), Some("2027-01-31"));
        assert!(ios_keys(&pins).unwrap().contains("NSPinnedLeafIdentities"));
    }

    #[test]
    fn missing_and_past_expiries_warn() {
        let (_, warnings) = pins(&format!("[[http.pins]]\ndomain = \"example.com\"\nca = [\"{A}\", \"{B}\"]\n")).unwrap();
        assert!(warnings.len() == 1 && warnings[0].contains("no `expires`"), "{warnings:?}");

        let (pins, warnings) = pins(&format!("[[http.pins]]\ndomain = \"example.com\"\nexpires = 2026-11-03\nca = [\"{A}\", \"{B}\"]\n")).unwrap();
        assert!(warnings.len() == 1 && warnings[0].contains("expired on 2026-11-03"), "{warnings:?}");
        assert!(pins[0].expired);
        // Android ignores them itself; iOS would enforce them forever.
        assert!(android_config(&pins, &[]).unwrap().contains("expiration=\"2026-11-03\""));
        assert_eq!(ios_keys(&pins), None);
    }

    #[test]
    fn what_the_platforms_would_refuse_is_an_error() {
        let error = |toml: String| pins(&toml).unwrap_err();
        let one = error(format!("[[http.pins]]\ndomain = \"example.com\"\nca = [\"{A}\"]\n"));
        assert!(one.contains("no backup"), "{one}");
        let same = error(format!("[[http.pins]]\ndomain = \"example.com\"\nca = [\"{A}\", \"{A}\"]\n"));
        assert!(same.contains("no backup"), "{same}");
        let hex = error(format!("[[http.pins]]\ndomain = \"example.com\"\nca = [\"{A}\", \"98477d...\"]\n"));
        assert!(hex.contains("isn't a pin") && hex.contains("openssl"), "{hex}");
        let sha1 = error(format!("[[http.pins]]\ndomain = \"example.com\"\nca = [\"{A}\", \"2fmP4ZUhgZoYZwvbPQwNAWDnqoQ=\"]\n"));
        assert!(sha1.contains("isn't a pin"), "{sha1}");
        let url = error(format!("[[http.pins]]\ndomain = \"https://example.com/\"\nca = [\"{A}\", \"{B}\"]\n"));
        assert!(url.contains("host name"), "{url}");
        let both = error(format!("[[http.pins]]\ndomain = \"example.com\"\nca = [\"{A}\", \"{B}\"]\nleaf = [\"{A}\", \"{B}\"]\n"));
        assert!(both.contains("not both"), "{both}");
        let none = error("[[http.pins]]\ndomain = \"example.com\"\n".into());
        assert!(none.contains("no pins"), "{none}");
        let twice = error(format!("[[http.pins]]\ndomain = \"example.com\"\nca = [\"{A}\", \"{B}\"]\n[[http.pins]]\ndomain = \"Example.com\"\nca = [\"{A}\", \"{B}\"]\n"));
        assert!(twice.contains("pinned twice"), "{twice}");
        let date = error(format!("[[http.pins]]\ndomain = \"example.com\"\nexpires = \"next year\"\nca = [\"{A}\", \"{B}\"]\n"));
        assert!(date.contains("is a date"), "{date}");
        let typo = error(format!("[[http.pins]]\ndomain = \"example.com\"\nsubdomains = true\nca = [\"{A}\", \"{B}\"]\n"));
        assert!(typo.contains("subdomains"), "{typo}");
    }

    #[test]
    fn capabilities_add_to_the_android_config() {
        let (pinned, _) = pins(&format!("[[http.pins]]\ndomain = \"example.com\"\nexpires = 2027-01-01\nca = [\"{A}\", \"{B}\"]\n")).unwrap();
        let document = "<?xml version=\"1.0\"?>\n<!-- about the <network-security-config> -->\n<network-security-config>\n  <domain-config cleartextTrafficPermitted=\"true\">\n    <domain>crl.example.org</domain>\n  </domain-config>\n</network-security-config>\n";
        let extra = fragment(document).unwrap().to_owned();
        assert!(extra.starts_with("  <domain-config") && extra.ends_with("</domain-config>"), "{extra:?}");
        let config = android_config(&pinned, &[("twinui-http".into(), extra.clone())]).unwrap();
        assert!(config.contains("    <!-- From twinui-http. -->\n  <domain-config cleartextTrafficPermitted=\"true\">"), "{config}");
        assert!(config.find("example.com").unwrap() < config.find("crl.example.org").unwrap());
        let (clash, _) = pins(&format!("[[http.pins]]\ndomain = \"crl.example.org\"\nexpires = 2027-01-01\nca = [\"{A}\", \"{B}\"]\n")).unwrap();
        assert!(android_config(&clash, &[("twinui-http".into(), extra)]).unwrap_err().contains("already configures"));
    }

    #[test]
    fn base64_and_dates() {
        assert_eq!(decode_base64(A).map(|b| b.len()), Some(32));
        assert_eq!(decode_base64("Zm9vYg==").as_deref(), Some(&b"foob"[..]));
        assert_eq!(decode_base64("Zm9vYmE=").as_deref(), Some(&b"fooba"[..]));
        assert_eq!(decode_base64("Zm9v").as_deref(), Some(&b"foo"[..]));
        assert_eq!(decode_base64("Zm9=v"), None);
        assert_eq!(decode_base64("Zm9"), None);
        assert_eq!(parse_date("2026-11-03"), Some(TODAY));
        assert_eq!(parse_date("1970-01-01"), Some(0));
        assert_eq!(parse_date("2026-11-3"), None);
    }
}
