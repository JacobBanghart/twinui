//! A new language reaches the rows a list shows through row expressions: what a store is told, and
//! what its patch brings, are what a full read gives. One test: the language is the process's.

use std::sync::{Arc, Mutex};

use gallery::{GalleryModel, GalleryObserver};
use twinui::i18n::{Catalog, install, set_language};

#[derive(Default)]
struct Told(Mutex<Vec<String>>);

impl GalleryObserver for Told {
    fn changed(&self, names: Vec<String>) {
        self.0.lock().unwrap().extend(names);
    }
}

#[test]
fn a_new_language_reaches_the_rows() {
    install(Catalog::build("en", &["en", "fr"], &[("en", &[("gallery:row", "Row {{title}}")]), ("fr", &[("gallery:row", "Ligne {{title}}")])]));
    let model = GalleryModel::shared();
    let told = Arc::new(Told::default());
    model.observe(told.clone());
    model.appeared();
    let have = model.tiles_patch(0).version;
    assert_eq!(model.tiles()[0].t_gallery_row, "Row First");
    told.0.lock().unwrap().clear();

    set_language(Some("fr"));

    assert_eq!(model.tiles()[0].t_gallery_row, "Ligne First", "a full read has the new language");
    assert!(told.0.lock().unwrap().iter().any(|n| n == "tiles"), "the store's told the list changed: {:?}", told.0.lock().unwrap());
    let patch = model.tiles_patch(have);
    let rows: Vec<&str> = patch.items.iter().map(|tile| tile.t_gallery_row.as_str()).collect();
    assert_eq!(rows, ["Ligne First", "Ligne Second"], "and its patch brings the rows");
}
