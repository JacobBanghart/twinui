//! A list's rows after a change of language: a row expression's words are data the model holds,
//! so the stores have to be sent them, as they're sent any other change to a row.

use std::sync::{Arc, Mutex};

use twinui::i18n::{Catalog, install, set_language};

// What `screen!` exports against (see tests/panics.rs).
#[doc(hidden)]
pub struct UniFfiTag;

twinui::screen! {
    pub struct Words { items: Vec<String> }

    impl Words {
        fn fill(&mut self) { self.items = vec!["one".into(), "two".into()]; }
    }

    view {
        Column {
            for item in items { Text(format!("{item} ({})", twinui::i18n::language())) }
            Button("Fill", action: fill)
        }
    }
}

#[derive(Default)]
struct Store(Mutex<Vec<Vec<String>>>);

impl WordsObserver for Store {
    fn changed(&self, names: Vec<String>) {
        self.0.lock().unwrap().push(names);
    }
}

fn catalog() -> &'static Catalog {
    Catalog::build("en", &["en", "es"], &[("en", &[("t:a", "a")]), ("es", &[("t:a", "a")])])
}

#[test]
fn a_new_language_reaches_the_rows_as_a_change() {
    install(catalog());
    set_language(Some("en"));
    let model = WordsModel::shared();
    let store = Arc::new(Store::default());
    model.observe(store.clone());
    model.fill();
    let version = model.items_patch(0).version;

    set_language(Some("es"));

    assert!(store.0.lock().unwrap().iter().flatten().filter(|n| *n == "items").count() >= 2, "told of the rows: {:?}", store.0.lock().unwrap());
    let patch = model.items_patch(version);
    assert!(patch.version > version, "the rows moved on");
    assert_eq!(patch.splices.iter().map(|s| s.insert).sum::<u32>() as usize + patch.items.len() * usize::from(patch.reset), 2, "both rows");
    assert_eq!(patch.items.len(), 2);
}
