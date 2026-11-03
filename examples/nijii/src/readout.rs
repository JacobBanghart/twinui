//! The 911 info sheet (android/app/.../readout/ReadoutScreen.kt): call 911, the script to read
//! to dispatch, and everything about the person, the last-seen time, their contacts, and the
//! Silver Alert note. nijii-core writes the script, what's missing from it and the copy block.

use nijii_core::clock::AppClock;
use nijii_core::readout::{self, ReadoutInput};
use nijii_core::Profile;
use serde_json::json;

use nijii_core::alerts::DialTarget;

use crate::analytics::{self, Event};
use crate::{local_date_time, store, today, tr, translator, trv};

twinui::screen! {
    pub struct Readout {
        profile: Option<Profile>,
        last_seen: Option<String>,
        expanded: bool,
        /// "script" or "all" for a moment after copying.
        copied: String,
        copied_at: i64,
        chips: Vec<InfoChip>,
        marks: Vec<InfoRow>,
        medical: Vec<InfoRow>,
        communication: Vec<InfoRow>,
        devices: Vec<InfoRow>,
        contacts: Vec<ContactRow>,
        phones: Vec<String>,
    }

    pub struct InfoRow {
        pub label: String,
        pub value: String,
    }

    pub struct InfoChip {
        pub label: String,
        pub value: String,
    }

    pub struct ContactRow {
        pub name: String,
        pub detail: String,
        pub phone: String,
        pub tag: String,
    }

    impl Readout {
        fn photo(&self) -> String { self.profile.as_ref().and_then(|p| p.photo_uri.clone()).unwrap_or_default() }
        fn has_photo(&self) -> bool { !self.photo().is_empty() }
        fn no_photo(&self) -> bool { self.photo().is_empty() }

        fn appeared(&mut self) {
            let store = store();
            let contacts = store.emergency_contacts().unwrap_or_default();
            // Last seen is when the active emergency started.
            self.last_seen = store.active_emergency().ok().flatten().and_then(|e| e.started_at_ms()).map(local_date_time);
            let p = store.profile().ok().flatten();
            let t = translator("readout");
            let rows = |pairs: Vec<(&str, Option<String>)>| -> Vec<InfoRow> {
                pairs
                    .into_iter()
                    .filter_map(|(key, value)| value.filter(|v| !v.is_empty()).map(|value| InfoRow { label: t.t(key), value }))
                    .collect()
            };
            if let Some(p) = &p {
                let hand = p.dominant_hand.clone().filter(|h| !h.is_empty() && h != "unknown");
                let mut chips = Vec::new();
                for (key, value) in [
                    ("sections.appearance.height", p.height.clone()),
                    ("sections.appearance.weight", p.weight.clone()),
                    ("sections.appearance.hair", p.hair_color.clone()),
                    ("sections.appearance.eyes", p.eye_color.clone()),
                ] {
                    if let Some(value) = value.filter(|v| !v.is_empty()) {
                        chips.push(InfoChip { label: t.t(key), value });
                    }
                }
                if let Some(hand) = hand {
                    let side = if hand == "left" { "sections.appearance.handLeft" } else { "sections.appearance.handRight" };
                    chips.push(InfoChip { label: t.t("sections.appearance.dominantHand"), value: t.t(side) });
                }
                if let Some(level) = p.mobility_level.clone().filter(|m| !m.is_empty()) {
                    chips.push(InfoChip { label: t.t("sections.appearance.mobility"), value: nijii_core::mobility::describe_mobility(&level, &t) });
                }
                self.chips = chips;
                self.marks = rows(vec![("sections.appearance.identifyingMarks", p.identifying_marks.clone())]);
                self.medical = rows(vec![
                    ("sections.medical.conditions", p.medical_conditions.clone()),
                    ("sections.medical.medications", p.medications.clone()),
                    ("sections.medical.allergies", p.allergies.clone()),
                    ("sections.medical.cognitiveStatus", p.cognitive_status.clone()),
                ]);
                self.communication = rows(vec![
                    ("sections.communication.communication", p.communication_preference.clone()),
                    ("sections.communication.approach", p.approach_guidance.clone()),
                    ("sections.communication.escalation", p.escalation_signs.clone()),
                    ("sections.communication.deescalation", p.deescalation_techniques.clone()),
                    ("sections.communication.likes", p.likes.clone()),
                    ("sections.communication.triggers", p.dislikes_triggers.clone()),
                    ("sections.communication.safeWord", p.safe_word.clone()),
                ]);
                self.devices = rows(vec![
                    ("sections.devices.locator", p.locative_device_info.clone()),
                    ("sections.devices.idBracelet", p.id_bracelets.clone()),
                    ("sections.devices.medicAlertId", p.medic_alert_id.clone()),
                ]);
            }
            self.profile = p;
            self.phones = contacts.iter().map(|c| c.phone.clone()).collect();
            self.contacts = contacts
                .iter()
                .enumerate()
                .map(|(i, c)| ContactRow {
                    name: c.name.clone(),
                    detail: c.relationship.clone().filter(|r| !r.is_empty()).unwrap_or_else(|| {
                        c.role.as_ref().map(|r| tr("contacts", &format!("roles.{r}"))).unwrap_or_default()
                    }),
                    phone: nijii_core::phone::format_phone_number(&c.phone),
                    tag: format!("readout-contact-{i}-call"),
                })
                .collect();
        }

        fn input(&self) -> Option<ReadoutInput> {
            self.profile.clone().map(|profile| ReadoutInput { profile, last_seen_time: self.last_seen.clone(), today: today() })
        }

        fn back(&mut self) {
            analytics::screen_viewed("home", "readout_back");
            twinui::navigation::back();
        }

        fn call_911(&mut self) {
            analytics::event(Event::Readout_911_Called);
            analytics::dial(&tr("common", "emergencyNumber"), DialTarget::Emergency, "readout");
        }

        fn toggle_script(&mut self) {
            self.expanded = !self.expanded;
        }

        fn script(&self) -> String {
            self.input().map(|i| readout::build_script(&i, &translator("readout"))).unwrap_or_default()
        }

        fn has_missing(&self) -> bool {
            self.input().is_some_and(|i| !readout::missing_script_details(&i, &translator("readout")).is_empty())
        }

        fn missing(&self) -> String {
            let details = self.input().map(|i| readout::missing_script_details(&i, &translator("readout"))).unwrap_or_default();
            trv("readout", "sections.script.missingDetails", &[("details", json!(details.join(", ")))])
        }

        fn copy_script(&mut self) {
            if twinui::clipboard::copy(&self.script()) {
                analytics::event(Event::ReadoutScriptCopied);
                self.copied = "script".into();
                self.copied_at = AppClock::now_ms();
            }
        }

        fn copy_all(&mut self) {
            let block = self.input().map(|i| readout::build_copy_block(&i, &translator("readout"))).unwrap_or_default();
            if twinui::clipboard::copy(&block) {
                analytics::event(Event::ReadoutDetailsCopied);
                self.copied = "all".into();
                self.copied_at = AppClock::now_ms();
            }
        }

        /// "Copied" shows for a moment.
        fn tick(&mut self) {
            if !self.copied.is_empty() && AppClock::now_ms() - self.copied_at >= 1800 {
                self.copied.clear();
            }
        }

        fn script_copied(&self) -> bool { self.copied == "script" }
        fn all_copied(&self) -> bool { self.copied == "all" }

        fn call_contact(&mut self, index: u32) {
            if let Some(phone) = self.phones.get(index as usize) {
                analytics::event(Event::ReadoutContactCalled);
                analytics::dial(phone, DialTarget::Contact, "readout");
            }
        }

        fn call_hotline(&mut self) {
            if let Some(h) = self.profile.as_ref().and_then(|p| p.medic_alert_hotline.clone()) {
                analytics::event(Event::ReadoutMedicalertHotlineCalled);
                analytics::dial(&nijii_core::phone::strip_phone_formatting(&h), DialTarget::Medicalert, "readout");
            }
        }

        fn name(&self) -> String { self.profile.as_ref().map(|p| p.name.clone()).unwrap_or_default() }
        fn has_nickname(&self) -> bool { self.profile.as_ref().is_some_and(|p| p.nickname.as_deref().is_some_and(|n| !n.is_empty())) }
        fn goes_by(&self) -> String {
            let n = self.profile.as_ref().and_then(|p| p.nickname.clone()).unwrap_or_default();
            trv("readout", "sections.identity.goesBy", &[("nickname", json!(n))])
        }
        fn has_dob(&self) -> bool { self.profile.as_ref().is_some_and(|p| p.date_of_birth.as_deref().is_some_and(|d| !d.is_empty())) }
        fn dob(&self) -> String {
            let d = self.profile.as_ref().and_then(|p| p.date_of_birth.clone()).unwrap_or_default();
            trv("readout", "sections.identity.dob", &[("dob", json!(d))])
        }
        fn has_last_seen(&self) -> bool { self.last_seen.is_some() }
        fn last_seen_text(&self) -> String { self.last_seen.clone().unwrap_or_default() }
        fn show_appearance(&self) -> bool { !self.chips.is_empty() || !self.marks.is_empty() }
        fn has_chips(&self) -> bool { !self.chips.is_empty() }
        fn needs_vehicle(&self) -> bool {
            readout::needs_vehicle_check(self.profile.as_ref().and_then(|p| p.mobility_level.as_deref()))
        }
        fn vehicle_note(&self) -> String {
            let level = self.profile.as_ref().and_then(|p| p.mobility_level.clone()).unwrap_or_default();
            tr("readout", &format!("vehicleCheck.{}", readout::vehicle_check_kind(&level).key()))
        }
        fn has_medical(&self) -> bool { !self.medical.is_empty() }
        fn has_communication(&self) -> bool { !self.communication.is_empty() }
        fn has_hotline(&self) -> bool { self.profile.as_ref().is_some_and(|p| p.medic_alert_hotline.as_deref().is_some_and(|h| !h.is_empty())) }
        fn hotline(&self) -> String { self.profile.as_ref().and_then(|p| p.medic_alert_hotline.clone()).unwrap_or_default() }
        fn show_devices(&self) -> bool { !self.devices.is_empty() || self.has_hotline() }
        fn has_contacts(&self) -> bool { !self.contacts.is_empty() }
        fn silver_body(&self) -> String {
            trv("readout", "silverAlert.body", &[("emergencyNumber", json!(tr("common", "emergencyNumber")))])
        }
    }

    // A readout card: a hairline border, radius lg, lg inside, xs between.
    component Section(symbol, heading, tint_color) {
        Row(spacing: xs) {
            Icon(symbol, size: 14, color: tint_color, decorative: true)
            Text(heading, style: section, color: tint_color, upper: true)
        }
    }

    component InfoLine(label, value) {
        Column(spacing: 0) {
            Divider(color: rule)
            Spacer(size: sm)
            Text(label, style: info_label, color: text_secondary, upper: true)
            Spacer(size: 2)
            Text(value, style: modal_text, color: text, lines: 4)
            Spacer(size: sm)
        }
    }

    component Warn(words, symbol_size) {
        Card(radius: radius_lg, background: warning_wash, border: warning_border, padding: md, spacing: 0) {
            Row(spacing: sm) {
                Icon("exclamationmark.triangle.fill", size: symbol_size, color: warning, decorative: true)
                Text(words, style: field, color: warning_text)
            }
        }
    }

    view(on_appear: appeared, every_second: tick) {
        Column(spacing: 0, background: background) {
            ScreenHeader(heading: t("readout:screenTitle"), tag: "readout-title", back_tag: "readout-back")
            Scroll(spacing: md, padding: lg, background: background) {
                Card(action: call_911, id: "readout-call-911", radius: radius_lg, background: error, border: error, shadow: 2,
                     padding_x: 0, padding_y: lg, spacing: 0, align: center) {
                    Text(t("readout:callButton"), style: body_large, weight: bold, color: on_primary)
                }
                Card(radius: radius_lg, background: card, border: border, border_width: 0.5, padding: lg, spacing: xs) {
                    Card(action: toggle_script, id: "readout-script-toggle", background: clear, border: clear, radius: 0,
                         padding: 0, spacing: 0) {
                        Row(spacing: 0) {
                            Section(symbol: "phone.connection.fill", heading: t("readout:sections.script.label"),
                                    tint_color: success)
                            if expanded {
                                Icon("chevron.up", size: 16, color: text_secondary, decorative: true)
                            } else {
                                Icon("chevron.down", size: 16, color: text_secondary, decorative: true)
                            }
                        }
                    }
                    if expanded {
                        Text(t("readout:sections.script.hint"), style: caption, color: text_secondary)
                        Text(script, style: modal_text, color: text, id: "readout-script-text")
                        if has_missing {
                            Spacer(size: sm)
                            Text(missing, style: caption, color: warning, id: "readout-script-missing")
                        }
                    } else {
                        Text(t("readout:sections.script.collapsed"), style: caption, color: text_secondary)
                    }
                }
                // Who they are.
                Card(radius: radius_lg, background: card, border: border, border_width: 0.5, padding: lg, spacing: xs) {
                    Row(spacing: md) {
                        if has_photo {
                            Card(size: 80, radius: radius_md, background: clear, border: clear, border_width: 0, padding: 0) {
                                Photo(photo, size: 80, id: "readout-photo", decorative: true)
                            }
                        }
                        if no_photo {
                            Card(size: 80, radius: radius_md, background: primary_light, border: primary_light, padding: 0) {
                                Icon("person.fill", size: 36, color: primary, decorative: true)
                            }
                        }
                        Column(spacing: xs) {
                            Text(name, style: headline, color: text, lines: 1)
                            if has_nickname {
                                Text(goes_by, style: body, italic: true, color: text_secondary, lines: 1)
                            }
                            if has_dob {
                                Row(spacing: xs) {
                                    Icon("calendar", size: 12, color: text_secondary, decorative: true)
                                    Text(dob, style: caption, color: text_secondary)
                                }
                            }
                        }
                    }
                }
                if has_last_seen {
                    Card(radius: radius_lg, background: card, border: border, border_width: 0.5, padding: lg, spacing: xs) {
                        Section(symbol: "clock.fill", heading: t("readout:sections.location.title"), tint_color: primary)
                        InfoLine(label: t("readout:sections.location.time"), value: last_seen_text)
                    }
                }
                if show_appearance {
                    Card(radius: radius_lg, background: card, border: border, border_width: 0.5, padding: lg, spacing: xs) {
                        Section(symbol: "eye.fill", heading: t("readout:sections.appearance.title"), tint_color: primary)
                        if has_chips {
                            Flow(spacing: sm) {
                                for chip in chips {
                                    Card(radius: radius_md, background: surface, border: border, border_width: 0.5,
                                         padding_x: md, padding_y: sm, rigid: true, align: center, spacing: 0) {
                                        Text(chip.label, style: small, color: text_secondary)
                                        Text(chip.value, style: body_bold, color: text, lines: 1)
                                    }
                                }
                            }
                        }
                        if needs_vehicle {
                            Spacer(size: sm)
                            Warn(words: vehicle_note, symbol_size: 14)
                        }
                        for row in marks {
                            InfoLine(label: row.label, value: row.value)
                        }
                    }
                }
                Warn(words: t("readout:wearingCard"), symbol_size: 16)
                if has_medical {
                    Card(radius: radius_lg, background: card, border: border, border_width: 0.5, padding: lg, spacing: xs) {
                        Section(symbol: "cross.fill", heading: t("readout:sections.medical.title"), tint_color: error)
                        for row in medical {
                            InfoLine(label: row.label, value: row.value)
                        }
                    }
                }
                if has_communication {
                    Card(radius: radius_lg, background: card, border: border, border_width: 0.5, padding: lg, spacing: xs) {
                        Section(symbol: "bubble.left.fill", heading: t("readout:sections.communication.title"), tint_color: primary)
                        for row in communication {
                            InfoLine(label: row.label, value: row.value)
                        }
                    }
                }
                if show_devices {
                    Card(radius: radius_lg, background: card, border: border, border_width: 0.5, padding: lg, spacing: xs) {
                        Section(symbol: "location.fill", heading: t("readout:sections.devices.title"), tint_color: primary)
                        for row in devices {
                            InfoLine(label: row.label, value: row.value)
                        }
                        if has_hotline {
                            Card(action: call_hotline, id: "readout-medicalert-hotline", background: clear, border: clear,
                                 radius: 0, padding: 0, spacing: 0) {
                                InfoLine(label: t("readout:sections.devices.medicAlertHotline"), value: hotline)
                            }
                        }
                    }
                }
                if has_contacts {
                    Card(radius: radius_lg, background: card, border: border, border_width: 0.5, padding: lg, spacing: xs) {
                        Section(symbol: "phone.fill", heading: t("readout:contacts.title"), tint_color: success)
                        for contact, index in contacts {
                            Divider(color: border)
                            Spacer(size: sm)
                            Row(spacing: md) {
                                Column(spacing: 2) {
                                    Text(contact.name, style: body_bold, color: text, lines: 1)
                                    Text(contact.detail, style: caption, color: text_secondary, lines: 1)
                                }
                                Card(action: call_contact(index), id: contact.tag, radius: radius_md, background: success,
                                     border: success, padding_x: md, padding_y: sm, rigid: true, spacing: 0) {
                                    Row(spacing: xs) {
                                        Icon("phone.fill", size: 14, color: on_primary, decorative: true)
                                        Text(contact.phone, style: body_bold, color: on_primary)
                                    }
                                }
                            }
                        }
                    }
                }
                Column(spacing: sm) {
                    Card(action: copy_script, id: "readout-copy-script", radius: radius_md, background: primary, border: primary,
                         padding_x: 0, padding_y: md, spacing: 0) {
                        Row(spacing: sm, align: center) {
                            if script_copied {
                                Icon("checkmark.circle.fill", size: 18, color: on_primary, decorative: true)
                                Text(t("readout:copiedScriptButton"), style: body, color: on_primary)
                            } else {
                                Icon("doc.on.clipboard.fill", size: 18, color: on_primary, decorative: true)
                                Text(t("readout:copyScriptButton"), style: body, color: on_primary)
                            }
                        }
                    }
                    Card(action: copy_all, id: "readout-copy-all", radius: radius_md, background: card, border: border,
                         padding_x: 0, padding_y: md, spacing: 0) {
                        Row(spacing: sm, align: center) {
                            if all_copied {
                                Icon("checkmark.circle.fill", size: 18, color: success, decorative: true)
                                Text(t("readout:copiedFullButton"), style: body, color: text)
                            } else {
                                Icon("square.and.arrow.up", size: 18, color: text, decorative: true)
                                Text(t("readout:copyFullButton"), style: body, color: text)
                            }
                        }
                    }
                }
                Card(radius: radius_lg, background: silver_bg, border: silver_border, padding: 17, spacing: sm) {
                    Text(t("readout:silverAlert.title"), style: body_bold, color: silver_title)
                    Text(silver_body, style: modal_text, color: silver_text)
                }
                Spacer(size: md)
            }
        }
    }
}
