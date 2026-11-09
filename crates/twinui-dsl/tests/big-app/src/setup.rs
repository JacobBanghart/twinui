//! Planning a new event, one step at a time: a component with named slots at the screen's root.

twinui::screen! {
    pub struct Setup {
        step: i32,
        name: String,
        date: String,
        email: String,
        venue: String,
        kind: String,
        city: String,
        notes: String,
        reminders: bool,
        listed: bool,
        waitlist: bool,
        kinds: Vec<Choice>,
        explained: bool,
    }

    pub struct Choice {
        pub words: String,
        pub key: String,
        pub chosen: bool,
    }

    impl Setup {
        fn back(&mut self) {}
        fn next(&mut self) {}
        fn save_draft(&mut self) {}
        fn dismiss(&mut self) {}
        fn choose(&mut self, index: u32) {}
        fn heading(&self) -> String { String::new() }
        fn ready(&self) -> bool { false }
    }

    view(on_back: back) {
        Step(heading: heading) {
            top {
                Row(gap: 0, padding_end: 44, margin_bottom: xl) {
                    Icon("chevron.left", size: 20, color: primary, label: "Back", action: back, frame: 44, id: "setup-back")
                    Row(gap: xs, justify: center) {
                        Text("Basics", style: caption, padding_x: sm, radius: radius_sm, color: if step == 0 { on_primary } else { text_secondary },
                             background: if step == 0 { primary } else { surface })
                        Text("Venue", style: caption, padding_x: sm, radius: radius_sm, color: if step == 1 { on_primary } else { text_secondary },
                             background: if step == 1 { primary } else if step > 1 { surface } else { background })
                        Text("Guests", style: caption, padding_x: sm, radius: radius_sm, color: if step == 2 { on_primary } else { text_secondary },
                             background: if step == 2 { primary } else if step > 2 { surface } else { background })
                        Text("Done", style: caption, padding_x: sm, radius: radius_sm, color: if step == 3 { on_primary } else { text_secondary },
                             background: if step == 3 { primary } else { background })
                    }
                }
            }
            footer {
                Primary(words: "Continue", tag: "setup-next", tap: next)
                if step > 0 {
                    Text("Save as a draft", color: text_secondary, action: save_draft, id: "setup-draft", padding_y: sm, align: center)
                }
            }
            if step == 0 {
                Text("Name the event. It heads every invitation.", color: text_secondary, margin_bottom: lg)
                Field(heading: "Name", value: name, hint: "What it's called", tag: "setup-name")
                Field(heading: "Date", value: date, hint: "YYYY-MM-DD", tag: "setup-date")
                Field(heading: "Host's email", value: email, hint: "you@example.com", tag: "setup-email")
                Section(symbol: "info.circle", heading: "Who sees this", tag: "setup-why", tap: dismiss, open: explained) {
                    Text("Guests see the name, the date and where replies go.", color: text_secondary)
                    Text("You can change them until the event is published.", style: caption, color: text_secondary)
                }
            }
            if step == 1 {
                Text("What kind of event is it?", color: text_secondary, margin_bottom: lg)
                Flow(gap: sm) {
                    for choice, index in kinds {
                        Chip(words: choice.words, tag: choice.key, chosen: choice.chosen, tap: choose(index))
                    }
                }
                Field(heading: "Venue", value: venue, hint: "A hall, a room, a garden", tag: "setup-venue")
                Field(heading: "City", value: city, hint: "Where it is", tag: "setup-city")
                Line(heading: "A waiting list when it's full") {
                    Toggle("Waiting list", bind: waitlist, id: "setup-waitlist")
                }
            }
            if step == 2 {
                Text("How should guests hear from you?", color: text_secondary, margin_bottom: lg)
                Card(gap: md, padding: md, background: surface, border: border, radius: radius_lg) {
                    Line(heading: "Remind guests the day before") {
                        Toggle("Reminders", bind: reminders, id: "setup-reminders")
                    }
                    Divider(color: border)
                    Line(heading: "List it on the public calendar") {
                        Toggle("Listed", bind: listed, id: "setup-listed")
                    }
                    Divider(color: border)
                    Line(heading: "Tell guests when seats open") {
                        Toggle("Seats", bind: waitlist, id: "setup-seats")
                    }
                }
                TextField(notes, placeholder: "Anything guests should know before they come", lines: 4, background: surface,
                          border: border, id: "setup-notes", margin_top: md)
            }
            if step == 3 {
                Column(gap: md, align: center, padding_y: xl) {
                    Badge(count: "4") {
                        Icon("checkmark.circle.fill", size: 64, color: success, decorative: true)
                    }
                    Text("It's ready to publish", style: title, color: text)
                    Text(name, color: text_secondary)
                    Text(venue, color: text_secondary)
                }
                Section(symbol: "envelope", heading: "The invitation", tag: "setup-preview", tap: dismiss, open: ready) {
                    Line(heading: "Name") { Text(name, color: text_secondary) }
                    Line(heading: "Date") { Text(date, color: text_secondary) }
                    Line(heading: "Venue") { Text(venue, color: text_secondary) }
                    Line(heading: "City") { Text(city, color: text_secondary) }
                }
            }
        }
    }
}
