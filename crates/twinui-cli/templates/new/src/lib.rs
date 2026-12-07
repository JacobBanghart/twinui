//! __NAME__, on twinui. Each `screen!` is one screen: its state (a struct), what it does (an
//! impl) and what it shows (a view). `twinui` turns the views into Compose for Android and
//! SwiftUI for iOS; the state and the logic stay here, in Rust.
//!
//! Home lists places, and a row opens Detail with that place's id: a route parameter
//! (`#[param] id`), so opening Detail is `navigation::push(DetailRoute { id })`, which rustc
//! checks like any struct.

use std::sync::Mutex;

use twinui::navigation;

uniffi::setup_scaffolding!();

// Components every screen of the crate can use.
mod components;

/// twinui.toml's `start`: runs once at launch, before any screen.
#[uniffi::export]
pub fn start() {
    // The words of i18n/locales, which every t("app:…") below was checked against.
    twinui::i18n::install(twinui::catalog!());
}

/// The places: (id, name, where). A real app would load them from a database or the network.
pub const PLACES: &[(u32, &str, &str)] = &[
    (1, "Lighthouse", "North point"),
    (2, "Old harbour", "Down by the water"),
    (3, "Botanical garden", "East of the river"),
    (4, "Night market", "Fridays, by the station"),
];

/// The places the user has been to, while the app runs. A real app would keep them in a file
/// under `twinui::platform::data_dir()`.
static VISITED: Mutex<Vec<u32>> = Mutex::new(Vec::new());

pub fn visited(id: u32) -> bool {
    VISITED.lock().unwrap().contains(&id)
}

fn set_visited(id: u32, visited: bool) {
    let mut ids = VISITED.lock().unwrap();
    ids.retain(|&other| other != id);
    if visited {
        ids.push(id);
    }
}

twinui::screen! {
    /// The first screen: every place; a row opens it.
    pub struct Home {
        places: Vec<Place>,
    }

    /// A row of Home's list.
    pub struct Place {
        pub name: String,
        pub area: String,
        pub visited: bool,
    }

    impl Home {
        /// Each time Home comes to the top, back from Detail too, so a visit shows.
        fn load(&mut self) {
            self.places = PLACES
                .iter()
                .map(|&(id, name, area)| Place { name: name.into(), area: area.into(), visited: visited(id) })
                .collect();
        }

        fn open(&mut self, index: u32) {
            if let Some(&(id, ..)) = PLACES.get(index as usize) {
                navigation::push(DetailRoute { id });
            }
        }
    }

    view(on_enter: load) {
        List(places, padding: lg, on_select: open, id: "home-list") |place, index| {
            header(gap: xs) {
                Text(t("app:home.title"), style: title, id: "home-title")
                Text(t("app:home.count", count: places.len()), style: caption)
            }
            Column(gap: xs, fill: true) {
                Text(place.name, style: headline)
                Text(place.area, style: caption)
            }
            if place.visited {
                Tag(words: t("app:home.visited"))
            }
            Icon("chevron.right", size: 16, color: text_secondary, decorative: true)
        }
    }
}

twinui::screen! {
    /// One place, by its id: whatever opens it says which.
    pub struct Detail {
        /// The route parameter: `DetailRoute { id }`.
        #[param]
        id: u32,
        name: String,
        area: String,
        /// The Toggle sets it; leaving the screen keeps it.
        visited: bool,
    }

    impl Detail {
        /// The id is here before this runs: pushed, back to it, or restored after the OS
        /// ended the app.
        fn load(&mut self) {
            let Some(&(_, name, area)) = PLACES.iter().find(|place| place.0 == self.id) else { return };
            self.name = name.into();
            self.area = area.into();
            self.visited = visited(self.id);
        }

        fn save(&mut self) {
            set_visited(self.id, self.visited);
        }

        fn back(&mut self) {
            navigation::back();
        }
    }

    view(on_enter: load, on_exit: save) {
        Column(gap: md, padding: lg) {
            Button(t("app:detail.back"), action: back, style: plain, id: "detail-back")
            Text(name, style: title, id: "detail-title")
            Text(area, style: caption)
            Card(gap: sm, padding: md) {
                Toggle(t("app:detail.visited"), bind: visited, id: "detail-visited")
            }
        }
    }
}
