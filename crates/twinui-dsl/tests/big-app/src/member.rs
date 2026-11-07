//! A crew member's profile: sections of fields, a screen-local component with optional
//! parameters, and their places, each a row with a form in a dialog.

twinui::screen! {
    pub struct Member {
        open: String,
        name: String,
        nickname: String,
        phone: String,
        email: String,
        birthday: String,
        blood: String,
        allergies: String,
        medication: String,
        doctor: String,
        doctor_phone: String,
        notes: String,
        contact_name: String,
        contact_phone: String,
        contact_relation: String,
        hand: String,
        places: Vec<Place>,
        editing: bool,
        place_name: String,
        place_address: String,
        place_notes: String,
        removing: bool,
        saved: bool,
    }

    pub struct Place {
        pub name: String,
        pub address: String,
        pub notes: Option<String>,
        pub favorite: bool,
        pub visits: i32,
    }

    impl Member {
        fn back(&mut self) {}
        fn dismiss(&mut self) {}
        fn save(&mut self) {}
        fn add_place(&mut self) {}
        fn edit_place(&mut self, index: u32) {}
        fn star(&mut self, index: u32) {}
        fn remove_place(&mut self, index: u32) {}
        fn save_place(&mut self) {}
        fn confirm_remove(&mut self) {}
        fn tidy(&mut self) {}
        fn initials(&self) -> String { String::new() }
        fn has_places(&self) -> bool { false }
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
            Header(heading: name, tag: "member-title")
            Scroll(gap: md, padding_x: lg, padding_y: md, id: "member-scroll") {
                Column(gap: sm, align: center, padding_y: lg) {
                    Badge(count: places.len()) {
                        Text(initials, style: title, color: on_primary, background: primary, frame: 72, radius: radius_lg, align: center)
                    }
                    Text(name, style: title, color: text)
                    Text(nickname, color: text_secondary)
                    if saved {
                        Row(gap: xs) {
                            Icon("checkmark.circle.fill", size: 14, color: success, decorative: true)
                            Text("Saved", style: caption, color: success)
                        }
                    }
                }
                Section(symbol: "person.fill", heading: "About", tag: "member-about", tap: set(open, "about"), open: open == "about") {
                    Entry(heading: "Name", value: name, hint: "Their name", tag: "member-name", on_change: tidy)
                    Entry(heading: "Goes by", value: nickname, hint: "A nickname", tag: "member-nickname")
                    Entry(heading: "Birthday", value: birthday, hint: "YYYY-MM-DD", tag: "member-birthday", keyboard: number)
                    Text("Which hand", style: caption, color: text_secondary)
                    Row(gap: sm) {
                        Chip(words: "Left", tag: "member-hand-left", chosen: hand == "left", tap: set(hand, "left"))
                        Chip(words: "Right", tag: "member-hand-right", chosen: hand == "right", tap: set(hand, "right"))
                        Chip(words: "Both", tag: "member-hand-both", chosen: hand == "", tap: set(hand, ""))
                    }
                }
                Section(symbol: "phone.fill", heading: "Reaching them", tag: "member-reach", tap: set(open, "reach"), open: open == "reach") {
                    Entry(heading: "Phone", value: phone, hint: "Their number", tag: "member-phone", keyboard: phone)
                    Entry(heading: "Email", value: email, hint: "name@example.com", tag: "member-email", keyboard: email)
                    Card(gap: sm, padding: md, background: background, border: border, radius: radius_md) {
                        Text("If they can't be reached", style: subtitle, color: text)
                        Entry(heading: "Who", value: contact_name, hint: "A name", tag: "member-contact-name")
                        Entry(heading: "Their phone", value: contact_phone, hint: "A number", tag: "member-contact-phone", keyboard: phone)
                        Entry(heading: "Who they are", value: contact_relation, hint: "A sister, a friend", tag: "member-contact-relation")
                    }
                }
                Section(symbol: "cross.fill", heading: "Medical", tag: "member-medical", tap: set(open, "medical"), open: open == "medical") {
                    Entry(heading: "Blood type", value: blood, hint: "A+, O-", tag: "member-blood")
                    Entry(heading: "Allergies", value: allergies, hint: "Anything they react to", tag: "member-allergies", lines: 3)
                    Entry(heading: "Medication", value: medication, hint: "What they take, and when", tag: "member-medication", lines: 3)
                    Row(gap: sm) {
                        Column(fill: true) {
                            Entry(heading: "Doctor", value: doctor, hint: "Their name", tag: "member-doctor")
                        }
                        Column(fill: true) {
                            Entry(heading: "Doctor's phone", value: doctor_phone, hint: "A number", tag: "member-doctor-phone", keyboard: phone)
                        }
                    }
                    Row(gap: xs, padding: sm, radius: radius_md, background: surface) {
                        Icon("info.circle", size: 14, color: text_secondary, decorative: true)
                        Text("Only the trip's lead sees this.", style: caption, color: text_secondary, fill: true)
                    }
                }
                Section(symbol: "note.text", heading: "Notes", tag: "member-notes", tap: set(open, "notes"), open: open == "notes") {
                    Entry(heading: "Notes", value: notes, hint: "Anything else", tag: "member-notes-field", field_height: 120, lines: 5)
                }
                Section(symbol: "mappin", heading: "Places", tag: "member-places", tap: set(open, "places"), open: open == "places") {
                    if has_places {
                        for place, index in places {
                            Row(gap: sm, padding_y: sm, id: place.name) {
                                Icon(if place.favorite { "star.fill" } else { "mappin" }, size: 18,
                                     color: if place.favorite { warning } else { primary }, label: "Star", action: star(index), frame: 44)
                                Column(gap: xxs, fill: true, action: edit_place(index), id: format!("member-place-{index}")) {
                                    Text(place.name, color: text, lines: 1)
                                    Text(place.address, style: caption, color: text_secondary, lines: 2)
                                    Text(place.notes, style: caption, color: text_secondary, lines: 1)
                                    if place.visits > 0 {
                                        Text(format!("{} visits", place.visits), style: caption, color: primary)
                                    }
                                }
                                Icon("trash.fill", size: 16, color: danger, label: "Remove", action: remove_place(index), frame: 44,
                                     id: format!("member-place-{index}-remove"))
                            }
                            Divider(color: border)
                        }
                    } else {
                        Text("No places yet.", color: text_secondary)
                    }
                    Button("Add a place", action: add_place, style: plain, id: "member-place-add")
                }
                Primary(words: "Save", tag: "member-save", tap: save)
            }
            Modal(shown: editing, on_dismiss: dismiss, max_width: 400, margin: lg, id: "member-place-form") {
                Column(gap: sm, padding: lg, background: background, radius: radius_lg) {
                    Text("A place", style: subtitle, color: text)
                    Field(heading: "Name", value: place_name, hint: "What it's called", tag: "member-place-name")
                    Field(heading: "Address", value: place_address, hint: "Where it is", tag: "member-place-address")
                    Entry(heading: "Notes", value: place_notes, hint: "How to get in, where to park", tag: "member-place-notes", lines: 3)
                    Row(gap: sm) {
                        Button("Cancel", action: dismiss, style: plain, fill: true)
                        Button("Save", action: save_place, style: prominent, id: "member-place-save", fill: true)
                    }
                }
            }
            Dialog(shown: removing, heading: "Remove this place?", message: "It goes from every trip it's on.") {
                top { Icon("trash.fill", size: 40, color: danger, decorative: true) }
                Button("Remove", action: confirm_remove, style: destructive, id: "member-place-remove-confirm")
                Button("Keep it", action: dismiss, style: plain)
            }
        }
    }
}
