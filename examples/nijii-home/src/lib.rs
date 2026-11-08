//! nijii's Home screen (rust-port android HomeScreen.kt / ios HomeView.swift) as one twinui
//! screen!, made for item 11's comparison against the hand-written one
//! (docs/comparisons/nijii-home), with its Settings and Contacts. nijii itself is in its own
//! repository; this stays as a small app of twinui's own, which scripts/ui-diff compares across
//! commits. The data comes from `sample()` here.
//!
//! What twinui can't express yet is noted where it's left out (search for "gap:").

uniffi::setup_scaffolding!();

/// Stands in for nijii's store: the dataset scripts/ui-diff-seed put in the app's files, or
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
    relationship: Option<String>,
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
        fn open_contacts(&mut self) {
            twinui::navigation::push(Contacts::ROUTE);
        }
        fn open_places(&mut self) {}
        fn open_readout(&mut self) {}
        fn open_settings(&mut self) {
            twinui::navigation::push(Settings::ROUTE);
        }
    }

    component QuickAction(symbol, heading, detail, tap, tag) {
        // nijii: a 44 circle, 8 to the title, 4 to the subtitle, padding lg, min height 110.
        // 17 = lg + nijii's 1 dp border, which takes space there (RN) and is drawn inside here.
        Card(action: tap, id: tag, radius: radius_lg, background: card, border: border, padding: 17,
             gap: 0, align: center) {
            Text(symbol, style: emoji, frame: 44, radius: round, background: primary_light, border: primary_light,
                 margin_bottom: sm)
            Text(heading, style: body_bold, color: text, margin_bottom: xs)
            Text(detail, style: caption, color: text_secondary)
        }
    }

    component EmergencyButton(tone) {
        // gap: nijii's active button sweeps a lighter tone across as the search window runs out
        // (a partial-width background); twinui has no such tone.
        Row(look: card, gap: md, action: open_emergency, id: "home-start-emergency", radius: radius_xl,
            background: tone, border: tone, shadow: 4, padding_x: xl, padding_y: lg) {
            Icon("exclamationmark.triangle.fill", size: 28, color: on_primary, decorative: true, frame: 44,
                 radius: round, background: on_primary_wash, border: on_primary_wash)
            Column(gap: 2, fill: true) {
                Text(button_title, style: body_bold, color: on_primary)
                Text(button_subtitle, style: caption, color: on_primary_soft)
            }
            Icon("chevron.right", size: 20, color: on_primary_faint, decorative: true)
        }
    }

    view(on_enter: appeared) {
        // nijii's Home spaces its sections with bottom padding (xl under the header, lg under
        // the rest), so the column has no spacing of its own.
        Scroll(gap: 0, padding: lg, background: background, padding_top: 20) {
            Row(gap: md, margin_bottom: xl) {
                Column(gap: xxs, fill: true) {
                    if has_profile {
                        Text("Caring for", style: caption, color: text_secondary, weight: semibold, upper: true,
                             tracking: 0.8)
                    }
                    Text(title, style: headline, color: text, lines: 1)
                }
                // gap: the profile photo (a file path).
                Box(id: "home-profile", align: bottom_end) {
                    Icon("person.fill", size: 28, color: text_secondary, label: "Profile", action: open_profile,
                         frame: 56, radius: round, background: primary_light, border: border)
                    Icon("pencil", size: 10, color: on_primary, decorative: true, frame: 20, radius: round,
                         background: tint, border: on_primary, border_width: 2)
                }
            }
            if emergency {
                EmergencyButton(tone: emergency_active)
            } else {
                EmergencyButton(tone: emergency_idle)
            }
            Row(gap: md, margin_top: lg, margin_bottom: lg) {
                QuickAction(symbol: "📞", heading: "Contacts", detail: contacts_subtitle, tap: open_contacts,
                            tag: "home-contacts")
                QuickAction(symbol: "📍", heading: "Places", detail: "Likely spots", tap: open_places,
                            tag: "home-places")
            }
            if has_profile {
                Card(action: open_readout, id: "home-readout", radius: radius_lg, background: card, border: border,
                     padding: 17, gap: md, margin_bottom: lg) {
                    Row(gap: xxs) {
                        Text("Emergency Info", style: body_bold, color: text, fill: true)
                        Row(gap: xxs, radius: radius_md, background: primary_light, border: primary_light,
                            padding_x: sm, padding_y: xs) {
                            Text("911 Script", style: caption, color: tint, weight: semibold)
                            Icon("chevron.right", size: 14, color: tint, decorative: true)
                        }
                    }
                    if has_info {
                        Divider(color: border)
                        for item in info {
                            Column(gap: xxs) {
                                Text(item.label, style: small, color: text_secondary, weight: bold, upper: true,
                                     tracking: 0.6)
                                Text(item.value, style: body, color: text, lines: 2)
                            }
                        }
                    }
                }
            }
            Row(look: card, gap: sm, action: open_settings, id: "home-settings", radius: radius_lg, background: card,
                border: border, padding: lg) {
                Icon("gearshape", size: 18, color: text_secondary, decorative: true)
                Text("Settings", style: body, color: text, fill: true)
                Icon("chevron.right", size: 16, color: text_secondary, decorative: true)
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
        Column(gap: 0, padding: md) {
            Row(gap: 0) {
                Card(action: back, id: back_tag, background: clear, border: clear, padding: 0, radius: 0, fill: false) {
                    Row(gap: 0) {
                        Icon("chevron.left", size: 22, color: tint, label: "Back")
                        Spacer(size: 22)
                    }
                }
                Row(gap: 0, justify: center) {
                    Text(heading, style: title, color: text, lines: 1, id: tag)
                }
                Spacer(size: 44)
            }
        }
    }

    component SectionHeader(symbol, symbol_color, heading) {
        Row(gap: sm, margin_bottom: sm) {
            Icon(symbol, size: 20, color: symbol_color, decorative: true)
            Text(heading, style: subtitle, color: text)
        }
    }

    component Description(words) {
        Text(words, style: body, color: text_secondary, margin_bottom: lg)
    }

    component ThemeOption(symbol, name, tag, chosen, tap) {
        if chosen {
            Card(action: tap, id: tag, radius: radius_lg, background: primary_light, border: tint, border_width: 2,
                 padding_x: 0, padding_y: lg, gap: xs, align: center) {
                Text(symbol, style: emoji_large)
                Text(name, style: option, color: tint, weight: semibold)
            }
        } else {
            Card(action: tap, id: tag, radius: radius_lg, background: clear, border: border, border_width: 2,
                 padding_x: 0, padding_y: lg, gap: xs, align: center) {
                Text(symbol, style: emoji_large)
                Text(name, style: option, color: text)
            }
        }
    }

    // nijii's ListItem: a caption over a body value, sm above and below, a 1 dp rule under it.
    component ListItem(heading, value) {
        Column(gap: 0, padding_top: sm) {
            Text(heading, style: caption, color: text_secondary, margin_bottom: xxs)
            Text(value, style: body, color: text, margin_bottom: sm)
            Divider(color: border)
        }
    }

    // A tappable ListItem, with test IDs on the row and its value.
    component TappableListItem(heading, value, tag, value_tag, tap) {
        Column(action: tap, id: tag, gap: 0, padding_top: sm, fill: true) {
            Text(heading, style: caption, color: text_secondary, margin_bottom: xxs)
            Text(value, style: body, color: text, id: value_tag, margin_bottom: sm)
            Divider(color: border)
        }
    }

    view(on_enter: appeared) {
        Column(gap: 0, background: background) {
            ScreenHeader(heading: "Settings", tag: "settings-title", back_tag: "settings-back")
            Scroll(gap: 0, padding: xl, background: background, padding_bottom: 36) {
                // nijii's AppCard: lg inside its 1 dp border (17 here), md below it.
                Card(radius: radius_lg, background: card, border: border, padding: 17, gap: 0, margin_bottom: 28) {
                    // gap: nijii's paintbrush isn't in Material's core icons (the pencil stands in).
                    SectionHeader(symbol: "pencil", symbol_color: text, heading: "Appearance")
                    Description(words: "Choose your preferred color theme.")
                    Row(gap: md) {
                        ThemeOption(symbol: "📱", name: "System", tag: "settings-theme-system", chosen: theme_system,
                                    tap: choose_system)
                        ThemeOption(symbol: "☀️", name: "Light", tag: "settings-theme-light", chosen: theme_light,
                                    tap: choose_light)
                        ThemeOption(symbol: "🌙", name: "Dark", tag: "settings-theme-dark", chosen: theme_dark,
                                    tap: choose_dark)
                    }
                }
                // nijii's AppCard: lg inside its 1 dp border (17 here), md below it.
                Card(radius: radius_lg, background: card, border: border, padding: 17, gap: 0, margin_bottom: 28) {
                    SectionHeader(symbol: "trash.fill", symbol_color: error, heading: "Delete Account")
                    Description(words: "Permanently delete all data stored on this device, including the profile, contacts, and incident history. This cannot be undone.")
                    Row(gap: sm, justify: center, action: delete_account, id: "settings-delete-account",
                        radius: radius_md, background: error, border: error, padding_x: 20, padding_y: 14) {
                        Icon("trash.fill", size: 18, color: on_primary, decorative: true)
                        Text("Delete Account", style: body_bold, color: on_primary)
                    }
                }
                // nijii's AppCard: lg inside its 1 dp border (17 here), md below it.
                Card(radius: radius_lg, background: card, border: border, padding: 17, gap: 0) {
                    Text("About", style: subtitle, color: text)
                    ListItem(heading: "App", value: app_name)
                    TappableListItem(heading: "Version", value: version, tag: "settings-version",
                                     value_tag: "settings-version-value", tap: version_tapped)
                    ListItem(heading: "Platform", value: platform)
                    ListItem(heading: "Theme", value: theme_name)
                    // gap: nijii copies the ID to the clipboard and confirms with an alert.
                    TappableListItem(heading: "Device ID", value: device_id, tag: "settings-device-id",
                                     value_tag: "settings-device-id-value", tap: copy_device_id)
                }
            }
        }
    }
}

twinui::screen! {
    /// nijii's Contacts list (kmp ContactsScreen.kt). Gaps: the add/edit form, import from the
    /// address book, dialing, and drag to reorder; addresses (none in the datasets).
    pub struct Contacts {
        contacts: Vec<ContactItem>,
    }

    /// One row, with its test IDs (contacts-item-<index>-…), as nijii's Maestro flows find them.
    pub struct ContactItem {
        pub name: String,
        pub detail: String,
        pub alert: bool,
        pub name_id: String,
        pub call_id: String,
        pub edit_id: String,
    }

    impl Contacts {
        fn appeared(&mut self) {
            let rows = dataset().map(|d| d.contacts).unwrap_or_default();
            self.contacts = rows
                .into_iter()
                .enumerate()
                .map(|(i, c)| ContactItem {
                    detail: contact_detail(&c),
                    alert: c.notify_on_emergency.unwrap_or(1) != 0,
                    name: c.name,
                    name_id: format!("contacts-item-{i}-name"),
                    call_id: format!("contacts-item-{i}-call"),
                    edit_id: format!("contacts-item-{i}-edit"),
                })
                .collect();
        }

        fn back(&mut self) {
            twinui::navigation::back();
        }

        fn empty(&self) -> bool {
            self.contacts.is_empty()
        }

        fn count(&self) -> String {
            match self.contacts.len() {
                1 => "1 contact".into(),
                n => format!("{n} contacts"),
            }
        }

        // gap: the form, dialing (twinui-links can dial; not wired here) and import.
        fn add(&mut self) {}
        fn import(&mut self) {}
    }

    component ScreenHeader(heading, tag, back_tag) {
        Row(gap: 0, padding_end: 44, margin: md) {
            Row(gap: 0, padding_end: 22, action: back, id: back_tag) {
                Icon("chevron.left", size: 22, color: tint, label: "Back")
            }
            Row(gap: 0, justify: center) {
                Text(heading, style: title, color: text, lines: 1, id: tag)
            }
        }
    }

    component CircleAction(symbol, tone, tap, tag, heading) {
        Icon(symbol, size: 16, color: on_primary, label: heading, action: tap, id: tag, frame: 44, radius: round,
             background: tone, border: tone)
    }

    component AddButtons(add_tag, import_tag) {
        Row(gap: sm, fill: true) {
            Row(gap: sm, justify: center, action: add, id: add_tag, radius: radius_lg, background: primary,
                border: primary, padding: lg) {
                Icon("plus", size: 20, color: on_primary, decorative: true)
                Text("Add Contact", style: body_bold, color: on_primary, lines: 1)
            }
            Row(gap: sm, justify: center, action: import, id: import_tag, radius: radius_lg, background: card,
                border: border, padding: 17) {
                Icon("square.and.arrow.down", size: 18, color: tint, decorative: true)
                Text("Import", style: body_bold, color: text, lines: 1)
            }
        }
    }

    view(on_enter: appeared) {
        Column(gap: 0, background: background) {
            ScreenHeader(heading: "Contacts", tag: "contacts-title", back_tag: "contacts-back")
            Scroll(gap: 0, padding: lg, background: background, padding_bottom: 56) {
                if empty {
                    // nijii: 60 above and below (xxl here + 28), md between, sm more under the circle
                    // and above the buttons.
                    Column(gap: 0, padding: xxl, align: center, fill: true, padding_top: 60) {
                        Icon("person.2.fill", size: 40, color: primary, decorative: true, frame: 88, radius: round,
                             background: primary_light, border: primary_light, margin_bottom: 20)
                        Text("No Emergency Contacts", style: title, color: text, align: center, margin_bottom: md)
                        Text("Add people to call or text when they wander.", style: body, color: text_secondary,
                             align: center, margin_bottom: 20)
                        AddButtons(add_tag: "contacts-empty-add", import_tag: "contacts-empty-import")
                    }
                } else {
                    Text(count, style: body, color: text_secondary, margin_bottom: xxs)
                    Text("Press and hold any contact card to reorder emergency priority.", style: caption,
                         color: text_secondary, margin_bottom: xxs)
                    // md to the first card, less the 10 its badge rises above it.
                    for contact in contacts {
                        Box(align: top_end, margin_bottom: xxs) {
                            Row(look: card, gap: 0, radius: radius_lg, background: card, border: border, padding: 17,
                                padding_bottom: 25, margin_top: 10) {
                                Column(gap: xs, fill: true, margin_end: md) {
                                    Text(contact.name, style: body_large, weight: semibold, color: text, lines: 1,
                                         id: contact.name_id)
                                    Text(contact.detail, style: caption, color: text_secondary, lines: 1)
                                }
                                // gap: call and edit by row (an indexed action needs a List row).
                                CircleAction(symbol: "phone.fill", tone: success, tap: add,
                                             tag: contact.call_id, heading: "Call", margin_end: sm)
                                CircleAction(symbol: "pencil", tone: primary, tap: add, tag: contact.edit_id,
                                             heading: "Edit")
                            }
                            if contact.alert {
                                Row(gap: 0, padding_end: md) {
                                    Row(gap: xs, radius: radius_md, background: primary_light, border: primary,
                                        padding_x: sm, padding_y: 3) {
                                        Icon("checkmark.circle.fill", size: 11, color: primary, decorative: true)
                                        Text("IN ALERT CIRCLE", style: badge, color: primary)
                                    }
                                }
                            }
                        }
                    }
                    // The last card's md, then sm above the buttons (less the 2 already below it).
                    AddButtons(add_tag: "contacts-add", import_tag: "contacts-import", margin_top: 18)
                }
            }
        }
    }
}

/// "Primary Caregiver • Son": the role's name, then the relationship if there is one.
fn contact_detail(c: &ContactRow) -> String {
    let role = match c.role.as_deref() {
        Some("primary_caregiver") => "Primary Caregiver",
        Some("caregiver") => "Caregiver",
        Some("family") => "Family",
        Some("neighbor") => "Neighbor",
        Some("friend") => "Friend",
        _ => "Other",
    };
    match c.relationship.as_deref().filter(|r| !r.is_empty()) {
        Some(relationship) => format!("{role} • {relationship}"),
        None => role.into(),
    }
}
