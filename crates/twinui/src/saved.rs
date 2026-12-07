//! A screen's `#[saved]` fields, across the end of the process: the OS ends an app in the
//! background to free memory, and the person comes back to what they were typing or had chosen.
//!
//! ```ignore
//! screen! {
//!     #[derive(Default)]
//!     pub struct Compose {
//!         #[saved]
//!         draft: String,
//!         #[saved]
//!         urgent: bool,
//!         sending: bool,
//!     }
//!     …
//! }
//! ```
//!
//! The platform keeps the text [`saved_state`] writes (Android's saved instance state; on iOS a
//! file while the app is in the background), and a new process hands it to [`saved_restore`]
//! before the first screen. A screen's model takes its fields back when it's made, or at once if
//! it's there already (the app's start made it). The process that wrote it ignores it: its own
//! state is current. The navigation is twinui.toml's `restore-navigation`.
//!
//! A field's type is [`Saved`]: text, numbers, `bool`, [`Date`](crate::Date),
//! [`Time`](crate::Time), and `Option`s and `Vec`s of them. Implement it for an app's own type
//! (an enum the screen chooses from, say). A value that doesn't read back (an update changed the
//! field's type) leaves the field as the screen starts it, and says so in the log.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use crate::navigation::{escape, unescape};

/// A `#[saved]` field's value as one line of text, and back.
#[diagnostic::on_unimplemented(
    message = "a #[saved] field's type is twinui::saved::Saved, and `{Self}` isn't",
    note = "text, numbers, bool, Date, Time, and Options and Vecs of them are; implement Saved for an app's own type"
)]
pub trait Saved: Sized {
    fn save(&self) -> String;
    /// `None` when `text` isn't one (an older app's value of another type).
    fn restore(text: &str) -> Option<Self>;
}

impl Saved for String {
    fn save(&self) -> String {
        self.clone()
    }
    fn restore(text: &str) -> Option<Self> {
        Some(text.to_owned())
    }
}

macro_rules! by_display {
    ($($ty:ty),*) => {$(
        impl Saved for $ty {
            fn save(&self) -> String {
                self.to_string()
            }
            fn restore(text: &str) -> Option<Self> {
                text.parse().ok()
            }
        }
    )*};
}
by_display!(bool, char, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64);

impl Saved for crate::Date {
    fn save(&self) -> String {
        self.days_since_epoch().to_string()
    }
    fn restore(text: &str) -> Option<Self> {
        text.parse().ok().map(crate::Date::from_days_since_epoch)
    }
}

impl Saved for crate::Time {
    fn save(&self) -> String {
        self.minutes_since_midnight().to_string()
    }
    fn restore(text: &str) -> Option<Self> {
        text.parse().ok().filter(|m| *m < 24 * 60).map(crate::Time::from_minutes_since_midnight)
    }
}

/// `-` for `None`, `+` and the value for `Some`.
impl<T: Saved> Saved for Option<T> {
    fn save(&self) -> String {
        match self {
            None => "-".into(),
            Some(value) => format!("+{}", value.save()),
        }
    }
    fn restore(text: &str) -> Option<Self> {
        match text {
            "-" => Some(None),
            _ => text.strip_prefix('+').map(T::restore).map(|value| value.map(Some))?,
        }
    }
}

/// Each item after a space, escaped: `[]` is nothing, `[""]` one space.
impl<T: Saved> Saved for Vec<T> {
    fn save(&self) -> String {
        self.iter().map(|item| format!(" {}", escape(&item.save()))).collect()
    }
    fn restore(text: &str) -> Option<Self> {
        if text.is_empty() {
            return Some(Vec::new());
        }
        text.strip_prefix(' ')?.split(' ').map(|item| T::restore(&unescape(item))).collect()
    }
}

/// A field's name and its saved value.
pub type Fields = Vec<(String, String)>;

/// A screen's model: how to read its saved fields, and how to give them back.
struct Model {
    save: Box<dyn Fn() -> Fields + Send + Sync>,
    restore: Box<dyn Fn(&Fields) + Send + Sync>,
}

/// The models made so far, by screen.
static MODELS: Mutex<BTreeMap<String, Arc<Model>>> = Mutex::new(BTreeMap::new());
/// Restored fields of screens with no model yet: each takes its own when it's made.
static WAITING: Mutex<BTreeMap<String, Fields>> = Mutex::new(BTreeMap::new());

const HEADER: &str = "twinui-saved 1";

/// This process, among the ones that wrote saved state: a restore from itself (an activity made
/// again after a rotation) changes nothing.
fn process() -> &'static str {
    static PROCESS: OnceLock<String> = OnceLock::new();
    PROCESS.get_or_init(|| {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
        format!("{}-{nanos}", std::process::id())
    })
}

/// The generated model of a screen with `#[saved]` fields, as it's made: its fields are saved
/// from now on, and it takes back any restored ones that were waiting for it.
#[doc(hidden)]
pub fn __register(
    screen: &str,
    save: impl Fn() -> Fields + Send + Sync + 'static,
    restore: impl Fn(&Fields) + Send + Sync + 'static,
) {
    let model = Arc::new(Model { save: Box::new(save), restore: Box::new(restore) });
    MODELS.lock().unwrap_or_else(PoisonError::into_inner).insert(screen.to_owned(), model.clone());
    let waiting = WAITING.lock().unwrap_or_else(PoisonError::into_inner).remove(screen);
    if let Some(fields) = waiting {
        (model.restore)(&fields);
    }
}

/// The generated model: a saved field's value, or `None` (and a log line) if it doesn't read back.
#[doc(hidden)]
pub fn __value<T: Saved>(screen: &str, field: &str, text: &str) -> Option<T> {
    let value = T::restore(text);
    if value.is_none() {
        log::warn!("twinui: {screen}'s saved `{field}` isn't a {} any more: it starts as the screen starts it", std::any::type_name::<T>());
    }
    value
}

/// Every model's `#[saved]` fields, and restored ones no model has taken yet, as text for the
/// platform to keep. Empty when the app has none.
#[uniffi::export]
pub fn saved_state() -> String {
    let models: Vec<(String, Arc<Model>)> = MODELS.lock().unwrap_or_else(PoisonError::into_inner).iter().map(|(s, m)| (s.clone(), m.clone())).collect();
    let mut screens: BTreeMap<String, Fields> = WAITING.lock().unwrap_or_else(PoisonError::into_inner).clone();
    // Outside the registry's lock: saving reads each model's state.
    for (screen, model) in models {
        screens.insert(screen, (model.save)());
    }
    if screens.values().all(Vec::is_empty) {
        return String::new();
    }
    let mut text = format!("{HEADER}\t{}\n", process());
    for (screen, fields) in &screens {
        for (field, value) in fields {
            text.push_str(&format!("{screen}\t{field}\t{}\n", escape(value)));
        }
    }
    text
}

/// What [`saved_state`] wrote, in a new process: each screen's model takes its fields back (at
/// once, or when it's made). From the process that wrote it, or not twinui's, nothing happens.
#[uniffi::export]
pub fn saved_restore(saved: String) {
    let mut lines = saved.lines();
    let Some((HEADER, writer)) = lines.next().and_then(|line| line.split_once('\t')) else {
        return;
    };
    if writer == process() {
        return;
    }
    let mut screens: BTreeMap<String, Fields> = BTreeMap::new();
    for line in lines {
        let mut parts = line.splitn(3, '\t');
        if let (Some(screen), Some(field), Some(value)) = (parts.next(), parts.next(), parts.next()) {
            screens.entry(screen.to_owned()).or_default().push((field.to_owned(), unescape(value)));
        }
    }
    for (screen, fields) in screens {
        let model = MODELS.lock().unwrap_or_else(PoisonError::into_inner).get(&screen).cloned();
        match model {
            Some(model) => (model.restore)(&fields),
            None => {
                WAITING.lock().unwrap_or_else(PoisonError::into_inner).insert(screen, fields);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round_trip<T: Saved + PartialEq + std::fmt::Debug>(value: T) {
        assert_eq!(T::restore(&value.save()), Some(value));
    }

    #[test]
    fn values_read_back_as_they_were() {
        round_trip(String::from("two\tlines\nand 100% more"));
        round_trip(true);
        round_trip(-42i64);
        round_trip(0.25f64);
        round_trip(crate::Date::new(2026, 2, 28).unwrap());
        round_trip(crate::Time::new(23, 59).unwrap());
        round_trip(None::<String>);
        round_trip(Some(String::new()));
        round_trip(Some(Some(3u8)));
        round_trip(Vec::<String>::new());
        round_trip(vec![String::new()]);
        round_trip(vec![String::from("a b"), String::new(), String::from("%20")]);
        round_trip(vec![Some(1u32), None]);
    }

    #[test]
    fn a_value_of_another_type_doesnt_read_back() {
        assert_eq!(bool::restore("maybe"), None);
        assert_eq!(u8::restore("-1"), None);
        assert_eq!(Option::<u8>::restore("7"), None);
        assert_eq!(crate::Time::restore("1440"), None);
        assert_eq!(__value::<u32>("Screen", "count", "many"), None);
    }

    /// The registry is the process's: one test drives it start to end.
    #[test]
    fn a_new_process_gives_each_screen_its_fields_back() {
        let draft = Arc::new(Mutex::new(String::from("half a sentence")));
        let saving = draft.clone();
        __register("Made", move || vec![("draft".into(), saving.lock().unwrap().clone())], |_| {});
        let saved = saved_state();
        assert_eq!(saved.lines().nth(1), Some("Made\tdraft\thalf%20a%20sentence"));

        // The process that wrote it: its own state is current.
        let restored = Arc::new(Mutex::new(Vec::new()));
        let into = restored.clone();
        __register("Made", || Vec::new(), move |fields| into.lock().unwrap().extend(fields.clone()));
        saved_restore(saved.clone());
        assert!(restored.lock().unwrap().is_empty());

        // Another's: a model that's there takes its fields at once…
        let other = saved.replacen(process(), "another", 1) + "Later\tchosen\t%2B3\n";
        saved_restore(other);
        assert_eq!(*restored.lock().unwrap(), vec![("draft".to_string(), "half a sentence".to_string())]);
        // …one made later takes its own then, and until then they're saved again as they came.
        assert!(saved_state().contains("Later\tchosen\t+3\n"));
        let later = Arc::new(Mutex::new(Vec::new()));
        let into = later.clone();
        __register("Later", || vec![("chosen".into(), "+4".into())], move |fields| into.lock().unwrap().extend(fields.clone()));
        assert_eq!(*later.lock().unwrap(), vec![("chosen".to_string(), "+3".to_string())]);
        assert!(saved_state().contains("Later\tchosen\t+4\n"));

        // Not twinui's.
        saved_restore("something else\n".into());
        saved_restore(String::new());
    }
}
