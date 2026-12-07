//! A test-only app, never built: twinui's tests read its screens as the CLI does (README.md).

mod components;
mod guest;
mod settings;
mod setup;

twinui::screen! {
    /// An event and its sessions: each session a big row, with rows of the guests in it.
    pub struct Event {
        title: String,
        starts: String,
        sessions: Vec<Session>,
        guests: Vec<Guest>,
        open: String,
        query: String,
        note: String,
        publishing: bool,
        cancelling: bool,
        saving: bool,
        inviting: bool,
        offline: bool,
        picked: i32,
    }

    pub struct Session {
        pub name: String,
        pub room: String,
        pub begins: String,
        pub ends: String,
        pub notes: Option<String>,
        pub track: String,
        pub waitlist: i32,
        pub done: bool,
        pub dropped: bool,
        pub hours: f64,
        pub seats: i32,
    }

    pub struct Guest {
        pub name: String,
        pub email: String,
        pub company: String,
        pub host: bool,
        pub confirmed: bool,
    }

    impl Event {
        fn back(&mut self) {}
        fn dismiss(&mut self) {}
        fn pick(&mut self, index: u32) {}
        fn begin(&mut self, index: u32) {}
        fn drop_session(&mut self, index: u32) {}
        fn remove(&mut self, index: u32) {}
        fn seat(&mut self, guest: u32) {}
        fn write(&mut self, index: u32) {}
        fn moved(&mut self, from: u32, to: u32) {}
        fn add_session(&mut self) {}
        fn invite(&mut self) {}
        fn publish(&mut self) {}
        fn confirm(&mut self) {}
        fn cancel_event(&mut self) {}
        fn save(&mut self) {}
        fn retry(&mut self) {}
        fn summary(&self) -> String { String::new() }
        fn remaining(&self) -> String { String::new() }
        fn progress(&self) -> f64 { 0.0 }
        fn has_sessions(&self) -> bool { false }
    }

    view(on_back: back) {
        Column(background: background) {
            Header(heading: title, tag: "event-title")
            if offline {
                Row(gap: sm, padding: sm, background: warning, id: "event-offline") {
                    Icon("exclamationmark.triangle.fill", size: 16, color: on_primary, decorative: true)
                    Text("Offline: changes wait until you're back", color: on_primary, fill: true)
                    Button("Retry", action: retry, style: plain, id: "event-retry")
                }
            }
            Scroll(gap: md, padding_x: lg, padding_y: md, id: "event-scroll") {
                Card(gap: sm, padding: md, background: surface, border: border, radius: radius_lg, id: "event-summary") {
                    Row(gap: sm) {
                        Icon("calendar", size: 20, color: primary, decorative: true)
                        Column(gap: xxs, fill: true) {
                            Text(title, style: subtitle, color: text, lines: 1)
                            Text(starts, style: caption, color: text_secondary)
                        }
                        Badge(count: remaining) {
                            Icon("ticket.fill", size: 24, color: primary, label: "Sessions to come", frame: 44)
                        }
                    }
                    Progress(progress, height: 6, radius: 3, color: primary, track: border, id: "event-progress")
                    Line(heading: "Summary") { Text(summary, color: text_secondary) }
                    Line(heading: "Guests") {
                        Text(guests.len(), color: text_secondary)
                        Icon("person.2.fill", size: 14, color: text_secondary, decorative: true)
                    }
                }
                Row(gap: sm) {
                    Chip(words: "All", tag: "event-filter-all", chosen: open == "", tap: set(open, ""))
                    Chip(words: "To come", tag: "event-filter-coming", chosen: open == "coming", tap: set(open, "coming"))
                    Chip(words: "Over", tag: "event-filter-over", chosen: open == "over", tap: set(open, "over"))
                    Spacer()
                    Icon("square.and.arrow.up", size: 18, color: primary, label: "Invite", action: invite, frame: 44, id: "event-invite")
                }
                TextField(query, placeholder: "Find a session", id: "event-search", background: surface, border: border, height: 44)
                if !has_sessions {
                    Column(gap: sm, padding: xl, align: center, id: "event-empty") {
                        Icon("calendar", size: 40, color: text_secondary, decorative: true)
                        Text("No sessions yet", style: subtitle, color: text)
                        Text("Add the talks and workshops, in the order they run.", color: text_secondary, align: center)
                        Primary(words: "Add a session", tag: "event-empty-add", tap: add_session)
                    }
                } else {
                    for session, index in sessions, reorder: moved {
                        Card(gap: sm, padding: md, background: if session.done { surface } else { background },
                             border: if session.waitlist > 10 { danger } else if session.waitlist > 0 { warning } else { border },
                             border_width: if session.waitlist > 10 { 2 } else { 1 }, radius: radius_lg,
                             id: format!("event-session-{index}")) {
                            Row(gap: sm, action: pick(index), id: format!("event-session-{index}-head")) {
                                Text(format!("{}", index + 1), style: caption, color: on_primary, background: primary,
                                     frame: 28, radius: radius_lg, align: center)
                                Column(gap: xxs, fill: true) {
                                    Text(session.name, style: subtitle, color: text, lines: 1, id: session.name)
                                    Text(session.room, style: caption, color: text_secondary, lines: 2)
                                }
                                if session.done {
                                    Icon("checkmark.circle.fill", size: 22, color: success, label: "Over")
                                } else {
                                    if session.dropped {
                                        Icon("arrow.clockwise", size: 22, color: text_secondary, label: "Dropped")
                                    } else {
                                        Icon("info.circle", size: 22, color: border, decorative: true)
                                    }
                                }
                            }
                            Row(gap: md) {
                                Column(gap: xxs, fill: true) {
                                    Text("Begins", style: caption, color: text_secondary)
                                    Text(session.begins, color: text, id: format!("event-session-{index}-begins"))
                                }
                                Column(gap: xxs, fill: true) {
                                    Text("Ends", style: caption, color: text_secondary)
                                    Text(session.ends, color: text)
                                }
                                Column(gap: xxs, fill: true) {
                                    Text("Length", style: caption, color: text_secondary)
                                    Text(format!("{:.1} h", session.hours), color: text)
                                }
                                Column(gap: xxs, fill: true) {
                                    Text("Seats", style: caption, color: text_secondary)
                                    Text(session.seats, color: text)
                                }
                            }
                            if session.waitlist > 0 {
                                Row(gap: xs, padding_x: sm, padding_y: xs, radius: radius_md,
                                    background: if session.waitlist > 10 { danger } else { warning }) {
                                    Icon("person.2.fill", size: 12, color: on_primary, decorative: true)
                                    Text(format!("{} waiting · {}", session.waitlist, session.track), style: caption, color: on_primary)
                                }
                            }
                            Text(session.notes, color: text_secondary, lines: 3)
                            Section(symbol: "person.2.fill", heading: "Who's coming", tag: format!("event-session-{index}-guests"),
                                    tap: pick(index), open: picked == index as i32) {
                                Flow(gap: sm) {
                                    for guest, at in guests {
                                        Row(gap: xs, action: seat(at), id: guest.name,
                                            padding_x: sm, padding_y: xs, radius: radius_md,
                                            background: if guest.confirmed { surface } else { background }, border: border) {
                                            if guest.host { Icon("star.fill", size: 12, color: warning, decorative: true) }
                                            Text(guest.name, style: caption, color: text)
                                            Text(guest.company, style: caption, color: text_secondary)
                                        }
                                    }
                                }
                                Line(heading: format!("{} seats in {}", session.seats, session.room)) {
                                    Button("Write to them", action: write(index), style: plain, id: format!("event-session-{index}-write"))
                                }
                            }
                            Row(gap: sm) {
                                if !session.done && !session.dropped {
                                    Button("Begin", action: begin(index), style: prominent, id: format!("event-session-{index}-begin"), fill: true)
                                    Button("Drop", action: drop_session(index), style: plain, id: format!("event-session-{index}-drop"))
                                } else {
                                    Text(if session.done { "Over" } else { "Dropped" }, color: text_secondary, fill: true)
                                }
                                Button("Remove", action: remove(index), style: destructive, id: format!("event-session-{index}-remove"))
                            }
                        }
                    }
                }
                Primary(words: "Add a session", tag: "event-add", tap: add_session)
                Section(symbol: "note.text", heading: "Notes", tag: "event-notes", tap: set(open, "notes"), open: open == "notes") {
                    TextField(note, placeholder: "Anything the organisers should know", lines: 4, background: surface, border: border, id: "event-note")
                    Text("Everyone organising sees these.", style: caption, color: text_secondary)
                }
                Section(symbol: "person.2.fill", heading: "Guests", tag: "event-guests", tap: set(open, "guests"), open: open == "guests") {
                    for guest, at in guests {
                        Row(gap: sm, id: format!("event-guest-{at}")) {
                            Badge(count: at + 1) {
                                Icon("person.circle", size: 32, color: text_secondary, decorative: true)
                            }
                            Column(gap: xxs, fill: true) {
                                Text(guest.name, color: text, lines: 1)
                                Text(guest.email, style: caption, color: text_secondary)
                            }
                            if guest.confirmed {
                                Icon("checkmark", size: 14, color: success, label: "Confirmed")
                            } else {
                                Text("No reply", style: caption, color: warning)
                            }
                            Icon("envelope", size: 16, color: on_primary, label: "Write", action: write(at), frame: 44,
                                 radius: radius_lg, background: success, id: format!("event-guest-{at}-write"))
                        }
                    }
                }
                Row(gap: sm, padding_top: md) {
                    Button("Cancel the event", action: cancel_event, style: destructive, id: "event-cancel")
                    Spacer()
                    Button("Publish", action: publish, style: prominent, id: "event-publish")
                }
                Modal(shown: inviting, on_dismiss: dismiss) {
                    Column(gap: sm, padding: lg) {
                        Text("Invite", style: subtitle, color: text)
                        for guest, at in guests {
                            Line(heading: guest.name) {
                                Toggle("Invited", bind: inviting)
                            }
                        }
                        Primary(words: "Done", tag: "event-invite-done", tap: dismiss)
                    }
                }
            }
            Dialog(shown: publishing, heading: "Publish the event?", message: summary) {
                top { Icon("calendar", size: 40, color: primary, decorative: true) }
                Primary(words: "Publish", tag: "event-confirm", tap: confirm)
                Button("Not yet", action: dismiss, style: plain, id: "event-confirm-cancel")
            }
            Dialog(shown: cancelling, heading: "Cancel the event?", message: "Every guest gets an email.") {
                Button("Cancel it", action: cancel_event, style: destructive, id: "event-cancel-confirm")
                Button("Keep it", action: dismiss, style: plain)
            }
            Modal(shown: saving, dismiss_outside: false) {
                Column(gap: sm, padding: xl, align: center) {
                    Progress(progress, width: 160, color: primary)
                    Text("Saving…", color: text_secondary)
                }
            }
        }
    }
}
