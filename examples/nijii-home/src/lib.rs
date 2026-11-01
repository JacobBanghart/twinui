//! nijii's Home screen (rust-port android HomeScreen.kt / ios HomeView.swift) as one twinui
//! screen!, for item 11's comparison against the hand-written one. The data comes from
//! `sample()` here; the real app reads nijii's Rust core.
//!
//! What twinui can't express yet is noted where it's left out (search for "gap:").

uniffi::setup_scaffolding!();

/// Stands in for nijii's store until the comparison wires the real core in.
fn sample() -> Home {
    Home {
        // nijii's `home` capture state (maestro/states/home.yaml): onboarded as Margaret Smith
        // with one contact, no health notes.
        name: "Margaret Smith".into(),
        has_profile: true,
        contacts: 1,
        emergency: false,
        seconds_left: 0,
        info: vec![],
    }
}

twinui::screen! {
    pub struct Home {
        name: String,
        has_profile: bool,
        contacts: i32,
        emergency: bool,
        seconds_left: i32,
        info: Vec<InfoItem>,
    }

    /// One line of the emergency info card.
    pub struct InfoItem {
        pub label: String,
        pub value: String,
    }

    impl Home {
        /// Every time Home shows (nijii: useFocusEffect).
        fn appeared(&mut self) {
            *self = sample();
        }

        fn title(&self) -> String {
            if self.has_profile { self.name.clone() } else { "Back to Safety".into() }
        }

        fn expired(&self) -> bool {
            self.emergency && self.seconds_left == 0
        }

        fn button_title(&self) -> String {
            match (self.emergency, self.expired()) {
                (false, _) => "Start Emergency Search".into(),
                (true, true) => "Call 911 now".into(),
                (true, false) => "Emergency in progress".into(),
            }
        }

        fn button_subtitle(&self) -> String {
            match (self.emergency, self.expired()) {
                (false, _) => "15-minute guided timer with checklist".into(),
                (true, true) => "The search window has passed".into(),
                (true, false) => format!("{}:{:02} left", self.seconds_left / 60, self.seconds_left % 60),
            }
        }

        fn contacts_subtitle(&self) -> String {
            match self.contacts {
                0 => "None saved yet".into(),
                n => format!("{n} saved"),
            }
        }

        fn has_info(&self) -> bool {
            !self.info.is_empty()
        }

        // gap: navigation targets. nijii opens Profile, Emergency, Contacts, Places, Readout and
        // Settings; this example has only Home, so the taps do nothing.
        fn open_profile(&mut self) {}
        fn open_emergency(&mut self) {}
        fn open_contacts(&mut self) {}
        fn open_places(&mut self) {}
        fn open_readout(&mut self) {}
        fn open_settings(&mut self) {}
    }

    component QuickAction(emoji, title, subtitle, tap, tag) {
        Card(action: tap, id: tag, radius: radius_lg, background: card, border: border, padding: lg,
             spacing: xs, align: center) {
            // The emoji on a primary_light circle: a round card at its natural size.
            Card(radius: round, background: primary_light, border: primary_light, padding: sm, rigid: true) {
                Text(emoji, style: headline)
            }
            Text(title, style: body_bold, color: text)
            Text(subtitle, style: caption, color: text_secondary)
        }
    }

    component EmergencyButton(fill) {
        // gap: nijii's active button sweeps a lighter fill across as the search window runs out
        // (a partial-width background); twinui has no such fill.
        Card(action: open_emergency, id: "home-start-emergency", radius: radius_xl, background: fill,
             border: fill, shadow: 4, padding_x: xl, padding_y: lg) {
            Row(spacing: md) {
                Card(radius: round, background: on_primary_wash, border: on_primary_wash, padding: sm, rigid: true) {
                    Icon("exclamationmark.triangle.fill", size: 28, color: on_primary, decorative: true)
                }
                Column(spacing: 0) {
                    Text(button_title, style: body_bold, color: on_primary)
                    Text(button_subtitle, style: caption, color: on_primary_soft)
                }
                Icon("chevron.right", size: 20, color: on_primary_faint, decorative: true)
            }
        }
    }

    view(on_appear: appeared) {
        Scroll(spacing: lg, padding: lg, background: background) {
            Row(spacing: md) {
                Column(spacing: xxs) {
                    if has_profile {
                        // gap: letter spacing (nijii's is 0.8).
                        Text("Caring for", style: caption, color: text_secondary, weight: semibold, upper: true)
                    }
                    Text(title, style: headline, color: text, lines: 1)
                }
                // gap: the profile photo (a file path) and the pencil badge over it.
                Card(action: open_profile, id: "home-profile", radius: round, background: primary_light,
                     border: border, padding: md, rigid: true) {
                    Icon("person.fill", size: 28, color: text_secondary, label: "Profile")
                }
            }
            if emergency {
                EmergencyButton(fill: emergency_active)
            } else {
                EmergencyButton(fill: emergency_idle)
            }
            Row(spacing: md) {
                QuickAction(emoji: "📞", title: "Contacts", subtitle: contacts_subtitle, tap: open_contacts,
                            tag: "home-contacts")
                QuickAction(emoji: "📍", title: "Places", subtitle: "Likely spots", tap: open_places,
                            tag: "home-places")
            }
            if has_profile {
                Card(action: open_readout, id: "home-readout", radius: radius_lg, background: card,
                     border: border, padding: lg, spacing: md) {
                    Row(spacing: xxs) {
                        Text("Emergency Info", style: body_bold, color: text)
                        Card(radius: radius_md, background: primary_light, border: primary_light, padding_x: sm,
                             padding_y: xs, rigid: true) {
                            Row(spacing: xxs) {
                                Text("911 Script", style: caption, color: tint, weight: semibold)
                                Icon("chevron.right", size: 14, color: tint, decorative: true)
                            }
                        }
                    }
                    if has_info {
                        for item in info {
                            Column(spacing: xxs) {
                                Text(item.label, style: small, color: text_secondary, weight: bold, upper: true)
                                Text(item.value, style: body, color: text, lines: 2)
                            }
                        }
                    }
                }
            }
            Card(action: open_settings, id: "home-settings", radius: radius_lg, background: card,
                 border: border, padding: lg) {
                Row(spacing: sm) {
                    Icon("gearshape", size: 18, color: text_secondary, decorative: true)
                    Text("Settings", style: body, color: text)
                    Icon("chevron.right", size: 16, color: text_secondary, decorative: true)
                }
            }
        }
    }
}
