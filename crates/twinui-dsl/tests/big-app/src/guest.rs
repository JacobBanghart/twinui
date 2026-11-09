//! A guest's page: sections of fields, a screen-local component with optional parameters, and
//! their tickets, each a row with a form in a dialog.

twinui::screen! {
    pub struct Guest {
        open: String,
        name: String,
        nickname: String,
        phone: String,
        email: String,
        arrives: String,
        company: String,
        bio: String,
        topics: String,
        hotel: String,
        hotel_phone: String,
        notes: String,
        assistant_name: String,
        assistant_email: String,
        website: String,
        size: String,
        tickets: Vec<Ticket>,
        editing: bool,
        ticket_name: String,
        ticket_kind: String,
        ticket_notes: String,
        removing: bool,
        saved: bool,
    }

    pub struct Ticket {
        pub name: String,
        pub kind: String,
        pub notes: Option<String>,
        pub vip: bool,
        pub scans: i32,
    }

    impl Guest {
        fn back(&mut self) {}
        fn dismiss(&mut self) {}
        fn save(&mut self) {}
        fn add_ticket(&mut self) {}
        fn edit_ticket(&mut self, index: u32) {}
        fn star(&mut self, index: u32) {}
        fn remove_ticket(&mut self, index: u32) {}
        fn save_ticket(&mut self) {}
        fn confirm_remove(&mut self) {}
        fn tidy(&mut self) {}
        fn initials(&self) -> String { String::new() }
        fn has_tickets(&self) -> bool { false }
    }

    // A field with what a use may leave out: its height, lines, keyboard and what runs on a change.
    component Entry(heading, value, hint, tag, field_height?, lines?, keyboard?, on_change?) {
        Column(padding_bottom: md) {
            Text(heading, style: caption, color: text_secondary, margin_bottom: xs)
            TextField(value, placeholder: hint, id: tag, background: surface, border: border, height: field_height,
                      lines: lines, keyboard: keyboard, on_change: on_change, capitalize: sentences)
        }
    }

    view(on_back: back) {
        Column(background: background) {
            Header(heading: name, tag: "guest-title")
            Scroll(gap: md, padding_x: lg, padding_y: md, id: "guest-scroll") {
                Column(gap: sm, align: center, padding_y: lg) {
                    Badge(count: tickets.len()) {
                        Text(initials, style: title, color: on_primary, background: primary, frame: 72, radius: radius_lg, align: center)
                    }
                    Text(name, style: title, color: text)
                    Text(company, color: text_secondary)
                    if saved {
                        Row(gap: xs) {
                            Icon("checkmark.circle.fill", size: 14, color: success, decorative: true)
                            Text("Saved", style: caption, color: success)
                        }
                    }
                }
                Section(symbol: "person.fill", heading: "About", tag: "guest-about", tap: set(open, "about"), open: open == "about") {
                    Entry(heading: "Name", value: name, hint: "Their name", tag: "guest-name", on_change: tidy)
                    Entry(heading: "Goes by", value: nickname, hint: "What the badge says", tag: "guest-nickname")
                    Entry(heading: "Arrives", value: arrives, hint: "YYYY-MM-DD", tag: "guest-arrives", keyboard: number)
                    Text("Shirt size", style: caption, color: text_secondary)
                    Row(gap: sm) {
                        Chip(words: "S", tag: "guest-size-s", chosen: size == "s", tap: set(size, "s"))
                        Chip(words: "M", tag: "guest-size-m", chosen: size == "", tap: set(size, ""))
                        Chip(words: "L", tag: "guest-size-l", chosen: size == "l", tap: set(size, "l"))
                    }
                }
                Section(symbol: "envelope", heading: "Reaching them", tag: "guest-reach", tap: set(open, "reach"), open: open == "reach") {
                    Entry(heading: "Phone", value: phone, hint: "Their number", tag: "guest-phone", keyboard: phone)
                    Entry(heading: "Email", value: email, hint: "name@example.com", tag: "guest-email", keyboard: email)
                    Card(gap: sm, padding: md, background: background, border: border, radius: radius_md) {
                        Text("Their assistant", style: subtitle, color: text)
                        Entry(heading: "Name", value: assistant_name, hint: "Who books for them", tag: "guest-assistant-name")
                        Entry(heading: "Email", value: assistant_email, hint: "name@example.com", tag: "guest-assistant-email", keyboard: email)
                        Entry(heading: "Website", value: website, hint: "example.com", tag: "guest-website")
                    }
                }
                Section(symbol: "music.note", heading: "Their talk", tag: "guest-talk", tap: set(open, "talk"), open: open == "talk") {
                    Entry(heading: "Company", value: company, hint: "Where they work", tag: "guest-company")
                    Entry(heading: "Bio", value: bio, hint: "Two lines for the program", tag: "guest-bio", lines: 3)
                    Entry(heading: "Topics", value: topics, hint: "What they'll speak about", tag: "guest-topics", lines: 3)
                    Row(gap: sm) {
                        Column(fill: true) {
                            Entry(heading: "Hotel", value: hotel, hint: "Where they stay", tag: "guest-hotel")
                        }
                        Column(fill: true) {
                            Entry(heading: "Hotel's phone", value: hotel_phone, hint: "A number", tag: "guest-hotel-phone", keyboard: phone)
                        }
                    }
                    Row(gap: xs, padding: sm, radius: radius_md, background: surface) {
                        Icon("info.circle", size: 14, color: text_secondary, decorative: true)
                        Text("The program prints the bio as written.", style: caption, color: text_secondary, fill: true)
                    }
                }
                Section(symbol: "note.text", heading: "Notes", tag: "guest-notes", tap: set(open, "notes"), open: open == "notes") {
                    Entry(heading: "Notes", value: notes, hint: "Anything else", tag: "guest-notes-field", field_height: 120, lines: 5)
                }
                Section(symbol: "ticket.fill", heading: "Tickets", tag: "guest-tickets", tap: set(open, "tickets"), open: open == "tickets") {
                    if has_tickets {
                        for ticket, index in tickets {
                            Row(gap: sm, padding_y: sm, id: ticket.name) {
                                Icon(if ticket.vip { "star.fill" } else { "ticket.fill" }, size: 18,
                                     color: if ticket.vip { warning } else { primary }, label: "Star", action: star(index), frame: 44)
                                Column(gap: xxs, fill: true, action: edit_ticket(index), id: format!("guest-ticket-{index}")) {
                                    Text(ticket.name, color: text, lines: 1)
                                    Text(ticket.kind, style: caption, color: text_secondary, lines: 2)
                                    Text(ticket.notes, style: caption, color: text_secondary, lines: 1)
                                    if ticket.scans > 0 {
                                        Text(format!("{} scans", ticket.scans), style: caption, color: primary)
                                    }
                                }
                                Icon("trash.fill", size: 16, color: danger, label: "Remove", action: remove_ticket(index), frame: 44,
                                     id: format!("guest-ticket-{index}-remove"))
                            }
                            Divider(color: border)
                        }
                    } else {
                        Text("No tickets yet.", color: text_secondary)
                    }
                    Button("Add a ticket", action: add_ticket, style: plain, id: "guest-ticket-add")
                }
                Primary(words: "Save", tag: "guest-save", tap: save)
            }
            Modal(shown: editing, on_dismiss: dismiss, max_width: 400, margin: lg, id: "guest-ticket-form") {
                Column(gap: sm, padding: lg, background: background, radius: radius_lg) {
                    Text("A ticket", style: subtitle, color: text)
                    Field(heading: "Name", value: ticket_name, hint: "Whose name it's in", tag: "guest-ticket-name")
                    Field(heading: "Kind", value: ticket_kind, hint: "Day pass, workshop, dinner", tag: "guest-ticket-kind")
                    Entry(heading: "Notes", value: ticket_notes, hint: "A table, a seat, a plus-one", tag: "guest-ticket-notes", lines: 3)
                    Row(gap: sm) {
                        Button("Cancel", action: dismiss, style: plain, fill: true)
                        Button("Save", action: save_ticket, style: prominent, id: "guest-ticket-save", fill: true)
                    }
                }
            }
            Dialog(shown: removing, heading: "Remove this ticket?", message: "Its seat goes back on sale.") {
                top { Icon("trash.fill", size: 40, color: danger, decorative: true) }
                Button("Remove", action: confirm_remove, style: destructive, id: "guest-ticket-remove-confirm")
                Button("Keep it", action: dismiss, style: plain)
            }
        }
    }
}
