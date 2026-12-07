//! Navigation a normal app needs. Main is a tab bar (Inbox, People, Settings), each tab a stack of
//! its own. Message and Person open with route parameters: `#[param] id` on their state makes a
//! `MessageRoute` and a `PersonRoute`, which the compiler checks like any struct, and each screen's
//! model gets its id before it enters, from a row, from another screen, from a link, from back,
//! or from the navigation the platform saved when the OS ended the app.
//!
//! A wrong argument is a compile error, as in any struct literal:
//!
//! ```compile_fail,E0308
//! twinui::navigation::push(navigation::PersonRoute { id: "three" });
//! ```
//!
//! ```compile_fail,E0063
//! twinui::navigation::push(navigation::PersonRoute {});
//! ```
//!
//! and a screen with parameters has no `ROUTE` to push it without them:
//!
//! ```compile_fail,E0599
//! twinui::navigation::push(navigation::Person::ROUTE);
//! ```

use std::sync::Mutex;

use twinui::navigation;

uniffi::setup_scaffolding!();

/// (id, sender's id, subject, body)
pub const MESSAGES: &[(u32, u32, &str, &str)] = &[
    (1, 2, "Lunch on Friday?", "There's a new place by the harbour. Noon?"),
    (2, 3, "The draft", "I've read it twice. Section three needs a picture."),
    (3, 1, "Photos from the trip", "Forty of them, the good ones first."),
];

/// (id, name, what they do)
pub const PEOPLE: &[(u32, &str, &str)] = &[
    (1, "Ada Lovelace", "Analyst"),
    (2, "Grace Hopper", "Rear admiral"),
    (3, "Alan Turing", "Mathematician"),
    (4, "Katherine Johnson", "Mathematician"),
];

/// The tabs, in Main's order.
pub const INBOX_TAB: u32 = 0;
pub const PEOPLE_TAB: u32 = 1;

/// What tests read of the screens' state (its fields are the screens' own).
impl Person {
    pub fn id_for_tests(&self) -> u32 {
        self.id
    }

    pub fn name_for_tests(&self) -> String {
        self.name.clone()
    }
}

impl Message {
    pub fn id_for_tests(&self) -> u32 {
        self.id
    }
}

impl Main {
    pub fn unread_for_tests(&self) -> i32 {
        self.unread
    }
}

/// The messages opened, for the process.
static READ: Mutex<Vec<u32>> = Mutex::new(Vec::new());

fn unread() -> i32 {
    let read = READ.lock().unwrap();
    MESSAGES.iter().filter(|m| !read.contains(&m.0)).count() as i32
}

fn person(id: u32) -> Option<&'static (u32, &'static str, &'static str)> {
    PEOPLE.iter().find(|p| p.0 == id)
}

/// At launch (twinui.toml `start`): the links the app is opened with.
#[uniffi::export]
pub fn start() {
    twinui::platform::on_link(|url| {
        open_link(url);
    });
}

/// `twinnav://person/3` and `twinnav://message/2`: that screen, on its tab's stack. False for
/// anything else.
pub fn open_link(url: &str) -> bool {
    let Some((kind, id)) = url.strip_prefix("twinnav://").and_then(|rest| rest.split_once('/')) else { return false };
    let Ok(id) = id.trim_end_matches('/').parse::<u32>() else { return false };
    let tab = |index| {
        // Choosing the tab already chosen would pop it to its root.
        if navigation::selected_tab() != Some(index) {
            navigation::select_tab(index);
        }
    };
    match kind {
        "person" if person(id).is_some() => {
            tab(PEOPLE_TAB);
            navigation::push(PersonRoute { id });
        }
        "message" if MESSAGES.iter().any(|m| m.0 == id) => {
            tab(INBOX_TAB);
            navigation::push(MessageRoute { id });
        }
        _ => return false,
    }
    true
}

twinui::screen! {
    /// The app's root: a tab bar, each tab the root of a stack of its own.
    pub struct Main {
        /// Messages not opened yet: the Inbox tab's badge.
        unread: i32,
    }

    impl Main {
        fn count(&mut self) {
            self.unread = unread();
        }
    }

    view(on_enter: count) {
        Tabs {
            Tab(Inbox, title: "Inbox", icon: "envelope", badge: unread)
            Tab(People, title: "People", icon: "person.2.fill")
            Tab(Settings, title: "Settings", icon: "gearshape")
        }
    }
}

twinui::screen! {
    /// The messages; a row opens one.
    pub struct Inbox {
        rows: Vec<Line>,
        /// How many times it has entered: switching tabs away and back is a visit too.
        visits: i32,
    }

    /// A message in the list.
    pub struct Line {
        pub subject: String,
        pub from: String,
        /// "New" until it's opened.
        pub status: String,
    }

    impl Inbox {
        fn load(&mut self) {
            self.visits += 1;
            let read = READ.lock().unwrap();
            self.rows = MESSAGES
                .iter()
                .map(|m| Line {
                    subject: m.2.into(),
                    from: person(m.1).map_or("", |p| p.1).into(),
                    status: if read.contains(&m.0) { String::new() } else { "New".into() },
                })
                .collect();
        }

        fn open(&mut self, index: u32) {
            if let Some(message) = MESSAGES.get(index as usize) {
                navigation::push(MessageRoute { id: message.0 });
            }
        }

        fn visits_line(&self) -> String {
            format!("Entered {} times", self.visits)
        }
    }

    view(on_enter: load) {
        List(rows, padding: 16, on_select: open, id: "inbox-list") |line, index| {
            header(gap: 4) {
                Text("Messages", style: title)
                Text(visits_line, style: caption, id: "inbox-visits")
            }
            Column(gap: 2, fill: true) {
                Text(line.subject, style: headline)
                Text(line.from, style: caption)
            }
            Text(line.status, style: caption)
        }
    }
}

twinui::screen! {
    /// One message, by its id.
    pub struct Message {
        /// Which message: its route parameter.
        #[param]
        id: u32,
        subject: String,
        from: String,
        from_id: u32,
        body: String,
    }

    impl Message {
        /// Its id is here before this runs: what to show, and it's read now.
        fn load(&mut self) {
            let Some(message) = MESSAGES.iter().find(|m| m.0 == self.id) else { return };
            self.subject = message.2.into();
            self.body = message.3.into();
            self.from_id = message.1;
            self.from = person(message.1).map_or("", |p| p.1).into();
            let mut read = READ.lock().unwrap();
            if !read.contains(&self.id) {
                read.push(self.id);
            }
            drop(read);
            MainModel::shared().update(|main| main.unread = unread());
        }

        fn back(&mut self) {
            navigation::back();
        }

        /// The sender, on this tab's stack.
        fn open_sender(&mut self) {
            navigation::push(PersonRoute { id: self.from_id });
        }

        fn sender(&self) -> String {
            format!("From {}", self.from)
        }
    }

    view(on_enter: load) {
        Column(gap: 12, padding: 16) {
            Button("‹ Back", action: back, style: plain, id: "message-back")
            Text(subject, style: title, id: "message-subject")
            Text(sender, action: open_sender, id: "message-from")
            Text(body)
        }
    }
}

twinui::screen! {
    /// Everyone; a row opens a person.
    pub struct People {
        people: Vec<Contact>,
    }

    pub struct Contact {
        pub name: String,
        pub role: String,
    }

    impl People {
        fn load(&mut self) {
            self.people = PEOPLE.iter().map(|p| Contact { name: p.1.into(), role: p.2.into() }).collect();
        }

        fn open(&mut self, index: u32) {
            if let Some(person) = PEOPLE.get(index as usize) {
                navigation::push(PersonRoute { id: person.0 });
            }
        }
    }

    view(on_enter: load) {
        List(people, padding: 16, on_select: open, id: "people-list") |person, index| {
            header {
                Text("Everyone", style: title)
            }
            Column(gap: 2, fill: true) {
                Text(person.name, style: headline)
                Text(person.role, style: caption)
            }
        }
    }
}

twinui::screen! {
    /// One person, by their id. Next person opens another Person over this one: back comes back
    /// to this one, with its id again.
    pub struct Person {
        /// Who: its route parameter.
        #[param]
        id: u32,
        name: String,
        role: String,
        /// How many times it has entered and exited: each push, back, tab switch.
        visits: i32,
        exits: i32,
    }

    impl Person {
        fn load(&mut self) {
            self.visits += 1;
            if let Some(person) = person(self.id) {
                self.name = person.1.into();
                self.role = person.2.into();
            }
        }

        fn left(&mut self) {
            self.exits += 1;
        }

        fn next(&mut self) {
            navigation::push(PersonRoute { id: self.id % PEOPLE.len() as u32 + 1 });
        }

        fn back(&mut self) {
            navigation::back();
        }

        fn summary(&self) -> String {
            format!("#{}, entered {}, exited {}", self.id, self.visits, self.exits)
        }
    }

    view(on_enter: load, on_exit: left) {
        Column(gap: 12, padding: 16) {
            Button("‹ Back", action: back, style: plain, id: "person-back")
            Text(name, style: title, id: "person-name")
            Text(role)
            Text(summary, style: caption, id: "person-visits")
            Button("Next person", action: next, id: "person-next")
        }
    }
}

twinui::screen! {
    /// A third tab: a stack of its own like the others.
    pub struct Settings {
        compact: bool,
    }

    impl Settings {
        fn open_grace(&mut self) {
            navigation::push(PersonRoute { id: 2 });
        }
    }

    view {
        Column(gap: 12, padding: 16) {
            Text("Preferences", style: title, id: "settings-title")
            Toggle("Compact rows", bind: compact)
            Button("Open Grace Hopper", action: open_grace, id: "settings-person")
            Text("Back leaves a tab's stack, then goes to Inbox (Android).", style: caption)
        }
    }
}
