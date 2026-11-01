//! Words in the user's language for views: `Text(t("home:caringFor"))` in a `screen!` shows
//! what the app's translator returns for that key. The app installs the translator once, at
//! startup (usually with [`crate::platform::language`] in hand):
//!
//! ```ignore
//! twinui::i18n::set_translator(|key| translations.lookup(&twinui::platform::language(), key));
//! ```
//!
//! Without a translator a key shows as itself, so a missing one is visible, not blank.

use std::sync::{OnceLock, RwLock};

type Translator = Box<dyn Fn(&str) -> String + Send + Sync>;

static TRANSLATOR: OnceLock<RwLock<Option<Translator>>> = OnceLock::new();

/// Sets (or replaces) the function views translate keys with.
pub fn set_translator(translate: impl Fn(&str) -> String + Send + Sync + 'static) {
    let slot = TRANSLATOR.get_or_init(|| RwLock::new(None));
    *slot.write().unwrap_or_else(|e| e.into_inner()) = Some(Box::new(translate));
}

/// What a view shows for `key`; the generated SwiftUI and Compose call it.
#[uniffi::export]
pub fn translate(key: String) -> String {
    match TRANSLATOR.get() {
        Some(slot) => match slot.read().unwrap_or_else(|e| e.into_inner()).as_ref() {
            Some(translate) => translate(&key),
            None => key,
        },
        None => key,
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn keys_show_as_themselves_until_a_translator_is_set() {
        assert_eq!(super::translate("home:title".into()), "home:title");
        super::set_translator(|key| format!("<{key}>"));
        assert_eq!(super::translate("home:title".into()), "<home:title>");
    }
}
