//! Setting the app up, one step at a time: a component with named slots at the screen's root.

twinui::screen! {
    pub struct Setup {
        step: i32,
        name: String,
        phone: String,
        email: String,
        team: String,
        role: String,
        city: String,
        notes: String,
        reminders: bool,
        share_location: bool,
        night: bool,
        roles: Vec<Choice>,
        skipped: bool,
    }

    pub struct Choice {
        pub words: String,
        pub key: String,
        pub chosen: bool,
    }

    impl Setup {
        fn back(&mut self) {}
        fn next(&mut self) {}
        fn skip(&mut self) {}
        fn dismiss(&mut self) {}
        fn choose(&mut self, index: u32) {}
        fn heading(&self) -> String { String::new() }
        fn ready(&self) -> bool { false }
    }

    view(on_back: back) {
        Step(heading: heading) {
            dots {
                Row(gap: 0, padding_end: 44, margin_bottom: xl) {
                    Icon("chevron.left", size: 20, color: primary, label: "Back", action: back, frame: 44, id: "setup-back")
                    Row(gap: sm, justify: center) {
                        Box(width: if step == 0 { 24 } else { 8 }, height: 8, radius: radius_sm, background: primary)
                        Box(width: if step == 1 { 24 } else { 8 }, height: 8, radius: radius_sm, background: if step >= 1 { primary } else { border })
                        Box(width: if step == 2 { 24 } else { 8 }, height: 8, radius: radius_sm, background: if step >= 2 { primary } else { border })
                        Box(width: if step == 3 { 24 } else { 8 }, height: 8, radius: radius_sm, background: if step >= 3 { primary } else { border })
                    }
                }
            }
            footer {
                Primary(words: "Continue", tag: "setup-next", tap: next)
                if step > 0 {
                    Text("Skip for now", color: text_secondary, action: skip, id: "setup-skip", padding_y: sm, align: center)
                }
            }
            if step == 0 {
                Text("Tell the crew who you are. Only your team sees this.", color: text_secondary, margin_bottom: lg)
                Field(heading: "Name", value: name, hint: "Your name", tag: "setup-name")
                Field(heading: "Phone", value: phone, hint: "A number the crew can call", tag: "setup-phone")
                Field(heading: "Email", value: email, hint: "you@example.com", tag: "setup-email")
                Section(symbol: "info.circle", heading: "Why we ask", tag: "setup-why", tap: skip, open: skipped) {
                    Text("The crew calls this number when you're late to a stop.", color: text_secondary)
                    Text("You can change it any time in Settings.", style: caption, color: text_secondary)
                }
            }
            if step == 1 {
                Text("What do you do on a trip?", color: text_secondary, margin_bottom: lg)
                Flow(gap: sm) {
                    for choice, index in roles {
                        Chip(words: choice.words, tag: choice.key, chosen: choice.chosen, tap: choose(index))
                    }
                }
                Field(heading: "Team", value: team, hint: "Your team's name", tag: "setup-team")
                Field(heading: "City", value: city, hint: "Where you're based", tag: "setup-city")
                Line(heading: "Lead trips") {
                    Toggle("Lead trips", bind: night, id: "setup-lead")
                }
            }
            if step == 2 {
                Text("How should we reach you?", color: text_secondary, margin_bottom: lg)
                Card(gap: md, padding: md, background: surface, border: border, radius: radius_lg) {
                    Line(heading: "Reminders before a trip") {
                        Toggle("Reminders", bind: reminders, id: "setup-reminders")
                    }
                    Divider(color: border)
                    Line(heading: "Share my location on a trip") {
                        Toggle("Location", bind: share_location, id: "setup-location")
                    }
                    Divider(color: border)
                    Line(heading: "Dark at night") {
                        Toggle("Night", bind: night, id: "setup-night")
                    }
                }
                TextField(notes, placeholder: "Anything else the crew should know", lines: 4, background: surface,
                          border: border, id: "setup-notes", margin_top: md)
            }
            if step == 3 {
                Column(gap: md, align: center, padding_y: xl) {
                    Badge(count: "4") {
                        Icon("checkmark.circle.fill", size: 64, color: success, decorative: true)
                    }
                    Text("You're set", style: title, color: text)
                    Text(name, color: text_secondary)
                    Text(team, color: text_secondary)
                }
                Section(symbol: "person.circle", heading: "What the crew sees", tag: "setup-preview", tap: skip, open: ready) {
                    Line(heading: "Name") { Text(name, color: text_secondary) }
                    Line(heading: "Phone") { Text(phone, color: text_secondary) }
                    Line(heading: "Team") { Text(team, color: text_secondary) }
                    Line(heading: "City") { Text(city, color: text_secondary) }
                }
            }
        }
    }
}
