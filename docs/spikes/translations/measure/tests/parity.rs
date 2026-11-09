//! Every message in the catalog (CATALOG_JSON), en and es, formatted the current way (i18next JSON) and
//! as Fluent after json2ftl.py: the same words, with each placeholder filled and `count` at
//! 0, 1, 2 and 5. What Maestro's `text:` matches can't change by switching formats.
#![cfg(all(feature = "json", feature = "fluent"))]

use i18n_size::{fluent, json};
use std::collections::BTreeSet;

fn keys(v: &serde_json::Value, p: &str, out: &mut BTreeSet<String>) {
    if let Some(o) = v.as_object() {
        for (k, v) in o {
            if v.is_object() { keys(v, &format!("{p}{k}."), out) } else { out.insert(format!("{p}{k}")); }
        }
    }
}

fn raw<'a>(v: &'a serde_json::Value, key: &str) -> &'a str {
    key.split('.').fold(v, |v, k| &v[k]).as_str().unwrap_or("")
}

#[test]
fn every_message_reads_the_same_in_fluent() {
    let root = std::path::PathBuf::from(env!("CATALOG_JSON"));
    let mut checked = 0;
    let mut differ = vec![];
    for locale in ["en", "es"] {
        for f in std::fs::read_dir(root.join(locale)).unwrap().flatten() {
            let ns = f.path().file_stem().unwrap().to_string_lossy().into_owned();
            let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(f.path()).unwrap()).unwrap();
            let mut all = BTreeSet::new();
            keys(&v, "", &mut all);
            let bases: BTreeSet<String> = all.iter().map(|k| k.trim_end_matches("_one").trim_end_matches("_other").to_string()).collect();
            for key in bases {
                let template = all.iter().find(|k| k.starts_with(&key)).unwrap();
                // Every {{name}} the message's forms have, but `count`, which goes on its own.
                let names: BTreeSet<String> = all.iter().filter(|k| k.starts_with(&key))
                    .flat_map(|k| raw(&v, k).split("{{").skip(1).filter_map(|s| s.split_once("}}")).map(|(n, _)| n.trim().to_string()).collect::<Vec<_>>())
                    .filter(|n| n != "count")
                    .collect();
                let vars: Vec<(&str, String)> = names.iter().map(|n| (n.as_str(), format!("<{n}>"))).collect();
                let plural = template != &key || all.iter().any(|k| k.starts_with(&key) && raw(&v, k).contains("count"));
                for count in if plural { vec![Some(0), Some(1), Some(2), Some(5)] } else { vec![None] } {
                    let a = json::tv(locale, &ns, &key, &vars, count);
                    let b = fluent::tv(locale, &ns, &key, &vars, count).unwrap_or_else(|| format!("MISSING {key}"));
                    checked += 1;
                    if a != b { differ.push(format!("{locale}/{ns}:{key} {count:?}\n  json:   {a:?}\n  fluent: {b:?}")); }
                }
            }
        }
    }
    assert!(differ.is_empty(), "{} of {checked} differ:\n{}", differ.len(), differ.join("\n"));
    eprintln!("{checked} formatted messages read the same");
}

/// Fluent's default wraps each placeable in U+2068 … U+2069 (bidi isolation): what an app's
/// Maestro flows match (`text: 2/11 steps complete`) would no longer be on screen.
#[test]
fn fluent_isolates_placeables_by_default() {
    use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};
    let mut bundle = FluentBundle::new(vec!["en".parse().unwrap()]);
    bundle.add_resource(FluentResource::try_new("p = { $checked }/{ $total } steps complete\n".into()).unwrap()).unwrap();
    let mut args = FluentArgs::new();
    args.set("checked", 2);
    args.set("total", 11);
    let mut errors = vec![];
    let shown = bundle.format_pattern(bundle.get_message("p").unwrap().value().unwrap(), Some(&args), &mut errors);
    assert_eq!(shown, "\u{2068}2\u{2069}/\u{2068}11\u{2069} steps complete");
    assert_ne!(shown, "2/11 steps complete");
}
