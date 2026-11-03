//! nijii's AnalyticsParityTest, for this app: the twinui app sends exactly the analytics events
//! spec/analytics-events.json names (tracked in src/ or by nijii-core, which it runs), and
//! names the same screens. A scan of the sources, no device.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

fn nijii() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../nijii-rust")
}

fn sources(dir: &Path) -> Vec<String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).expect("source directory").flatten() {
        let path = entry.path();
        if path.is_dir() {
            out.extend(sources(&path));
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(std::fs::read_to_string(&path).unwrap());
        }
    }
    out
}

/// The wire name of a variant: AppReady -> app_ready, Emergency_911_Called -> emergency_911_called.
fn wire(variant: &str) -> String {
    let mut out = String::new();
    let mut previous: Option<char> = None;
    for c in variant.chars() {
        if c.is_ascii_uppercase() && previous.is_some_and(|p| p.is_ascii_lowercase() || p.is_ascii_digit()) {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
        previous = Some(c);
    }
    out
}

/// Each `<prefix>Variant` in the sources, as its wire name.
fn variants(texts: &[String], prefix: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    for text in texts {
        for (at, _) in text.match_indices(prefix) {
            let rest = &text[at + prefix.len()..];
            let name: String = rest.chars().take_while(|c| c.is_ascii_alphanumeric() || *c == '_').collect();
            if name.starts_with(|c: char| c.is_ascii_uppercase()) {
                found.insert(wire(&name));
            }
        }
    }
    found
}

fn spec_events() -> BTreeSet<String> {
    let spec: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(nijii().join("spec/analytics-events.json")).unwrap()).unwrap();
    spec["events"].as_array().unwrap().iter().map(|e| e.as_str().unwrap().to_owned()).collect()
}

#[test]
fn the_app_sends_the_spec_events() {
    let events = spec_events();
    let app = variants(&sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src")), "Event::");
    let core: BTreeSet<String> = variants(&sources(&nijii().join("core/src")), "AnalyticsEvent::").into_iter().filter(|e| events.contains(e)).collect();
    let sent: BTreeSet<String> = app.union(&core).cloned().collect();
    assert_eq!(events, sent, "missing: {:?}; not in the spec: {:?}", events.difference(&sent).collect::<Vec<_>>(), sent.difference(&events).collect::<Vec<_>>());
}

#[test]
fn the_app_names_the_same_screens() {
    let mut named = BTreeSet::new();
    for text in sources(&Path::new(env!("CARGO_MANIFEST_DIR")).join("src")) {
        for prefix in ["analytics::screen(\"", "Analytics::screen(\""] {
            for (at, _) in text.match_indices(prefix) {
                let name: String = text[at + prefix.len()..].chars().take_while(|c| *c != '"').collect();
                named.insert(name);
            }
        }
    }
    assert_eq!(named, BTreeSet::from(["home".to_owned(), "settings".to_owned()]));
}
