//! A test-only app, never built: twinui's tests read its screens as the CLI does (README.md).

mod components;
mod member;
mod settings;
mod setup;

twinui::screen! {
    /// A trip and its stops: each stop a big row, with rows of the crew in it.
    pub struct Trip {
        title: String,
        starts: String,
        stops: Vec<Stop>,
        crew: Vec<Member>,
        open: String,
        query: String,
        note: String,
        confirming: bool,
        leaving: bool,
        saving: bool,
        sharing: bool,
        offline: bool,
        picked: i32,
    }

    pub struct Stop {
        pub name: String,
        pub address: String,
        pub arrive: String,
        pub depart: String,
        pub notes: Option<String>,
        pub risk: String,
        pub level: i32,
        pub done: bool,
        pub skipped: bool,
        pub distance: f64,
        pub people: i32,
    }

    pub struct Member {
        pub name: String,
        pub phone: String,
        pub role: String,
        pub lead: bool,
        pub ready: bool,
    }

    impl Trip {
        fn back(&mut self) {}
        fn dismiss(&mut self) {}
        fn pick(&mut self, index: u32) {}
        fn arrive(&mut self, index: u32) {}
        fn skip(&mut self, index: u32) {}
        fn remove(&mut self, index: u32) {}
        fn assign(&mut self, member: u32) {}
        fn call(&mut self, index: u32) {}
        fn moved(&mut self, from: u32, to: u32) {}
        fn add_stop(&mut self) {}
        fn share(&mut self) {}
        fn start(&mut self) {}
        fn confirm(&mut self) {}
        fn leave(&mut self) {}
        fn save(&mut self) {}
        fn retry(&mut self) {}
        fn summary(&self) -> String { String::new() }
        fn remaining(&self) -> String { String::new() }
        fn progress(&self) -> f64 { 0.0 }
        fn has_stops(&self) -> bool { false }
    }

    view(on_back: back) {
        Column(background: background) {
            Header(heading: title, tag: "trip-title")
            if offline {
                Row(gap: sm, padding: sm, background: warning, id: "trip-offline") {
                    Icon("exclamationmark.triangle.fill", size: 16, color: on_primary, decorative: true)
                    Text("Offline: changes wait until you're back", color: on_primary, fill: true)
                    Button("Retry", action: retry, style: plain, id: "trip-retry")
                }
            }
            Scroll(gap: md, padding_x: lg, padding_y: md, id: "trip-scroll") {
                Card(gap: sm, padding: md, background: surface, border: border, radius: radius_lg, id: "trip-summary") {
                    Row(gap: sm) {
                        Icon("mappin.and.ellipse", size: 20, color: primary, decorative: true)
                        Column(gap: xxs, fill: true) {
                            Text(title, style: subtitle, color: text, lines: 1)
                            Text(starts, style: caption, color: text_secondary)
                        }
                        Badge(count: remaining) {
                            Icon("mappin", size: 24, color: primary, label: "Stops left", frame: 44)
                        }
                    }
                    Progress(progress, height: 6, radius: 3, color: primary, track: border, id: "trip-progress")
                    Line(heading: "Summary") { Text(summary, color: text_secondary) }
                    Line(heading: "Crew") {
                        Text(crew.len(), color: text_secondary)
                        Icon("person.2.fill", size: 14, color: text_secondary, decorative: true)
                    }
                }
                Row(gap: sm) {
                    Chip(words: "All", tag: "trip-filter-all", chosen: open == "", tap: set(open, ""))
                    Chip(words: "Left", tag: "trip-filter-left", chosen: open == "left", tap: set(open, "left"))
                    Chip(words: "Done", tag: "trip-filter-done", chosen: open == "done", tap: set(open, "done"))
                    Spacer()
                    Icon("square.and.arrow.up", size: 18, color: primary, label: "Share", action: share, frame: 44, id: "trip-share")
                }
                TextField(query, placeholder: "Find a stop", id: "trip-search", background: surface, border: border, height: 44)
                if !has_stops {
                    Column(gap: sm, padding: xl, align: center, id: "trip-empty") {
                        Icon("location", size: 40, color: text_secondary, decorative: true)
                        Text("No stops yet", style: subtitle, color: text)
                        Text("Add the places this trip goes, in order.", color: text_secondary, align: center)
                        Primary(words: "Add a stop", tag: "trip-empty-add", tap: add_stop)
                    }
                } else {
                    for stop, index in stops, reorder: moved {
                        Card(gap: sm, padding: md, background: if stop.done { surface } else { background },
                             border: if stop.level > 1 { danger } else if stop.level > 0 { warning } else { border },
                             border_width: if stop.level > 1 { 2 } else { 1 }, radius: radius_lg,
                             id: format!("trip-stop-{index}")) {
                            Row(gap: sm, action: pick(index), id: format!("trip-stop-{index}-head")) {
                                Text(format!("{}", index + 1), style: caption, color: on_primary, background: primary,
                                     frame: 28, radius: radius_lg, align: center)
                                Column(gap: xxs, fill: true) {
                                    Text(stop.name, style: subtitle, color: text, lines: 1, id: stop.name)
                                    Text(stop.address, style: caption, color: text_secondary, lines: 2)
                                }
                                if stop.done {
                                    Icon("checkmark.circle.fill", size: 22, color: success, label: "Done")
                                } else {
                                    if stop.skipped {
                                        Icon("arrow.clockwise", size: 22, color: text_secondary, label: "Skipped")
                                    } else {
                                        Icon("info.circle", size: 22, color: border, decorative: true)
                                    }
                                }
                            }
                            Row(gap: md) {
                                Column(gap: xxs, fill: true) {
                                    Text("Arrive", style: caption, color: text_secondary)
                                    Text(stop.arrive, color: text, id: format!("trip-stop-{index}-arrive"))
                                }
                                Column(gap: xxs, fill: true) {
                                    Text("Depart", style: caption, color: text_secondary)
                                    Text(stop.depart, color: text)
                                }
                                Column(gap: xxs, fill: true) {
                                    Text("Distance", style: caption, color: text_secondary)
                                    Text(format!("{:.1} km", stop.distance), color: text)
                                }
                                Column(gap: xxs, fill: true) {
                                    Text("People", style: caption, color: text_secondary)
                                    Text(stop.people, color: text)
                                }
                            }
                            if stop.level > 0 {
                                Row(gap: xs, padding_x: sm, padding_y: xs, radius: radius_md,
                                    background: if stop.level > 1 { danger } else { warning }) {
                                    Icon("exclamationmark.triangle.fill", size: 12, color: on_primary, decorative: true)
                                    Text(format!("{} risk", stop.risk), style: caption, color: on_primary)
                                }
                            }
                            Text(stop.notes, color: text_secondary, lines: 3)
                            Section(symbol: "person.2.fill", heading: "Who's going", tag: format!("trip-stop-{index}-crew"),
                                    tap: pick(index), open: picked == index as i32) {
                                Flow(gap: sm) {
                                    for member, at in crew {
                                        Row(gap: xs, action: assign(at), id: member.name,
                                            padding_x: sm, padding_y: xs, radius: radius_md,
                                            background: if member.ready { surface } else { background }, border: border) {
                                            if member.lead { Icon("star.fill", size: 12, color: warning, decorative: true) }
                                            Text(member.name, style: caption, color: text)
                                            Text(member.role, style: caption, color: text_secondary)
                                        }
                                    }
                                }
                                Line(heading: format!("{} at {}", stop.people, stop.name)) {
                                    Button("Call ahead", action: call(index), style: plain, id: format!("trip-stop-{index}-call"))
                                }
                            }
                            Row(gap: sm) {
                                if !stop.done && !stop.skipped {
                                    Button("Arrived", action: arrive(index), style: prominent, id: format!("trip-stop-{index}-arrived"), fill: true)
                                    Button("Skip", action: skip(index), style: plain, id: format!("trip-stop-{index}-skip"))
                                } else {
                                    Text(if stop.done { "Arrived" } else { "Skipped" }, color: text_secondary, fill: true)
                                }
                                Button("Remove", action: remove(index), style: destructive, id: format!("trip-stop-{index}-remove"))
                            }
                        }
                    }
                }
                Primary(words: "Add a stop", tag: "trip-add", tap: add_stop)
                Section(symbol: "note.text", heading: "Notes", tag: "trip-notes", tap: set(open, "notes"), open: open == "notes") {
                    TextField(note, placeholder: "Anything the crew should know", lines: 4, background: surface, border: border, id: "trip-note")
                    Text("Everyone on the trip sees these.", style: caption, color: text_secondary)
                }
                Section(symbol: "person.2.fill", heading: "Crew", tag: "trip-crew", tap: set(open, "crew"), open: open == "crew") {
                    for member, at in crew {
                        Row(gap: sm, id: format!("trip-crew-{at}")) {
                            Badge(count: at + 1) {
                                Icon("person.circle", size: 32, color: text_secondary, decorative: true)
                            }
                            Column(gap: xxs, fill: true) {
                                Text(member.name, color: text, lines: 1)
                                Text(member.phone, style: caption, color: text_secondary)
                            }
                            if member.ready {
                                Icon("checkmark", size: 14, color: success, label: "Ready")
                            } else {
                                Text("Not ready", style: caption, color: warning)
                            }
                            Icon("phone.fill", size: 16, color: on_primary, label: "Call", action: call(at), frame: 44,
                                 radius: radius_lg, background: success, id: format!("trip-crew-{at}-call"))
                        }
                    }
                }
                Row(gap: sm, padding_top: md) {
                    Button("Leave the trip", action: leave, style: destructive, id: "trip-leave")
                    Spacer()
                    Button("Start", action: start, style: prominent, id: "trip-start")
                }
                Modal(shown: sharing, on_dismiss: dismiss) {
                    Column(gap: sm, padding: lg) {
                        Text("Share with", style: subtitle, color: text)
                        for member, at in crew {
                            Line(heading: member.name) {
                                Toggle("Shared", bind: sharing)
                            }
                        }
                        Primary(words: "Done", tag: "trip-share-done", tap: dismiss)
                    }
                }
            }
            Dialog(shown: confirming, heading: "Start the trip?", message: summary) {
                top { Icon("mappin.and.ellipse", size: 40, color: primary, decorative: true) }
                Primary(words: "Start", tag: "trip-confirm", tap: confirm)
                Button("Not yet", action: dismiss, style: plain, id: "trip-confirm-cancel")
            }
            Dialog(shown: leaving, heading: "Leave the trip?", message: "The crew will see you left.") {
                Button("Leave", action: leave, style: destructive, id: "trip-leave-confirm")
                Button("Stay", action: dismiss, style: plain)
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
