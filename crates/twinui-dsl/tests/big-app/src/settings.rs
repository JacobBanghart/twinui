//! Settings: sections that open, rows of lines, badges, and dialogs with and without a picture.

twinui::screen! {
    pub struct Settings {
        open: String,
        theme: String,
        language: String,
        units: String,
        reminders: bool,
        sounds: bool,
        vibrate: bool,
        share_location: bool,
        analytics: bool,
        crash_reports: bool,
        signing_out: bool,
        deleting: bool,
        exporting: bool,
        devices: Vec<Device>,
        languages: Vec<Language>,
        version: String,
        unread: i32,
    }

    pub struct Device {
        pub name: String,
        pub kind: String,
        pub seen: String,
        pub this_one: bool,
        pub trusted: bool,
    }

    pub struct Language {
        pub name: String,
        pub code: String,
        pub chosen: bool,
    }

    impl Settings {
        fn back(&mut self) {}
        fn dismiss(&mut self) {}
        fn pick_language(&mut self, index: u32) {}
        fn forget(&mut self, index: u32) {}
        fn trust(&mut self, index: u32) {}
        fn sign_out(&mut self) {}
        fn confirm_sign_out(&mut self) {}
        fn delete(&mut self) {}
        fn confirm_delete(&mut self) {}
        fn export(&mut self) {}
        fn open_inbox(&mut self) {}
        fn device_count(&self) -> String { String::new() }
    }

    view(on_back: back) {
        Column(background: background) {
            Header(heading: "Settings", tag: "settings-title")
            Scroll(gap: md, padding_x: lg, padding_y: md, id: "settings-scroll") {
                Row(gap: md, padding: md, background: surface, radius: radius_lg, action: open_inbox, id: "settings-inbox") {
                    Badge(count: unread) {
                        Icon("bubble.left.fill", size: 28, color: primary, decorative: true, frame: 44)
                    }
                    Column(gap: xxs, fill: true) {
                        Text("Inbox", style: subtitle, color: text)
                        Text("Messages from your crew", style: caption, color: text_secondary)
                    }
                    Icon("chevron.right", size: 14, color: text_secondary, decorative: true)
                }
                Section(symbol: "paintbrush.fill", heading: "Appearance", tag: "settings-appearance", tap: set(open, "appearance"), open: open == "appearance") {
                    Row(gap: sm) {
                        Chip(words: "Light", tag: "settings-theme-light", chosen: theme == "light", tap: set(theme, "light"))
                        Chip(words: "Dark", tag: "settings-theme-dark", chosen: theme == "dark", tap: set(theme, "dark"))
                        Chip(words: "System", tag: "settings-theme-system", chosen: theme == "", tap: set(theme, ""))
                    }
                    Line(heading: "Units") {
                        Chip(words: "km", tag: "settings-units-km", chosen: units == "", tap: set(units, ""))
                        Chip(words: "mi", tag: "settings-units-mi", chosen: units == "mi", tap: set(units, "mi"))
                    }
                }
                Section(symbol: "globe", heading: "Language", tag: "settings-language", tap: set(open, "language"), open: open == "language") {
                    for language, index in languages {
                        Row(gap: sm, action: pick_language(index), id: language.code, padding_y: sm) {
                            Text(language.name, color: text, fill: true)
                            Text(language.code, style: caption, color: text_secondary)
                            if language.chosen {
                                Icon("checkmark", size: 16, color: primary, label: "Chosen")
                            }
                        }
                        Divider(color: border)
                    }
                }
                Section(symbol: "bell", heading: "Notifications", tag: "settings-notifications", tap: set(open, "notifications"), open: open == "notifications") {
                    Line(heading: "Trip reminders") { Toggle("Reminders", bind: reminders, id: "settings-reminders") }
                    Line(heading: "Sounds") { Toggle("Sounds", bind: sounds, id: "settings-sounds") }
                    Line(heading: "Vibrate") { Toggle("Vibrate", bind: vibrate, id: "settings-vibrate") }
                    if !reminders {
                        Row(gap: xs, padding: sm, radius: radius_md, background: warning) {
                            Icon("exclamationmark.triangle.fill", size: 12, color: on_primary, decorative: true)
                            Text("You won't hear about trips that start soon.", style: caption, color: on_primary, fill: true)
                        }
                    }
                }
                Section(symbol: "lock.fill", heading: "Privacy", tag: "settings-privacy", tap: set(open, "privacy"), open: open == "privacy") {
                    Line(heading: "Share my location on a trip") { Toggle("Location", bind: share_location, id: "settings-location") }
                    Line(heading: "Usage analytics") { Toggle("Analytics", bind: analytics, id: "settings-analytics") }
                    Line(heading: "Crash reports") { Toggle("Crash reports", bind: crash_reports, id: "settings-crashes") }
                    Section(symbol: "doc.on.clipboard.fill", heading: "Your data", tag: "settings-data", tap: set(open, "privacy"), open: exporting) {
                        Text("A copy of everything the app keeps about you.", color: text_secondary)
                        Button("Export", action: export, style: plain, id: "settings-export")
                    }
                }
                Section(symbol: "phone.connection.fill", heading: "Devices", tag: "settings-devices", tap: set(open, "devices"), open: open == "devices") {
                    Line(heading: "Signed in") { Text(device_count, color: text_secondary) }
                    for device, index in devices {
                        Card(gap: xs, padding: sm, background: surface, border: if device.this_one { primary } else { border }, radius: radius_md,
                             id: device.name) {
                            Row(gap: sm) {
                                Icon(if device.this_one { "star.fill" } else { "phone.fill" }, size: 18, color: primary, decorative: true)
                                Column(gap: xxs, fill: true) {
                                    Text(device.name, color: text, lines: 1)
                                    Text(device.kind, style: caption, color: text_secondary)
                                    Text(device.seen, style: caption, color: text_secondary)
                                }
                                if device.this_one {
                                    Text("This device", style: caption, color: primary)
                                } else {
                                    Button("Sign out", action: forget(index), style: destructive, id: format!("settings-device-{index}-forget"))
                                }
                            }
                            if !device.trusted {
                                Line(heading: "Not trusted yet") {
                                    Button("Trust", action: trust(index), style: plain, id: format!("settings-device-{index}-trust"))
                                }
                            }
                        }
                    }
                }
                Card(gap: sm, padding: md, background: surface, border: border, radius: radius_lg) {
                    Line(heading: "Version") { Text(version, color: text_secondary, id: "settings-version") }
                    Divider(color: border)
                    Row(gap: sm, action: sign_out, id: "settings-sign-out", padding_y: xs) {
                        Icon("arrow.clockwise", size: 16, color: danger, decorative: true)
                        Text("Sign out", color: danger, fill: true)
                    }
                    Row(gap: sm, action: delete, id: "settings-delete", padding_y: xs) {
                        Icon("trash.fill", size: 16, color: danger, decorative: true)
                        Text("Delete my account", color: danger, fill: true)
                    }
                }
            }
            Dialog(shown: signing_out, heading: "Sign out?", message: "Trips stay on your other devices.") {
                Primary(words: "Sign out", tag: "settings-sign-out-confirm", tap: confirm_sign_out)
                Button("Cancel", action: dismiss, style: plain)
            }
            Dialog(shown: deleting, heading: "Delete your account?", message: "This can't be undone.") {
                top { Icon("trash.fill", size: 40, color: danger, decorative: true) }
                Button("Delete", action: confirm_delete, style: destructive, id: "settings-delete-confirm")
                Button("Keep it", action: dismiss, style: plain)
            }
        }
    }
}
