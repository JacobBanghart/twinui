//! An app's translations: i18next JSON v4 catalogs (`<catalog>/<locale>/<namespace>.json`),
//! named by twinui.toml's `[i18n]`, read when a screen or a `t!` is checked (every key a view or
//! Rust code names must be there, with the arguments its text needs) and compiled into the app
//! by `twinui::catalog!()`. The CLI reads them too, for what the OS needs to know (the app's
//! languages, its localized name and permission prompts).
//!
//! ```toml
//! [i18n]
//! catalog = "i18n/locales"     # relative to the crate
//! source = "en"                # the language every key is checked against, and the fallback
//! shipped = ["en"]             # what release builds offer; debug builds offer every locale
//! defaults = ["emergencyNumber"]   # placeholders the app fills in code (twinui::i18n::default_arg)
//! ```
//!
//! A message `ns:key` is the entry `key` (dots go into nested objects) and its variants:
//! `key_one`, `key_other`… (CLDR plural forms, and `key_zero` for a count of 0), and
//! `key_<context>` (a select on `context`).

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The plural suffixes of i18next JSON v4 (CLDR's categories).
pub const PLURALS: &[&str] = &["zero", "one", "two", "few", "many", "other"];

#[derive(Clone, Debug, Default)]
pub struct Catalog {
    /// The directory holding a directory per locale.
    pub dir: PathBuf,
    pub source: String,
    pub shipped: Vec<String>,
    pub defaults: Vec<String>,
    /// locale → `ns:key` → text, with nested keys joined by dots and every variant its own entry.
    pub locales: BTreeMap<String, BTreeMap<String, String>>,
    /// Every file read (the macro has cargo watch them).
    pub files: Vec<PathBuf>,
}

/// What a message is, from its variants in the source locale.
#[derive(Debug, Default, PartialEq)]
pub struct Message {
    /// `{{name}}`s in any of its variants.
    pub placeholders: BTreeSet<String>,
    /// The plural forms it has (`one`, `other`…); non-empty means it needs `count`.
    pub plurals: Vec<String>,
    /// Its contexts (`key_male` → `male`), chosen with `context`.
    pub contexts: Vec<String>,
    /// Whether `key` itself (no context) is there.
    pub plain: bool,
}

impl Catalog {
    /// The catalog `dir`/twinui.toml names; None when it has no `[i18n]` (or there's no
    /// twinui.toml): then keys aren't checked.
    pub fn load(dir: &Path) -> Result<Option<Catalog>, String> {
        let config = dir.join("twinui.toml");
        let Ok(text) = std::fs::read_to_string(&config) else { return Ok(None) };
        let table: toml::Table = text.parse().map_err(|e| format!("{}: {e}", config.display()))?;
        let Some(section) = table.get("i18n") else { return Ok(None) };
        let section = section.as_table().ok_or_else(|| format!("{}: [i18n] is a table", config.display()))?;
        let strings = |key: &str| -> Result<Option<Vec<String>>, String> {
            match section.get(key) {
                None => Ok(None),
                Some(toml::Value::Array(items)) => items
                    .iter()
                    .map(|v| v.as_str().map(str::to_owned).ok_or_else(|| format!("{}: [i18n] {key} is a list of strings", config.display())))
                    .collect::<Result<Vec<_>, _>>()
                    .map(Some),
                Some(_) => Err(format!("{}: [i18n] {key} is a list of strings", config.display())),
            }
        };
        for key in section.keys() {
            if !["catalog", "source", "shipped", "defaults"].contains(&key.as_str()) {
                return Err(format!("{}: [i18n] has no `{key}` (it takes catalog, source, shipped, defaults)", config.display()));
            }
        }
        let catalog = section
            .get("catalog")
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("{}: [i18n] needs `catalog = \"…\"`: the directory with a directory of JSON per locale", config.display()))?;
        let source = section.get("source").and_then(|v| v.as_str()).unwrap_or("en").to_owned();
        let shipped = strings("shipped")?.unwrap_or_else(|| vec![source.clone()]);
        let defaults = strings("defaults")?.unwrap_or_default();
        let catalog_dir = dir.join(catalog);
        let catalog_dir = catalog_dir.canonicalize().map_err(|e| format!("{}: [i18n] catalog {}: {e}", config.display(), catalog_dir.display()))?;
        let mut loaded = Catalog::read(&catalog_dir, &source)?;
        loaded.files.insert(0, config);
        for locale in &shipped {
            if !loaded.locales.contains_key(locale) {
                return Err(format!("{}: [i18n] shipped has `{locale}`, but {} has no {locale}/", config_name(dir), catalog_dir.display()));
            }
        }
        loaded.shipped = shipped;
        loaded.defaults = defaults;
        Ok(Some(loaded))
    }

    /// Every `<locale>/<namespace>.json` under `dir`.
    pub fn read(dir: &Path, source: &str) -> Result<Catalog, String> {
        let mut catalog = Catalog { dir: dir.to_path_buf(), source: source.to_owned(), shipped: vec![source.to_owned()], ..Catalog::default() };
        let mut locales: Vec<_> = std::fs::read_dir(dir).map_err(|e| format!("{}: {e}", dir.display()))?.flatten().filter(|e| e.path().is_dir()).collect();
        locales.sort_by_key(|e| e.file_name());
        for locale in locales {
            let tag = locale.file_name().to_string_lossy().into_owned();
            let mut files: Vec<_> = std::fs::read_dir(locale.path()).map_err(|e| format!("{}: {e}", locale.path().display()))?.flatten().map(|e| e.path()).collect();
            files.retain(|p| p.extension().is_some_and(|e| e == "json"));
            files.sort();
            let messages = catalog.locales.entry(tag).or_default();
            for path in files {
                let ns = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
                let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
                let json: serde_json::Value = serde_json::from_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
                let serde_json::Value::Object(object) = json else { return Err(format!("{}: a namespace is a JSON object", path.display())) };
                flatten(&ns, "", &object, messages);
                catalog.files.push(path);
            }
        }
        if !catalog.locales.contains_key(source) {
            return Err(format!("{}: no {source}/ (the source language)", dir.display()));
        }
        Ok(catalog)
    }

    /// The source locale's entries.
    pub fn source_messages(&self) -> &BTreeMap<String, String> {
        static EMPTY: BTreeMap<String, String> = BTreeMap::new();
        self.locales.get(&self.source).unwrap_or(&EMPTY)
    }

    /// The text of `key` (an `ns:key`, no variant) in `locale`, or the source's.
    pub fn text(&self, locale: &str, key: &str) -> Option<&str> {
        let get = |l: &str| self.locales.get(l).and_then(|m| m.get(key)).map(String::as_str).filter(|t| !t.is_empty());
        get(locale).or_else(|| get(&self.source))
    }

    /// `ns:key` as the source locale has it, with its variants; None when there's none.
    pub fn message(&self, key: &str) -> Option<Message> {
        let messages = self.source_messages();
        let prefix = format!("{key}_");
        let mut message = Message::default();
        let mut found = false;
        if let Some(text) = messages.get(key) {
            found = true;
            message.plain = true;
            message.placeholders.extend(placeholders(text));
        }
        for (entry, text) in messages.range(prefix.clone()..) {
            let Some(suffix) = entry.strip_prefix(&prefix) else { break };
            // `key_one`, or `key_male` / `key_male_one`; deeper keys (`key_x.y`) aren't variants.
            if suffix.contains('.') {
                continue;
            }
            let (context, plural) = match suffix.rsplit_once('_') {
                Some((context, form)) if PLURALS.contains(&form) => (Some(context), Some(form)),
                _ if PLURALS.contains(&suffix) => (None, Some(suffix)),
                _ => (Some(suffix), None),
            };
            found = true;
            if let Some(form) = plural {
                if !message.plurals.iter().any(|p| p == form) {
                    message.plurals.push(form.to_owned());
                }
                if context.is_none() {
                    message.plain = true;
                }
            }
            if let Some(context) = context {
                if !message.contexts.iter().any(|c| c == context) {
                    message.contexts.push(context.to_owned());
                }
            }
            message.placeholders.extend(placeholders(text));
        }
        found.then_some(message)
    }

    /// Why `key` with these argument names isn't a message the source locale can say (each
    /// problem with the argument it's about, None for the key itself); empty when it is.
    pub fn check(&self, key: &str, args: &[String]) -> Vec<(Option<usize>, String)> {
        let source = &self.source;
        let Some((ns, _)) = key.split_once(':') else {
            return vec![(None, format!("a translation key is `namespace:key` (`common:ok`), not `{key}`"))];
        };
        let messages = self.source_messages();
        let Some(message) = self.message(key) else {
            let namespaces: BTreeSet<&str> = messages.keys().filter_map(|k| k.split_once(':').map(|(n, _)| n)).collect();
            if !namespaces.contains(ns) {
                let all: Vec<&str> = namespaces.into_iter().collect();
                return vec![(None, format!("no namespace `{ns}` in the catalog ({source}: {}.json)", all.join(".json, ")))];
            }
            // Base keys only (variants folded), in this namespace.
            let mut keys: Vec<String> = messages.keys().filter(|k| k.starts_with(&format!("{ns}:"))).map(|k| base_key(k).to_owned()).collect();
            keys.dedup();
            let guess = crate::check::guess(&keys, key);
            return vec![(None, format!("no `{key}` in the catalog ({source}){guess}"))];
        };
        let mut problems = Vec::new();
        let plural = !message.plurals.is_empty();
        let mut allowed: Vec<String> = message.placeholders.iter().cloned().collect();
        if plural && !allowed.iter().any(|a| a == "count") {
            allowed.push("count".into());
        }
        if !message.contexts.is_empty() {
            allowed.push("context".into());
        }
        for (i, arg) in args.iter().enumerate() {
            if args[..i].contains(arg) {
                problems.push((Some(i), format!("`{arg}` is given twice")));
            } else if !allowed.contains(arg) {
                let guess = crate::check::guess(&allowed, arg);
                let has = if allowed.is_empty() { "it takes no arguments".to_string() } else { format!("it takes {}", allowed.join(", ")) };
                problems.push((Some(i), format!("`{key}` has no {{{{{arg}}}}}{guess} ({has})")));
            }
        }
        if plural && !args.iter().any(|a| a == "count") {
            let forms: Vec<String> = message.plurals.iter().map(|p| format!("_{p}")).collect();
            problems.push((None, format!("`{key}` is a plural ({}): give it `count: …`", forms.join(", "))));
        }
        if !message.plain && !args.iter().any(|a| a == "context") {
            problems.push((None, format!("`{key}` is only said with a context ({}): give it `context: …`", message.contexts.join(", "))));
        }
        for name in &message.placeholders {
            if name == "count" && plural {
                continue;
            }
            if !args.contains(name) && !self.defaults.contains(name) {
                let text = messages.get(key).or_else(|| messages.iter().find(|(k, _)| base_key(k) == key).map(|(_, t)| t)).cloned().unwrap_or_default();
                problems.push((None, format!("`{key}` needs `{name}: …`: its text has {{{{{name}}}}} (\"{text}\")")));
            }
        }
        problems
    }

    /// What a shipped locale lacks next to the source: keys, text (empty strings), and the same
    /// placeholders. One line per problem.
    pub fn parity(&self) -> Vec<String> {
        let source = self.source_messages();
        let mut problems = Vec::new();
        for (locale, messages) in &self.locales {
            if *locale == self.source {
                continue;
            }
            for (key, text) in source {
                match messages.get(key) {
                    None => problems.push(format!("{locale}: no `{key}`")),
                    Some(t) if t.is_empty() && !text.is_empty() => problems.push(format!("{locale}: `{key}` is empty")),
                    Some(t) => {
                        let (theirs, ours): (BTreeSet<_>, BTreeSet<_>) = (placeholders(t).collect(), placeholders(text).collect());
                        if theirs != ours {
                            problems.push(format!("{locale}: `{key}` has {{{{{}}}}}, {} has {{{{{}}}}}", join(&theirs), self.source, join(&ours)));
                        }
                    }
                }
            }
        }
        problems
    }
}

fn join(names: &BTreeSet<String>) -> String {
    names.iter().cloned().collect::<Vec<_>>().join("}}, {{")
}

fn config_name(dir: &Path) -> String {
    dir.join("twinui.toml").display().to_string()
}

/// `ns:key_one` → `ns:key`; `ns:key_male_other` → `ns:key_male` (contexts are told apart by
/// [`Catalog::message`]).
fn base_key(key: &str) -> &str {
    match key.rsplit_once('_') {
        Some((base, form)) if PLURALS.contains(&form) => base,
        _ => key,
    }
}

fn flatten(ns: &str, prefix: &str, object: &serde_json::Map<String, serde_json::Value>, out: &mut BTreeMap<String, String>) {
    for (key, value) in object {
        let path = if prefix.is_empty() { key.clone() } else { format!("{prefix}.{key}") };
        match value {
            serde_json::Value::Object(inner) => flatten(ns, &path, inner, out),
            serde_json::Value::String(text) => {
                out.insert(format!("{ns}:{path}"), text.clone());
            }
            _ => {}
        }
    }
}

/// The `{{name}}`s in a text (i18next also allows `{{name, format}}` and blanks inside).
pub fn placeholders(text: &str) -> impl Iterator<Item = String> + '_ {
    text.split("{{").skip(1).filter_map(|rest| {
        let inner = rest.split("}}").next()?;
        if !rest.contains("}}") {
            return None;
        }
        let name = inner.split(',').next()?.trim();
        (!name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).then(|| name.to_owned())
    })
}

/// The catalog for `dir`, read once per change of its files: the macro checks every `t()` and
/// `t!` against it, and rust-analyzer's macro server lives across edits.
pub fn cached(dir: &Path) -> Result<Option<std::sync::Arc<Catalog>>, String> {
    use std::sync::{Arc, Mutex};
    type Entry = (Vec<(PathBuf, Option<std::time::SystemTime>)>, Option<Arc<Catalog>>);
    static CACHE: Mutex<BTreeMap<PathBuf, Entry>> = Mutex::new(BTreeMap::new());
    let stamp = |files: &[PathBuf]| files.iter().map(|f| (f.clone(), std::fs::metadata(f).and_then(|m| m.modified()).ok())).collect::<Vec<_>>();
    let mut cache = CACHE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some((stamps, catalog)) = cache.get(dir) {
        let files: Vec<PathBuf> = stamps.iter().map(|(f, _)| f.clone()).collect();
        if !files.is_empty() && stamp(&files) == *stamps {
            return Ok(catalog.clone());
        }
    }
    let catalog = Catalog::load(dir)?.map(Arc::new);
    let files = catalog.as_ref().map_or_else(|| vec![dir.join("twinui.toml")], |c| c.files.clone());
    cache.insert(dir.to_path_buf(), (stamp(&files), catalog.clone()));
    Ok(catalog)
}

/// What's wrong with a `t()` or a `t!` in a crate that has no catalog to check it against.
pub fn no_catalog(key: &str) -> String {
    format!("`{key}` can't be checked: this crate has no translations. Add `[i18n]` to its twinui.toml, with `catalog = \"…\"` (a directory of `<locale>/<namespace>.json`) and `source = \"en\"`")
}

/// `t!("ns:key", name = value, …)` in Rust: the key and the argument names checked against the
/// catalog in `crate_dir`'s twinui.toml, as a view's `t()` is; a String.
/// `name` alone is `name = name`.
pub fn expand_t(tokens: proc_macro2::TokenStream, crate_dir: Option<&Path>) -> proc_macro2::TokenStream {
    match t_call(tokens, crate_dir) {
        Ok(tokens) => tokens,
        Err(error) => error.to_compile_error(),
    }
}

fn t_call(tokens: proc_macro2::TokenStream, crate_dir: Option<&Path>) -> syn::Result<proc_macro2::TokenStream> {
    use syn::parse::Parser;
    use syn::{Ident, LitStr, Token};
    let parser = |input: syn::parse::ParseStream| -> syn::Result<(LitStr, Vec<(Ident, syn::Expr)>)> {
        let key: LitStr = input.parse().map_err(|e| syn::Error::new(e.span(), "t! takes a key first: `t!(\"ns:key\", name = value)`"))?;
        let mut args = Vec::new();
        while !input.is_empty() {
            input.parse::<Token![,]>()?;
            if input.is_empty() {
                break;
            }
            let name: Ident = input.parse()?;
            if input.peek(Token![:]) {
                return Err(input.error("t! takes `name = value` (a view's t() takes `name: value`)"));
            }
            let value = if input.peek(Token![=]) {
                input.parse::<Token![=]>()?;
                input.parse()?
            } else {
                syn::parse_quote!(#name)
            };
            args.push((name, value));
        }
        Ok((key, args))
    };
    let (key, args) = parser.parse2(tokens)?;
    let catalog = match crate_dir.map(cached) {
        Some(Ok(catalog)) => catalog,
        Some(Err(message)) => return Err(syn::Error::new(key.span(), message)),
        None => None,
    };
    if crate_dir.is_some() && catalog.is_none() {
        return Err(syn::Error::new(key.span(), no_catalog(&key.value())));
    }
    if let Some(catalog) = catalog {
        let names: Vec<String> = args.iter().map(|(n, _)| n.to_string()).collect();
        let mut errors: Option<syn::Error> = None;
        for (at, message) in catalog.check(&key.value(), &names) {
            let span = at.map_or_else(|| key.span(), |i| args[i].0.span());
            let error = syn::Error::new(span, message);
            match &mut errors {
                Some(all) => all.combine(error),
                None => errors = Some(error),
            }
        }
        if let Some(errors) = errors {
            return Err(errors);
        }
    }
    let pairs = args.iter().map(|(name, value)| {
        let label = name.to_string();
        quote::quote_spanned!(name.span()=> (#label, ::twinui::__private::arg(&(#value))))
    });
    Ok(quote::quote!(::twinui::i18n::format(#key, &[#(#pairs),*])))
}

/// `twinui::catalog!()`: the catalog `crate_dir`'s twinui.toml names, as a `&'static
/// twinui::i18n::Catalog` (every locale, flattened; cargo rebuilds when a file changes).
pub fn expand_catalog(tokens: proc_macro2::TokenStream, crate_dir: Option<&Path>) -> proc_macro2::TokenStream {
    let span = proc_macro2::Span::call_site();
    if !tokens.is_empty() {
        return syn::Error::new(span, "catalog!() takes nothing: twinui.toml's [i18n] says where the catalog is").to_compile_error();
    }
    let catalog = match crate_dir.map(Catalog::load) {
        Some(Ok(Some(catalog))) => catalog,
        Some(Ok(None)) | None => {
            return syn::Error::new(span, "catalog!() needs twinui.toml's [i18n] (`catalog = \"…\"`, the directory of <locale>/<namespace>.json)").to_compile_error();
        }
        Some(Err(message)) => return syn::Error::new(span, message).to_compile_error(),
    };
    let watch = catalog.files.iter().map(|f| {
        let path = f.display().to_string();
        quote::quote!(const _: &str = include_str!(#path);)
    });
    let source = &catalog.source;
    let shipped = &catalog.shipped;
    // One string of every key, and per locale one string of texts in the keys' order: offsets,
    // not a pointer (and a relocation) per message.
    let keys: BTreeSet<&String> = catalog.locales.values().flat_map(|m| m.keys()).collect();
    let mut joined = String::new();
    let mut key_ends = Vec::new();
    for key in &keys {
        joined.push_str(key);
        key_ends.push(joined.len() as u32);
    }
    let locales = catalog.locales.iter().map(|(tag, messages)| {
        let mut text = String::new();
        let mut ends = Vec::new();
        for key in &keys {
            text.push_str(messages.get(*key).map_or("", String::as_str));
            ends.push(text.len() as u32);
        }
        quote::quote!(::twinui::i18n::Locale { tag: #tag, text: #text, ends: &[#(#ends),*] })
    });
    quote::quote! {{
        #(#watch)*
        static CATALOG: ::twinui::i18n::Catalog = ::twinui::i18n::Catalog {
            source: #source,
            shipped: &[#(#shipped),*],
            keys: #joined,
            key_ends: &[#(#key_ends),*],
            locales: &[#(#locales),*],
        };
        &CATALOG
    }}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn catalog(entries: &[(&str, &str)]) -> Catalog {
        let mut c = Catalog { source: "en".into(), defaults: vec!["emergencyNumber".into()], ..Catalog::default() };
        c.locales.insert("en".into(), entries.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect());
        c
    }

    #[test]
    fn variants_make_one_message() {
        let c = catalog(&[("a:n_one", "{{count}} thing"), ("a:n_other", "{{count}} things"), ("a:n_zero", "nothing"), ("a:f_male", "{{name}} his"), ("a:f", "{{name}} theirs"), ("a:n_x.y", "deeper")]);
        let n = c.message("a:n").unwrap();
        assert_eq!(n.plurals, ["one", "other", "zero"]);
        assert!(n.contexts.is_empty() && n.plain);
        let f = c.message("a:f").unwrap();
        assert_eq!(f.contexts, ["male"]);
        assert_eq!(f.placeholders.iter().collect::<Vec<_>>(), ["name"]);
        assert!(c.message("a:m").is_none());
    }

    #[test]
    fn placeholders_allow_blanks_and_formats() {
        assert_eq!(placeholders("{{ a }} and {{b, number}} and {{c").collect::<Vec<_>>(), ["a", "b"]);
    }

    #[test]
    fn checks_say_what_is_wrong() {
        let c = catalog(&[("home:caringFor", "Caring for"), ("home:hi", "Hi {{name}}"), ("common:n_one", "{{count}} x"), ("common:n_other", "{{count}} xs"), ("e:call", "Call {{emergencyNumber}}")]);
        assert!(c.check("home:caringFor", &[]).is_empty());
        assert!(c.check("e:call", &[]).is_empty(), "a default argument may be left out");
        let typo = c.check("home:caringFr", &[]);
        assert!(typo[0].1.contains("no `home:caringFr` in the catalog (en); did you mean `home:caringFor`?"), "{typo:?}");
        assert!(c.check("hom:x", &[])[0].1.contains("no namespace `hom`"));
        assert!(c.check("home:hi", &[])[0].1.contains("`home:hi` needs `name: …`"));
        let wrong = c.check("home:hi", &["nme".into()]);
        assert!(wrong.iter().any(|(i, m)| *i == Some(0) && m.contains("has no {{nme}}; did you mean `name`?")), "{wrong:?}");
        assert!(c.check("common:n", &[])[0].1.contains("is a plural (_one, _other): give it `count: …`"));
        assert!(c.check("common:n", &["count".into()]).is_empty());
        assert!(c.check("nokey", &[])[0].1.contains("`namespace:key`"));
    }
}
