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
    let data = dataset().unwrap_or_else(|| Dataset {
        profile: Profile { name: "Margaret Smith".into(), ..Profile::default() },
        contacts: vec![ContactRow::default()],
        settings: Default::default(),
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
    contacts: Vec<ContactRow>,
    #[serde(default)]
    settings: std::collections::HashMap<String, String>,
}

#[derive(serde::Deserialize, Default, Clone)]
#[serde(default)]
struct ContactRow {
    name: String,
    phone: String,
    role: Option<String>,
    notify_on_emergency: Option<i64>,
}

fn dataset() -> Option<Dataset> {
    std::fs::read_to_string(DATASET).ok().and_then(|text| serde_json::from_str(&text).ok())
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

        // gap: navigation targets for Profile, Emergency, Places and Readout (not ported yet).
        fn open_profile(&mut self) {}
        fn open_emergency(&mut self) {}
        fn open_contacts(&mut self) {}
        fn open_places(&mut self) {}
        fn open_readout(&mut self) {}
        fn open_settings(&mut self) {
            twinui::navigation::push(Settings::ROUTE);
        }
    }

    component QuickAction(symbol, label, detail, tap, tag) {
        // nijii: a 44 circle, 8 to the title, 4 to the subtitle, padding lg, min height 110.
        // 17 = lg + nijii's 1 dp border, which takes space there (RN) and is drawn inside here.
        Card(action: tap, id: tag, radius: radius_lg, background: card, border: border, padding: 17,
             spacing: 0, align: center) {
            Card(size: 44, radius: round, background: primary_light, border: primary_light, padding: 0) {
                Text(symbol, style: emoji)
            }
            Spacer(size: sm)
            Text(label, style: body_bold, color: text)
            Spacer(size: xs)
            Text(detail, style: caption, color: text_secondary)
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
                QuickAction(symbol: "📞", label: "Contacts", detail: contacts_subtitle, tap: open_contacts,
                            tag: "home-contacts")
                QuickAction(symbol: "📍", label: "Places", detail: "Likely spots", tap: open_places,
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

twinui::screen! {
    /// nijii's Settings (kmp SettingsScreen.kt). The theme choice is kept but not applied, and
    /// Delete Account doesn't ask or delete (gap: alerts, and the app-wide theme).
    pub struct Settings {
        theme: String,
        device_id: String,
        dev_mode: bool,
        version_taps: i32,
    }

    impl Settings {
        fn appeared(&mut self) {
            let device_id = dataset().and_then(|d| d.settings.get("device_id").cloned());
            self.device_id = device_id.unwrap_or_else(|| "—".into());
            if self.theme.is_empty() {
                self.theme = "system".into();
            }
        }

        fn back(&mut self) {
            twinui::navigation::back();
        }

        fn theme_system(&self) -> bool { self.theme == "system" }
        fn theme_light(&self) -> bool { self.theme == "light" }
        fn theme_dark(&self) -> bool { self.theme == "dark" }
        fn choose_system(&mut self) { self.theme = "system".into(); }
        fn choose_light(&mut self) { self.theme = "light".into(); }
        fn choose_dark(&mut self) { self.theme = "dark".into(); }

        fn delete_account(&mut self) {}
        fn copy_device_id(&mut self) {}

        /// Seven taps unlock developer mode (nijii counts taps less than a second apart).
        fn version_tapped(&mut self) {
            self.version_taps += 1;
            if self.version_taps >= 7 {
                self.dev_mode = true;
            }
        }

        // Stand-ins for what nijii reads from the build and the system.
        fn app_name(&self) -> String { "Back to Safety".into() }
        fn version(&self) -> String {
            if self.dev_mode { "1.3.3 (13) (dev)".into() } else { "1.3.3 (13)".into() }
        }
        fn platform(&self) -> String { std::env::consts::OS.into() }
        // gap: the system's dark mode isn't visible to Rust; nijii shows "dark" in dark mode.
        fn theme_name(&self) -> String { "light".into() }
    }

    // nijii's ScreenHeader: md around a 44-wide back chevron, the title centered over the
    // whole width.
    component ScreenHeader(heading, tag, back_tag) {
        Column(spacing: 0, padding: md) {
            Row(spacing: 0) {
                Card(action: back, id: back_tag, background: clear, border: clear, padding: 0, radius: 0, rigid: true) {
                    Row(spacing: 0) {
                        Icon("chevron.left", size: 22, color: tint, label: "Back")
                        Spacer(size: 22)
                    }
                }
                Row(spacing: 0, align: center) {
                    Text(heading, style: title, color: text, lines: 1, id: tag)
                }
                Spacer(size: 44)
            }
        }
    }

    component SectionHeader(symbol, symbol_color, heading) {
        Column(spacing: 0) {
            Row(spacing: sm) {
                Icon(symbol, size: 20, color: symbol_color, decorative: true)
                Text(heading, style: subtitle, color: text)
            }
            Spacer(size: sm)
        }
    }

    component Description(words) {
        Column(spacing: 0) {
            Text(words, style: body, color: text_secondary)
            Spacer(size: lg)
        }
    }

    component ThemeOption(symbol, name, tag, chosen, tap) {
        if chosen {
            Card(action: tap, id: tag, radius: radius_lg, background: primary_light, border: tint, border_width: 2,
                 padding_x: 0, padding_y: lg, spacing: 0, align: center) {
                Text(symbol, style: emoji_large)
                Spacer(size: xs)
                Text(name, style: option, color: tint, weight: semibold)
            }
        } else {
            Card(action: tap, id: tag, radius: radius_lg, background: clear, border: border, border_width: 2,
                 padding_x: 0, padding_y: lg, spacing: 0, align: center) {
                Text(symbol, style: emoji_large)
                Spacer(size: xs)
                Text(name, style: option, color: text)
            }
        }
    }

    // nijii's ListItem: a caption over a body value, sm above and below, a 1 dp rule under it.
    component ListItem(label, value) {
        Column(spacing: 0) {
            Spacer(size: sm)
            Text(label, style: caption, color: text_secondary)
            Spacer(size: xxs)
            Text(value, style: body, color: text)
            Spacer(size: sm)
            Divider(color: border)
        }
    }

    // A tappable ListItem, with test IDs on the row and its value.
    component TappableListItem(label, value, tag, value_tag, tap) {
        Card(action: tap, id: tag, background: clear, border: clear, padding: 0, radius: 0, spacing: 0) {
            Spacer(size: sm)
            Text(label, style: caption, color: text_secondary)
            Spacer(size: xxs)
            Text(value, style: body, color: text, id: value_tag)
            Spacer(size: sm)
            Divider(color: border)
        }
    }

    view(on_appear: appeared) {
        Column(spacing: 0, background: background) {
            ScreenHeader(heading: "Settings", tag: "settings-title", back_tag: "settings-back")
            Scroll(spacing: 0, padding: xl, background: background) {
                // nijii's AppCard: lg inside its 1 dp border (17 here), md below it.
                Card(radius: radius_lg, background: card, border: border, padding: 17, spacing: 0) {
                    // gap: nijii's paintbrush isn't in Material's core icons (the pencil stands in).
                    SectionHeader(symbol: "pencil", symbol_color: text, heading: "Appearance")
                    Description(words: "Choose your preferred color theme.")
                    Row(spacing: md) {
                        ThemeOption(symbol: "📱", name: "System", tag: "settings-theme-system", chosen: theme_system,
                                    tap: choose_system)
                        ThemeOption(symbol: "☀️", name: "Light", tag: "settings-theme-light", chosen: theme_light,
                                    tap: choose_light)
                        ThemeOption(symbol: "🌙", name: "Dark", tag: "settings-theme-dark", chosen: theme_dark,
                                    tap: choose_dark)
                    }
                }
                Spacer(size: 28)
                // nijii's AppCard: lg inside its 1 dp border (17 here), md below it.
                Card(radius: radius_lg, background: card, border: border, padding: 17, spacing: 0) {
                    SectionHeader(symbol: "trash.fill", symbol_color: error, heading: "Delete Account")
                    Description(words: "Permanently delete all data stored on this device, including the profile, contacts, and incident history. This cannot be undone.")
                    Card(action: delete_account, id: "settings-delete-account", radius: radius_md, background: error,
                         border: error, padding_x: 20, padding_y: 14, spacing: 0) {
                        Row(spacing: sm, align: center) {
                            Icon("trash.fill", size: 18, color: on_primary, decorative: true)
                            Text("Delete Account", style: body_bold, color: on_primary)
                        }
                    }
                }
                Spacer(size: 28)
                // nijii's AppCard: lg inside its 1 dp border (17 here), md below it.
                Card(radius: radius_lg, background: card, border: border, padding: 17, spacing: 0) {
                    Text("About", style: subtitle, color: text)
                    ListItem(label: "App", value: app_name)
                    TappableListItem(label: "Version", value: version, tag: "settings-version",
                                     value_tag: "settings-version-value", tap: version_tapped)
                    ListItem(label: "Platform", value: platform)
                    ListItem(label: "Theme", value: theme_name)
                    // gap: nijii copies the ID to the clipboard and confirms with an alert.
                    TappableListItem(label: "Device ID", value: device_id, tag: "settings-device-id",
                                     value_tag: "settings-device-id-value", tap: copy_device_id)
                }
                Spacer(size: md)
            }
        }
    }
}
