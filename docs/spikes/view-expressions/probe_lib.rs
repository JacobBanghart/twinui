//! Probe: what a view expression costs per action, and what a panicking one does.
uniffi::setup_scaffolding!();

pub mod fields {
    use twinui::screen;
    // The row's values computed in Rust when the rows are built (the app today).
    screen! {
        pub struct Precomputed { places: Vec<Place>, taps: i32 }
        pub struct Place { pub name: String, pub address: String, pub has_address: bool,
                           pub tag: String, pub name_tag: String, pub edit_tag: String, pub maps_tag: String }
        impl Precomputed {
            fn tap(&mut self) { self.taps += 1; }
            pub fn fill(&mut self, n: usize) {
                self.places = (0..n).map(|i| Place { name: format!("Place {i}"), address: if i % 2 == 0 { format!("{i} Main St") } else { String::new() },
                    has_address: i % 2 == 0, tag: format!("destinations-item-{i}"), name_tag: format!("destinations-item-{i}-name"),
                    edit_tag: format!("destinations-item-{i}-edit"), maps_tag: format!("destinations-item-{i}-maps") }).collect();
            }
        }
        view {
            Column {
                Button("tap", action: tap)
                for place, index in places {
                    Card(id: place.tag) {
                        Text(place.name, id: place.name_tag)
                        Card(id: place.edit_tag) { Text("edit") }
                        if place.has_address { Card(id: place.maps_tag) { Text(place.address) } }
                    }
                }
            }
        }
    }
}

pub mod exprs {
    use twinui::screen;
    // The same screen with the values as view expressions.
    screen! {
        pub struct Expressions { places: Vec<Spot>, taps: i32 }
        pub struct Spot { pub name: String, pub address: String }
        impl Expressions {
            fn tap(&mut self) { self.taps += 1; }
            pub fn fill(&mut self, n: usize) {
                self.places = (0..n).map(|i| Spot { name: format!("Place {i}"), address: if i % 2 == 0 { format!("{i} Main St") } else { String::new() } }).collect();
            }
        }
        view {
            Column {
                Button("tap", action: tap)
                for place, index in places {
                    Card(id: format!("destinations-item-{index}")) {
                        Text(place.name, id: format!("destinations-item-{index}-name"))
                        Card(id: format!("destinations-item-{index}-edit")) { Text("edit") }
                        if !place.address.is_empty() { Card(id: format!("destinations-item-{index}-maps")) { Text(place.address) } }
                    }
                }
            }
        }
    }
}

pub mod panics {
    use twinui::screen;
    screen! {
        pub struct Initials { pub name: String }
        impl Initials {
            fn rename(&mut self) { self.name = "Émile".into(); }
        }
        view {
            Column {
                Button("rename", action: rename)
                // The first letter, by bytes: fine for "" and "Ada", a panic for "Émile".
                Text(&name[..name.len().min(1)])
            }
        }
    }
}
