//! One exported function per candidate, taking its inputs from the caller so nothing folds
//! away: what the library grows by is the candidate's code and data.

use std::ffi::{c_char, CStr, CString};

fn arg(p: *const c_char) -> String {
    if p.is_null() { String::new() } else { unsafe { CStr::from_ptr(p) }.to_string_lossy().into_owned() }
}
fn out(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_default().into_raw()
}

/// The baseline: a format with no catalog.
#[no_mangle]
pub extern "C" fn spike_base(n: i64) -> *mut c_char {
    out(format!("{n} contacts"))
}

#[cfg(feature = "json")]
pub mod json {
    //! The app core's i18n.rs, condensed: nested keys, English fallback, `{{var}}`, _one/_other.
    use serde_json::{Map, Value};
    use std::collections::HashMap;
    use std::sync::OnceLock;

    include!(concat!(env!("OUT_DIR"), "/catalog_json.rs"));

    fn catalogs() -> &'static HashMap<String, Map<String, Value>> {
        static C: OnceLock<HashMap<String, Map<String, Value>>> = OnceLock::new();
        C.get_or_init(|| {
            JSON.iter()
                .filter_map(|(l, ns, text)| match serde_json::from_str(text) {
                    Ok(Value::Object(o)) => Some((format!("{l}/{ns}"), o)),
                    _ => None,
                })
                .collect()
        })
    }

    fn lookup(locale: &str, ns: &str, key: &str) -> Option<&'static str> {
        let mut node = catalogs().get(&format!("{locale}/{ns}"))?;
        let mut parts = key.split('.').peekable();
        while let Some(part) = parts.next() {
            let next = node.get(part)?;
            if parts.peek().is_none() {
                return next.as_str().filter(|s| !s.is_empty());
            }
            node = next.as_object()?;
        }
        None
    }

    pub fn tv(locale: &str, ns: &str, key: &str, vars: &[(&str, String)], count: Option<i64>) -> String {
        let find = |k: &str| lookup(locale, ns, k).or_else(|| lookup("en", ns, k));
        let mut key = key.to_string();
        if let Some(n) = count {
            let form = format!("{key}_{}", if n == 1 { "one" } else { "other" });
            if find(&form).is_some() {
                key = form;
            }
        }
        let template = find(&key).unwrap_or(&key).to_string();
        let mut s = template;
        for (name, value) in vars {
            for pat in [format!("{{{{{name}}}}}"), format!("{{{{ {name} }}}}")] {
                s = s.replace(&pat, value);
            }
        }
        if let Some(n) = count {
            s = s.replace("{{count}}", &n.to_string()).replace("{{ count }}", &n.to_string());
        }
        s
    }

    #[no_mangle]
    pub extern "C" fn spike_json(locale: *const std::ffi::c_char, key: *const std::ffi::c_char, n: i64) -> *mut std::ffi::c_char {
        let (locale, key) = (super::arg(locale), super::arg(key));
        let (ns, key) = key.split_once(':').unwrap_or(("common", &key));
        super::out(tv(&locale, ns, key, &[("name", "Ana".into())], Some(n)))
    }
}

#[cfg(feature = "fluent")]
pub mod fluent {
    use fluent_bundle::concurrent::FluentBundle;
    use fluent_bundle::{FluentArgs, FluentResource, FluentValue};
    use std::collections::HashMap;
    use std::sync::OnceLock;

    include!(concat!(env!("OUT_DIR"), "/catalog_ftl.rs"));

    type Bundles = HashMap<String, FluentBundle<FluentResource>>;

    fn bundles() -> &'static Bundles {
        static B: OnceLock<Bundles> = OnceLock::new();
        B.get_or_init(|| {
            FTL.iter()
                .map(|(l, ns, text)| {
                    let lang: unic_langid::LanguageIdentifier = l.parse().unwrap();
                    let mut bundle = FluentBundle::new_concurrent(vec![lang]);
                    // Without this, every placeable is wrapped in U+2068 … U+2069 (bidi
                    // isolation): right for mixed-direction text, but "0/11 steps complete"
                    // would no longer match a Maestro `text:`.
                    bundle.set_use_isolating(false);
                    let resource = FluentResource::try_new(text.to_string()).unwrap_or_else(|(_, e)| panic!("{l}/{ns}: {e:?}"));
                    bundle.add_resource(resource).expect("unique ids");
                    (format!("{l}/{ns}"), bundle)
                })
                .collect()
        })
    }

    pub fn ids(locale: &str, ns: &str) -> bool {
        bundles().contains_key(&format!("{locale}/{ns}"))
    }

    /// `ns:a.b` in `locale`, English if it has no such message; `None` if neither has it.
    pub fn tv(locale: &str, ns: &str, key: &str, vars: &[(&str, String)], count: Option<i64>) -> Option<String> {
        let id = key.replace('.', "-");
        let mut args = FluentArgs::new();
        for (name, value) in vars {
            args.set(name.to_string(), FluentValue::from(value.clone()));
        }
        if let Some(n) = count {
            args.set("count", FluentValue::from(n));
        }
        for l in [locale, "en"] {
            let Some(bundle) = bundles().get(&format!("{l}/{ns}")) else { continue };
            let Some(pattern) = bundle.get_message(&id).and_then(|m| m.value()) else { continue };
            let mut errors = vec![];
            return Some(bundle.format_pattern(pattern, Some(&args), &mut errors).into_owned());
        }
        None
    }

    #[no_mangle]
    pub extern "C" fn spike_fluent(locale: *const std::ffi::c_char, key: *const std::ffi::c_char, n: i64) -> *mut std::ffi::c_char {
        let (locale, key) = (super::arg(locale), super::arg(key));
        let (ns, key) = key.split_once(':').unwrap_or(("common", &key));
        super::out(tv(&locale, ns, key, &[("name", "Ana".into())], Some(n)).unwrap_or_default())
    }
}

#[cfg(feature = "icu-plurals")]
#[no_mangle]
pub extern "C" fn spike_icu_plurals(locale: *const c_char, n: i64) -> *mut c_char {
    use icu_plurals::{PluralCategory, PluralRules};
    let locale: icu_locale_core::Locale = arg(locale).parse().unwrap_or(icu_locale_core::locale!("en"));
    let rules = PluralRules::try_new_cardinal(locale.into()).unwrap();
    let form = match rules.category_for(n) {
        PluralCategory::Zero => "zero",
        PluralCategory::One => "one",
        PluralCategory::Two => "two",
        PluralCategory::Few => "few",
        PluralCategory::Many => "many",
        PluralCategory::Other => "other",
    };
    out(form.into())
}

#[cfg(feature = "intl-pluralrules")]
#[no_mangle]
pub extern "C" fn spike_intl_pluralrules(locale: *const c_char, n: i64) -> *mut c_char {
    use intl_pluralrules::{PluralRuleType, PluralRules};
    let lang: unic_langid::LanguageIdentifier = arg(locale).parse().unwrap_or_default();
    let rules = PluralRules::create(lang, PluralRuleType::CARDINAL).unwrap();
    out(format!("{:?}", rules.select(n).unwrap()))
}

#[cfg(feature = "icu-decimal")]
#[no_mangle]
pub extern "C" fn spike_icu_decimal(locale: *const c_char, n: i64) -> *mut c_char {
    let locale: icu_locale_core::Locale = arg(locale).parse().unwrap_or(icu_locale_core::locale!("en"));
    let f = icu_decimal::DecimalFormatter::try_new(locale.into(), Default::default()).unwrap();
    out(f.format(&icu_decimal::input::Decimal::from(n)).to_string())
}

#[cfg(feature = "icu-mf")]
#[no_mangle]
pub extern "C" fn spike_icu_mf(locale: *const c_char, message: *const c_char, n: i64) -> *mut c_char {
    use formatjs_icu_messageformat::{IcuMessageFormat, Value};
    let values = std::collections::HashMap::from([
        ("name".to_owned(), Value::from("Ana")),
        ("count".to_owned(), Value::from(n)),
    ]);
    let message = IcuMessageFormat::try_new(&arg(message)).unwrap();
    out(message.format_to_string(&arg(locale), &values).unwrap_or_default())
}
