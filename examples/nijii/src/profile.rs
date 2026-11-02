//! The profile editor (android/app/.../profile/ProfileScreen.kt): everything about the person,
//! in four sections that open one at a time. Height, weight, the MedicAlert ID and hotline, and
//! the date of birth are formatted as they're typed, by nijii-core.

use nijii_core::mobility::MOBILITY_OPTION_KEYS;
use nijii_core::store::ProfileEntity;

use crate::{store, tr};

twinui::screen! {
    pub struct Profile {
        name: String,
        nickname: String,
        date_of_birth: String,
        height: String,
        weight: String,
        hair_color: String,
        eye_color: String,
        identifying_marks: String,
        medical_conditions: String,
        medications: String,
        allergies: String,
        cognitive_status: String,
        communication_preference: String,
        escalation_signs: String,
        deescalation_techniques: String,
        approach_guidance: String,
        likes: String,
        dislikes_triggers: String,
        safe_word: String,
        locative_device_info: String,
        id_bracelets: String,
        medic_alert_id: String,
        medic_alert_hotline: String,
        photo_uri: Option<String>,
        dominant_hand: String,
        /// The chosen mobility options (nijii's labels), "Other" among them for a custom one.
        mobility: Vec<String>,
        mobility_other: String,
        mobility_options: Vec<MobilityOption>,
        /// The open section: personal, medical, communication or devices; none when empty.
        expanded: String,
        /// The form as loaded, to tell whether leaving loses edits.
        loaded_as: String,
        /// The form is loaded for this visit: the screen appearing again (back from the photo
        /// picker and its cropper, or from the phone's home screen) keeps the edits, as nijii
        /// loads once per visit. Every way off the screen clears it.
        loaded: bool,
    }

    pub struct MobilityOption {
        pub words: String,
        pub tag: String,
        pub chosen: bool,
    }

    impl Profile {
        fn appeared(&mut self) {
            if std::mem::replace(&mut self.loaded, true) {
                return;
            }
            let p = store().profile_entity().ok().flatten().unwrap_or_default();
            self.name = p.name.clone();
            self.nickname = p.nickname.clone().unwrap_or_default();
            self.date_of_birth = p.date_of_birth.clone().unwrap_or_default();
            self.height = p.height.clone().unwrap_or_default();
            self.weight = p.weight.clone().unwrap_or_default();
            self.hair_color = p.hair_color.clone().unwrap_or_default();
            self.eye_color = p.eye_color.clone().unwrap_or_default();
            self.identifying_marks = p.identifying_marks.clone().unwrap_or_default();
            self.medical_conditions = p.medical_conditions.clone().unwrap_or_default();
            self.medications = p.medications.clone().unwrap_or_default();
            self.allergies = p.allergies.clone().unwrap_or_default();
            self.cognitive_status = p.cognitive_status.clone().unwrap_or_default();
            self.communication_preference = p.communication_preference.clone().unwrap_or_default();
            self.escalation_signs = p.escalation_signs.clone().unwrap_or_default();
            self.deescalation_techniques = p.deescalation_techniques.clone().unwrap_or_default();
            self.approach_guidance = p.approach_guidance.clone().unwrap_or_default();
            self.likes = p.likes.clone().unwrap_or_default();
            self.dislikes_triggers = p.dislikes_triggers.clone().unwrap_or_default();
            self.safe_word = p.safe_word.clone().unwrap_or_default();
            self.locative_device_info = p.locative_device_info.clone().unwrap_or_default();
            self.id_bracelets = p.id_bracelets.clone().unwrap_or_default();
            self.medic_alert_id = p.medic_alert_id.clone().unwrap_or_default();
            self.medic_alert_hotline = p.medic_alert_hotline.clone().unwrap_or_default();
            self.photo_uri = p.photo_uri.clone();
            self.dominant_hand = p.dominant_hand.clone().filter(|h| !h.is_empty()).unwrap_or_else(|| "unknown".into());
            let tokens: Vec<String> = p.mobility_level.unwrap_or_default().split(',').map(|t| t.trim().to_owned()).filter(|t| !t.is_empty()).collect();
            let known = |t: &str| MOBILITY_OPTION_KEYS.iter().any(|(label, _)| *label == t);
            let custom: Vec<String> = tokens.iter().filter(|t| !known(t)).cloned().collect();
            self.mobility = tokens.iter().filter(|t| known(t)).cloned().collect();
            if !custom.is_empty() {
                self.mobility.push("Other".into());
            }
            self.mobility_other = custom.join(", ");
            self.expanded = "personal".into();
            self.rebuild_options();
            self.loaded_as = self.snapshot();
        }

        fn rebuild_options(&mut self) {
            self.mobility_options = MOBILITY_OPTION_KEYS
                .iter()
                .map(|(label, key)| MobilityOption {
                    words: tr("profile", key),
                    tag: format!("profile-mobility-{}", label.to_lowercase().replace(' ', "-")),
                    chosen: self.mobility.iter().any(|m| m == label),
                })
                .collect();
        }

        /// The options chosen, "Other" replaced by its text (profile.tsx resolvedMobility).
        fn resolved_mobility(&self) -> String {
            let mut out: Vec<String> = self.mobility.iter().filter(|m| *m != "Other").cloned().collect();
            if self.mobility.iter().any(|m| m == "Other") && !self.mobility_other.trim().is_empty() {
                out.push(self.mobility_other.trim().to_owned());
            }
            out.join(", ")
        }

        fn snapshot(&self) -> String {
            self.name.clone() + "\n" + &self.nickname + "\n" + &self.date_of_birth + "\n" + &self.height + "\n" + &self.weight + "\n" + &self.hair_color + "\n" + &self.eye_color + "\n" + &self.identifying_marks + "\n" + &self.medical_conditions + "\n" + &self.medications + "\n" + &self.allergies + "\n" + &self.cognitive_status + "\n" + &self.communication_preference + "\n" + &self.escalation_signs + "\n" + &self.deescalation_techniques + "\n" + &self.approach_guidance + "\n" + &self.likes + "\n" + &self.dislikes_triggers + "\n" + &self.safe_word + "\n" + &self.locative_device_info + "\n" + &self.id_bracelets + "\n" + &self.medic_alert_id + "\n" + &self.medic_alert_hotline + "\n" + &self.dominant_hand + "\n" + &self.resolved_mobility() + "\n" + self.photo_uri.as_deref().unwrap_or("")
        }

        /// Back: asking first if there are edits.
        fn back(&mut self) {
            if self.snapshot() == self.loaded_as {
                self.loaded = false;
                twinui::navigation::back();
                return;
            }
            twinui::dialog::confirm(
                &tr("profile", "unsavedChanges.title"),
                &tr("profile", "unsavedChanges.message"),
                &tr("common", "keepEditing"),
                &tr("profile", "unsavedChanges.confirmLabel"),
                true,
                || {
                    ProfileModel::shared().update(|profile| profile.loaded = false);
                    twinui::navigation::back();
                },
            );
        }

        fn save(&mut self) {
            // name is NOT NULL: an empty one is refused (nijii's F-38).
            if self.name.trim().is_empty() {
                twinui::dialog::alert(&tr("common", "required"), &tr("profile", "errors.nameRequired"), &tr("common", "ok"));
                return;
            }
            let v = |s: &str| Some(s.trim().to_owned()).filter(|s| !s.is_empty());
            let name = self.name.trim().to_owned();
            let (hand, mobility, photo) = (self.dominant_hand.clone(), v(&self.resolved_mobility()), self.photo_uri.clone());
            let saved = store().save_profile(|p| ProfileEntity {
                name,
                nickname: v(&self.nickname),
                date_of_birth: v(&self.date_of_birth),
                height: v(&self.height),
                weight: v(&self.weight),
                hair_color: v(&self.hair_color),
                eye_color: v(&self.eye_color),
                identifying_marks: v(&self.identifying_marks),
                medical_conditions: v(&self.medical_conditions),
                medications: v(&self.medications),
                allergies: v(&self.allergies),
                cognitive_status: v(&self.cognitive_status),
                communication_preference: v(&self.communication_preference),
                escalation_signs: v(&self.escalation_signs),
                deescalation_techniques: v(&self.deescalation_techniques),
                approach_guidance: v(&self.approach_guidance),
                likes: v(&self.likes),
                dislikes_triggers: v(&self.dislikes_triggers),
                safe_word: v(&self.safe_word),
                locative_device_info: v(&self.locative_device_info),
                id_bracelets: v(&self.id_bracelets),
                medic_alert_id: v(&self.medic_alert_id),
                medic_alert_hotline: v(&self.medic_alert_hotline),
                photo_uri: photo,
                dominant_hand: Some(hand),
                mobility_level: mobility,
                ..p
            });
            match saved {
                Ok(()) => {
                    self.loaded_as = self.snapshot();
                    self.loaded = false;
                    // Home again, as nijii's onSaved.
                    twinui::navigation::reset(crate::home::Home::ROUTE);
                }
                Err(_) => twinui::dialog::alert(&tr("common", "error"), &tr("common", "saveFailed"), &tr("common", "ok")),
            }
        }

        /// The platform's date picker, at the date typed (or 1940-01-01), up to today.
        fn pick_dob(&mut self) {
            use chrono::Datelike;
            let day = |d: chrono::NaiveDate| twinui::dialog::Day { year: d.year(), month: d.month(), day: d.day() };
            let initial = nijii_core::age::parse_dob(&self.date_of_birth).or_else(|| chrono::NaiveDate::from_ymd_opt(1940, 1, 1));
            let Some(initial) = initial else { return };
            let latest = day(crate::today());
            twinui::dialog::date(day(initial), Some(latest), &tr("profile", "dateModal.apply"), &tr("profile", "dateModal.cancel"), |picked| {
                if let Some(date) = chrono::NaiveDate::from_ymd_opt(picked.year, picked.month, picked.day) {
                    ProfileModel::shared().update(|p| p.date_of_birth = nijii_core::age::format_dob(date));
                }
            });
        }

        fn format_dob(&mut self) { self.date_of_birth = nijii_core::formatters::format_dob_input(&self.date_of_birth); }
        fn format_height(&mut self) { self.height = nijii_core::formatters::format_height_input(&self.height); }
        fn format_weight(&mut self) { self.weight = nijii_core::formatters::format_weight_input(&self.weight); }
        fn format_medic_alert_id(&mut self) { self.medic_alert_id = nijii_core::formatters::format_medic_alert_id_input(&self.medic_alert_id); }
        fn format_hotline(&mut self) { self.medic_alert_hotline = nijii_core::phone::format_phone_input(&self.medic_alert_hotline); }

        fn toggle(&mut self, key: &str) {
            self.expanded = if self.expanded == key { String::new() } else { key.into() };
        }
        fn toggle_personal(&mut self) { self.toggle("personal"); }
        fn toggle_medical(&mut self) { self.toggle("medical"); }
        fn toggle_communication(&mut self) { self.toggle("communication"); }
        fn toggle_devices(&mut self) { self.toggle("devices"); }
        fn open_personal(&self) -> bool { self.expanded == "personal" }
        fn open_medical(&self) -> bool { self.expanded == "medical" }
        fn open_communication(&self) -> bool { self.expanded == "communication" }
        fn open_devices(&self) -> bool { self.expanded == "devices" }

        fn hand_left(&self) -> bool { self.dominant_hand == "left" }
        fn hand_right(&self) -> bool { self.dominant_hand == "right" }
        fn hand_unknown(&self) -> bool { self.dominant_hand == "unknown" }
        fn choose_left(&mut self) { self.dominant_hand = "left".into(); }
        fn choose_right(&mut self) { self.dominant_hand = "right".into(); }
        fn choose_unknown(&mut self) { self.dominant_hand = "unknown".into(); }

        fn toggle_mobility(&mut self, index: u32) {
            let Some((label, _)) = MOBILITY_OPTION_KEYS.get(index as usize) else { return };
            if let Some(at) = self.mobility.iter().position(|m| m == label) {
                self.mobility.remove(at);
                if *label == "Other" {
                    self.mobility_other.clear();
                }
            } else {
                self.mobility.push((*label).into());
            }
            self.rebuild_options();
        }

        fn other_chosen(&self) -> bool {
            self.mobility.iter().any(|m| m == "Other")
        }

        fn take_photo(&mut self) { Self::pick(twinui_photos::Source::Camera); }
        fn choose_photo(&mut self) { Self::pick(twinui_photos::Source::Library); }
        /// The picked photo goes into the form; Save keeps it.
        fn pick(source: twinui_photos::Source) {
            twinui_photos::pick(source, |photo| {
                if let Some(uri) = crate::keep_photo(photo) {
                    ProfileModel::shared().update(|profile| profile.photo_uri = Some(uri));
                }
            });
        }
        fn photo(&self) -> String { self.photo_uri.clone().unwrap_or_default() }
        fn has_photo(&self) -> bool { self.photo_uri.as_deref().is_some_and(|p| !p.is_empty()) }
        fn no_photo(&self) -> bool { !self.has_photo() }
    }

    component HandChoice(words, tag, chosen, tap) {
        if chosen {
            Card(action: tap, id: tag, radius: radius_md, background: tint, border: tint, padding_x: 0, padding_y: sm,
                 spacing: 0, align: center) {
                Text(words, style: body, weight: medium, color: on_primary)
            }
        } else {
            Card(action: tap, id: tag, radius: radius_md, background: clear, border: border, padding_x: 0, padding_y: sm,
                 spacing: 0, align: center) {
                Text(words, style: body, weight: medium, color: text)
            }
        }
    }

    view(on_appear: appeared, on_back: back) {
        Column(spacing: 0, background: background) {
            SaveHeader(heading: t("profile:screenTitle"), tag: "profile-title", back_tag: "profile-back",
                       save_words: t("profile:save"), save_tag: "profile-save", save: save)
            Scroll(spacing: 0, padding: lg, background: background) {
            // The photo. gap: nijii's empty circle has a dashed border.
            Column(spacing: 0, align: center) {
                if has_photo {
                    Photo(photo, size: 120, shape: circle, id: "profile-photo", decorative: true)
                }
                if no_photo {
                    Card(size: 120, radius: round, background: card, border: border, border_width: 2, padding: 0) {
                        Icon("camera.fill", size: 38, color: text_secondary, decorative: true)
                    }
                }
                Spacer(size: md)
                Row(spacing: md, align: center) {
                    Card(action: take_photo, id: "profile-photo-take", radius: radius_md, background: tint, border: tint,
                         padding_x: lg, padding_y: sm, rigid: true, spacing: 0) {
                        Text(t("profile:takePhoto"), style: body_bold, color: on_primary)
                    }
                    Card(action: choose_photo, id: "profile-photo-library", radius: radius_md, background: primary,
                         border: primary, padding_x: lg, padding_y: sm, rigid: true, spacing: 0) {
                        Text(t("profile:choosePhoto"), style: body_bold, color: on_primary)
                    }
                }
                Spacer(size: xl)
            }
            Card(radius: radius_lg, background: card, border: border, padding: 0, spacing: 0) {
                Card(action: toggle_personal, id: "profile-section-personal", background: clear, border: clear, radius: 0, padding: lg,
                     spacing: 0) {
                    Row(spacing: md) {
                        Card(size: 36, radius: round, background: primary_light, border: primary_light, padding: 0) {
                            Icon("person.fill", size: 16, color: primary, decorative: true)
                        }
                        Text(t("profile:sections.personal"), style: body_bold, color: text)
                        if open_personal {
                            Icon("chevron.up", size: 16, color: text_secondary, decorative: true)
                        } else {
                            Icon("chevron.down", size: 16, color: text_secondary, decorative: true)
                        }
                    }
                }
                if open_personal {
                    Column(spacing: 0, padding: lg) {
                    Column(spacing: 0) {
                        Text(t("profile:fields.name"), style: body_bold, color: text)
                        Spacer(size: xs)
                        TextField(name, placeholder: t("profile:fields.namePlaceholder"), id: "profile-field-name", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, height: 44, padding_x: md, capitalize: words)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.nickname"), style: body_bold, color: text)
                        Spacer(size: xs)
                        TextField(nickname, placeholder: t("profile:fields.nicknamePlaceholder"), id: "profile-field-nickname", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, height: 44, padding_x: md, capitalize: words)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.dateOfBirth"), style: body_bold, color: text)
                        Spacer(size: xs)
                        // The field and the calendar button share one border, as nijii's.
                        Card(radius: radius_md, background: card, border: border, padding_x: md, padding_y: 0, spacing: 0) {
                            Row(spacing: 0, align: center) {
                                TextField(date_of_birth, placeholder: "MM/DD/YYYY", id: "profile-field-dateOfBirth", style: field,
                                          color: text, placeholder_color: input_placeholder, background: clear, border: clear,
                                          radius: 0, height: 42, padding_x: 0, keyboard: number, on_change: format_dob)
                                Card(action: pick_dob, id: "profile-dob-calendar", background: clear, border: clear, padding: 0,
                                     radius: 0, rigid: true) {
                                    Row(spacing: 0, align: center) {
                                        Spacer(size: sm)
                                        Icon("calendar", size: 18, color: text_secondary, label: t("profile:dateModal.title"))
                                        Spacer(size: sm)
                                    }
                                }
                            }
                        }
                        Spacer(size: lg)
                    }
                    Row(spacing: md) {
                        Column(spacing: 0) {
                            Text(t("profile:fields.height"), style: body_bold, color: text)
                            Spacer(size: xs)
                            TextField(height, placeholder: t("profile:fields.heightPlaceholder"), id: "profile-field-height", style: field,
                                      color: text, placeholder_color: input_placeholder, background: card, border: border,
                                      radius: radius_md, height: 44, padding_x: md, keyboard: number, on_change: format_height)
                            Spacer(size: lg)
                        }
                        Column(spacing: 0) {
                            Text(t("profile:fields.weight"), style: body_bold, color: text)
                            Spacer(size: xs)
                            TextField(weight, placeholder: t("profile:fields.weightPlaceholder"), id: "profile-field-weight", style: field,
                                      color: text, placeholder_color: input_placeholder, background: card, border: border,
                                      radius: radius_md, height: 44, padding_x: md, keyboard: number, on_change: format_weight)
                            Spacer(size: lg)
                        }
                    }
                    Row(spacing: md) {
                        Column(spacing: 0) {
                            Text(t("profile:fields.hairColor"), style: body_bold, color: text)
                            Spacer(size: xs)
                            TextField(hair_color, placeholder: t("profile:fields.hairColorPlaceholder"), id: "profile-field-hairColor", style: field,
                                      color: text, placeholder_color: input_placeholder, background: card, border: border,
                                      radius: radius_md, height: 44, padding_x: md, capitalize: sentences)
                            Spacer(size: lg)
                        }
                        Column(spacing: 0) {
                            Text(t("profile:fields.eyeColor"), style: body_bold, color: text)
                            Spacer(size: xs)
                            TextField(eye_color, placeholder: t("profile:fields.eyeColorPlaceholder"), id: "profile-field-eyeColor", style: field,
                                      color: text, placeholder_color: input_placeholder, background: card, border: border,
                                      radius: radius_md, height: 44, padding_x: md, capitalize: sentences)
                            Spacer(size: lg)
                        }
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.identifyingMarks"), style: body_bold, color: text)
                        Spacer(size: xs)
                        Text(t("profile:fields.identifyingMarksHint"), style: caption, color: text_secondary)
                        Spacer(size: xs)
                        TextField(identifying_marks, placeholder: t("profile:fields.identifyingMarksPlaceholder"), id: "profile-field-identifyingMarks", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    }
                }
            }
            Spacer(size: md)
            Card(radius: radius_lg, background: card, border: border, padding: 0, spacing: 0) {
                Card(action: toggle_medical, id: "profile-section-medical", background: clear, border: clear, radius: 0, padding: lg,
                     spacing: 0) {
                    Row(spacing: md) {
                        Card(size: 36, radius: round, background: primary_light, border: primary_light, padding: 0) {
                            Icon("cross.fill", size: 16, color: primary, decorative: true)
                        }
                        Text(t("profile:sections.medical"), style: body_bold, color: text)
                        if open_medical {
                            Icon("chevron.up", size: 16, color: text_secondary, decorative: true)
                        } else {
                            Icon("chevron.down", size: 16, color: text_secondary, decorative: true)
                        }
                    }
                }
                if open_medical {
                    Column(spacing: 0, padding: lg) {
                    Column(spacing: 0) {
                        Text(t("profile:fields.medicalConditions"), style: body_bold, color: text)
                        Spacer(size: xs)
                        TextField(medical_conditions, placeholder: t("profile:fields.medicalConditionsPlaceholder"), id: "profile-field-medicalConditions", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.medications"), style: body_bold, color: text)
                        Spacer(size: xs)
                        TextField(medications, placeholder: t("profile:fields.medicationsPlaceholder"), id: "profile-field-medications", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.allergies"), style: body_bold, color: text)
                        Spacer(size: xs)
                        TextField(allergies, placeholder: t("profile:fields.allergiesPlaceholder"), id: "profile-field-allergies", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.cognitiveStatus"), style: body_bold, color: text)
                        Spacer(size: xs)
                        Text(t("profile:fields.cognitiveStatusHint"), style: caption, color: text_secondary)
                        Spacer(size: xs)
                        TextField(cognitive_status, placeholder: t("profile:fields.cognitiveStatusPlaceholder"), id: "profile-field-cognitiveStatus", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.dominantHand"), style: body_bold, color: text)
                        Spacer(size: xs)
                        Text(t("profile:fields.dominantHandHint"), style: caption, color: text_secondary)
                        Spacer(size: xs)
                        Row(spacing: sm) {
                            HandChoice(words: t("profile:fields.dominantHandLeft"), tag: "profile-hand-left", chosen: hand_left, tap: choose_left)
                            HandChoice(words: t("profile:fields.dominantHandRight"), tag: "profile-hand-right", chosen: hand_right, tap: choose_right)
                            HandChoice(words: t("profile:fields.dominantHandUnknown"), tag: "profile-hand-unknown", chosen: hand_unknown, tap: choose_unknown)
                        }
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.mobilityLevel"), style: body_bold, color: text)
                        Spacer(size: xs)
                        Flow(spacing: sm) {
                            for option, index in mobility_options {
                                if option.chosen {
                                    Card(action: toggle_mobility(index), id: option.tag, radius: round, background: tint, border: tint,
                                         padding_x: md, padding_y: xs, rigid: true, spacing: 0) {
                                        Text(option.words, style: body, weight: medium, color: on_primary)
                                    }
                                } else {
                                    Card(action: toggle_mobility(index), id: option.tag, radius: round, background: clear, border: border,
                                         padding_x: md, padding_y: xs, rigid: true, spacing: 0) {
                                        Text(option.words, style: body, weight: medium, color: text)
                                    }
                                }
                            }
                        }
                        if other_chosen {
                            Spacer(size: sm)
                            TextField(mobility_other, placeholder: t("profile:fields.mobilityOtherPlaceholder"),
                                      id: "profile-mobility-other-text", style: field, color: text,
                                      placeholder_color: input_placeholder, background: card, border: border, radius: radius_md,
                                      height: 44, padding_x: md, capitalize: sentences)
                        }
                        Spacer(size: lg)
                    }
                    }
                }
            }
            Spacer(size: md)
            Card(radius: radius_lg, background: card, border: border, padding: 0, spacing: 0) {
                Card(action: toggle_communication, id: "profile-section-communication", background: clear, border: clear, radius: 0, padding: lg,
                     spacing: 0) {
                    Row(spacing: md) {
                        Card(size: 36, radius: round, background: primary_light, border: primary_light, padding: 0) {
                            Icon("bubble.left.fill", size: 16, color: primary, decorative: true)
                        }
                        Text(t("profile:sections.communication"), style: body_bold, color: text)
                        if open_communication {
                            Icon("chevron.up", size: 16, color: text_secondary, decorative: true)
                        } else {
                            Icon("chevron.down", size: 16, color: text_secondary, decorative: true)
                        }
                    }
                }
                if open_communication {
                    Column(spacing: 0, padding: lg) {
                    Column(spacing: 0) {
                        Text(t("profile:fields.communicationPreference"), style: body_bold, color: text)
                        Spacer(size: xs)
                        TextField(communication_preference, placeholder: t("profile:fields.communicationPreferencePlaceholder"), id: "profile-field-communicationPreference", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.escalationSigns"), style: body_bold, color: text)
                        Spacer(size: xs)
                        Text(t("profile:fields.escalationSignsHint"), style: caption, color: text_secondary)
                        Spacer(size: xs)
                        TextField(escalation_signs, placeholder: t("profile:fields.escalationSignsPlaceholder"), id: "profile-field-escalationSigns", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.deescalationTechniques"), style: body_bold, color: text)
                        Spacer(size: xs)
                        Text(t("profile:fields.deescalationTechniquesHint"), style: caption, color: text_secondary)
                        Spacer(size: xs)
                        TextField(deescalation_techniques, placeholder: t("profile:fields.deescalationTechniquesPlaceholder"), id: "profile-field-deescalationTechniques", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.approachGuidance"), style: body_bold, color: text)
                        Spacer(size: xs)
                        TextField(approach_guidance, placeholder: t("profile:fields.approachGuidancePlaceholder"), id: "profile-field-approachGuidance", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.likes"), style: body_bold, color: text)
                        Spacer(size: xs)
                        Text(t("profile:fields.likesHint"), style: caption, color: text_secondary)
                        Spacer(size: xs)
                        TextField(likes, placeholder: t("profile:fields.likesPlaceholder"), id: "profile-field-likes", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.dislikesTriggers"), style: body_bold, color: text)
                        Spacer(size: xs)
                        Text(t("profile:fields.dislikesTriggersHint"), style: caption, color: text_secondary)
                        Spacer(size: xs)
                        TextField(dislikes_triggers, placeholder: t("profile:fields.dislikesTriggersPlaceholder"), id: "profile-field-dislikesTriggers", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.safeWord"), style: body_bold, color: text)
                        Spacer(size: xs)
                        Text(t("profile:fields.safeWordHint"), style: caption, color: text_secondary)
                        Spacer(size: xs)
                        TextField(safe_word, placeholder: t("profile:fields.safeWordPlaceholder"), id: "profile-field-safeWord", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, height: 44, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    }
                }
            }
            Spacer(size: md)
            Card(radius: radius_lg, background: card, border: border, padding: 0, spacing: 0) {
                Card(action: toggle_devices, id: "profile-section-devices", background: clear, border: clear, radius: 0, padding: lg,
                     spacing: 0) {
                    Row(spacing: md) {
                        Card(size: 36, radius: round, background: primary_light, border: primary_light, padding: 0) {
                            Icon("location.fill", size: 16, color: primary, decorative: true)
                        }
                        Text(t("profile:sections.devices"), style: body_bold, color: text)
                        if open_devices {
                            Icon("chevron.up", size: 16, color: text_secondary, decorative: true)
                        } else {
                            Icon("chevron.down", size: 16, color: text_secondary, decorative: true)
                        }
                    }
                }
                if open_devices {
                    Column(spacing: 0, padding: lg) {
                    Column(spacing: 0) {
                        Text(t("profile:fields.locativeDeviceInfo"), style: body_bold, color: text)
                        Spacer(size: xs)
                        Text(t("profile:fields.locativeDeviceInfoHint"), style: caption, color: text_secondary)
                        Spacer(size: xs)
                        TextField(locative_device_info, placeholder: t("profile:fields.locativeDeviceInfoPlaceholder"), id: "profile-field-locativeDeviceInfo", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.idBracelets"), style: body_bold, color: text)
                        Spacer(size: xs)
                        Text(t("profile:fields.idBraceletsHint"), style: caption, color: text_secondary)
                        Spacer(size: xs)
                        TextField(id_bracelets, placeholder: t("profile:fields.idBraceletsPlaceholder"), id: "profile-field-idBracelets", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, lines: 4, padding_x: md, capitalize: sentences)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.medicAlertId"), style: body_bold, color: text)
                        Spacer(size: xs)
                        TextField(medic_alert_id, placeholder: t("profile:fields.medicAlertIdPlaceholder"), id: "profile-field-medicAlertId", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, height: 44, padding_x: md, capitalize: sentences, on_change: format_medic_alert_id)
                        Spacer(size: lg)
                    }
                    Column(spacing: 0) {
                        Text(t("profile:fields.medicAlertHotline"), style: body_bold, color: text)
                        Spacer(size: xs)
                        Text(t("profile:fields.medicAlertHotlineHint"), style: caption, color: text_secondary)
                        Spacer(size: xs)
                        TextField(medic_alert_hotline, placeholder: t("profile:fields.medicAlertHotlinePlaceholder"), id: "profile-field-medicAlertHotline", style: field,
                                  color: text, placeholder_color: input_placeholder, background: card, border: border,
                                  radius: radius_md, height: 44, padding_x: md, keyboard: phone, on_change: format_hotline)
                        Spacer(size: lg)
                    }
                    }
                }
            }
            Spacer(size: md)
            Spacer(size: 40)
            }
        }
    }
}
