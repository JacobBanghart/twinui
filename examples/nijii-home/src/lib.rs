//! nijii's Home screen (rust-port android HomeScreen.kt / ios HomeView.swift) as one twinui
//! screen!, for item 11's comparison against the hand-written one. The data comes from
//! `sample()` here; the real app reads nijii's Rust core.
//!
//! What twinui can't express yet is noted where it's left out (search for "gap:").

uniffi::setup_scaffolding!();

/// Stands in for nijii's store until the comparison wires the real core in: the dataset
/// scripts/ui-diff-seed put in the app's files (the same rows it gives the hand-written app), or
/// nijii's `home` capture state (Margaret Smith, one contact, no health notes) without one.
fn sample() -> Home {
    let data = std::fs::read_to_string(DATASET)
        .ok()
        .and_then(|text| serde_json::from_str::<Dataset>(&text).ok())
        .unwrap_or_else(|| Dataset {
            profile: Profile { name: "Margaret Smith".into(), ..Profile::default() },
            contacts: vec![serde_json::Value::Null],
        });
    let p = &data.profile;
    let info = [
        ("Health Notes", &p.medical_conditions),
        ("Routine Medications (optional)", &p.medications),
        ("Cognitive Status", &p.cognitive_status),
        ("De-escalation", &p.deescalation_techniques),
    ]
    .into_iter()
    .filter_map(|(label, value)| {
        value.as_ref().filter(|v| !v.is_empty()).map(|v| InfoItem { label: label.into(), value: v.clone() })
    })
    .collect();
    Home {
        has_profile: !p.name.is_empty(),
        name: p.name.clone(),
        contacts: data.contacts.len() as i32,
        emergency: false,
        seconds_left: 0,
        info,
    }
}

/// Where scripts/ui-diff-seed puts a dataset (Android; nothing on iOS yet).
const DATASET: &str = "/data/data/dev.twinui.nijiihome/files/dataset.json";

#[derive(serde::Deserialize)]
struct Dataset {
    profile: Profile,
    #[serde(default)]
    contacts: Vec<serde_json::Value>,
}

#[derive(serde::Deserialize, Default)]
#[serde(default)]
struct Profile {
    name: String,
    medical_conditions: Option<String>,
    medications: Option<String>,
    cognitive_status: Option<String>,
    deescalation_techniques: Option<String>,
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

    component QuickAction(symbol, title, subtitle, tap, tag) {
        // nijii: a 44 circle, 8 to the title, 4 to the subtitle, padding lg, min height 110.
        // 17 = lg + nijii's 1 dp border, which takes space there (RN) and is drawn inside here.
        Card(action: tap, id: tag, radius: radius_lg, background: card, border: border, padding: 17,
             spacing: 0, align: center) {
            Card(size: 44, radius: round, background: primary_light, border: primary_light, padding: 0) {
                Text(symbol, style: emoji)
            }
            Spacer(size: sm)
            Text(title, style: body_bold, color: text)
            Spacer(size: xs)
            Text(subtitle, style: caption, color: text_secondary)
        }
    }

    component EmergencyButton(fill) {
        // gap: nijii's active button sweeps a lighter fill across as the search window runs out
        // (a partial-width background); twinui has no such fill.
        Card(action: open_emergency, id: "home-start-emergency", radius: radius_xl, background: fill,
             border: fill, shadow: 4, padding_x: xl, padding_y: lg) {
            Row(spacing: md) {
                Card(size: 44, radius: round, background: on_primary_wash, border: on_primary_wash, padding: 0) {
                    Icon("exclamationmark.triangle.fill", size: 28, color: on_primary, decorative: true)
                }
                Column(spacing: 2) {
                    Text(button_title, style: body_bold, color: on_primary)
                    Text(button_subtitle, style: caption, color: on_primary_soft)
                }
                Icon("chevron.right", size: 20, color: on_primary_faint, decorative: true)
            }
        }
    }

    view(on_appear: appeared) {
        // nijii's Home spaces its sections with bottom padding (xl under the header, lg under
        // the rest), so the column has no spacing of its own.
        Scroll(spacing: 0, padding: lg, background: background) {
            Spacer(size: xs)
            Row(spacing: md) {
                Column(spacing: xxs) {
                    if has_profile {
                        Text("Caring for", style: caption, color: text_secondary, weight: semibold, upper: true,
                             tracking: 0.8)
                    }
                    Text(title, style: headline, color: text, lines: 1)
                }
                // gap: the profile photo (a file path).
                Stack(id: "home-profile", align: bottom_end) {
                    Card(action: open_profile, size: 56, radius: round, background: primary_light, border: border,
                         padding: 0) {
                        Icon("person.fill", size: 28, color: text_secondary, label: "Profile")
                    }
                    Card(size: 20, radius: round, background: tint, border: on_primary, border_width: 2, padding: 0) {
                        Icon("pencil", size: 10, color: on_primary, decorative: true)
                    }
                }
            }
            Spacer(size: xl)
            if emergency {
                EmergencyButton(fill: emergency_active)
            } else {
                EmergencyButton(fill: emergency_idle)
            }
            Spacer(size: lg)
            Row(spacing: md) {
                QuickAction(symbol: "📞", title: "Contacts", subtitle: contacts_subtitle, tap: open_contacts,
                            tag: "home-contacts")
                QuickAction(symbol: "📍", title: "Places", subtitle: "Likely spots", tap: open_places,
                            tag: "home-places")
            }
            Spacer(size: lg)
            if has_profile {
                Card(action: open_readout, id: "home-readout", radius: radius_lg, background: card,
                     border: border, padding: 17, spacing: md) {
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
                        Divider(color: border)
                        for item in info {
                            Column(spacing: xxs) {
                                Text(item.label, style: small, color: text_secondary, weight: bold, upper: true,
                                     tracking: 0.6)
                                Text(item.value, style: body, color: text, lines: 2)
                            }
                        }
                    }
                }
                Spacer(size: lg)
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
