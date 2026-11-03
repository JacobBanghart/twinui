//! Onboarding (android/app/.../onboarding/): welcome, the person's name, a photo, appearance,
//! a first contact, done. Each step marks itself complete in the store, as nijii's do.

use nijii_core::Store;

use serde_json::json;

use crate::analytics::{self, Event};
use crate::store;

twinui::screen! {
    /// The first step (WelcomeScreen.kt): what the app does, the theme, Get Started.
    pub struct Welcome {
        theme: String,
        /// The content has scrolled: the scroll hint goes.
        scrolled: bool,
    }

    impl Welcome {
        fn appeared(&mut self) {
            self.theme = store().setting(Store::THEME_PREFERENCE).ok().flatten().unwrap_or_else(|| "system".into());
        }

        fn theme_light(&self) -> bool { self.theme == "light" }
        fn theme_dark(&self) -> bool { self.theme == "dark" }
        fn theme_system(&self) -> bool { self.theme == "system" }
        fn choose_light(&mut self) { self.choose("light"); }
        fn choose_dark(&mut self) { self.choose("dark"); }
        fn choose_system(&mut self) { self.choose("system"); }

        fn choose(&mut self, theme: &str) {
            analytics::track(Event::SettingsThemeChanged, json!({ "theme": theme, "source": "onboarding_welcome" }));
            let _ = store().put_setting(Store::THEME_PREFERENCE, theme);
            self.theme = theme.into();
            crate::apply_theme(theme);
        }

        fn get_started(&mut self) {
            analytics::step(true, "welcome");
            let _ = store().complete_step("welcome");
            twinui::navigation::push(Name::ROUTE);
        }
    }

    component Feature(symbol, heading, words) {
        Card(radius: radius_lg, background: feature_bg, border: feature_bg, padding: lg, spacing: 0) {
            Row(spacing: lg) {
                Card(size: 44, radius: round, background: primary_light, border: primary_light, padding: 0) {
                    Text(symbol, style: emoji)
                }
                Column(spacing: xs) {
                    Text(heading, style: body_bold, color: text)
                    Text(words, style: body, color: text_secondary)
                }
            }
        }
    }

    component ThemeChoice(symbol, name, tag, chosen, tap) {
        if chosen {
            Card(action: tap, id: tag, radius: radius_lg, background: primary_light, border: tint, border_width: 2,
                 padding: md, spacing: 0) {
                Row(spacing: sm, align: center) {
                    Text(symbol, style: emoji_small)
                    Text(name, style: body_large, weight: semibold, color: tint)
                }
            }
        } else {
            Card(action: tap, id: tag, radius: radius_lg, background: option_bg, border: clear, border_width: 2,
                 padding: md, spacing: 0) {
                Row(spacing: sm, align: center) {
                    Text(symbol, style: emoji_small)
                    Text(name, style: body_large, weight: medium, color: text_secondary)
                }
            }
        }
    }

    view(on_appear: appeared) {
        Column(spacing: 0, background: background) {
            // xl around, xxxl on top (xl + 24).
            Scroll(spacing: 0, padding: xl, background: background, scrolled: scrolled) {
                Spacer(size: xl)
                Column(spacing: 0, align: center) {
                    Image(asset: "logo_full.png", decorative: true, size: 180)
                    Spacer(size: xl)
                    Text(t("onboarding:welcome.title"), style: welcome_title, color: text, align: center)
                    Spacer(size: lg)
                    Text(t("onboarding:welcome.description"), style: body_large, color: text_secondary, align: center)
                }
                Spacer(size: xxl)
                Column(spacing: lg) {
                    Feature(symbol: "⏱️", heading: t("onboarding:welcome.features.timer.title"),
                            words: t("onboarding:welcome.features.timer.description"))
                    Feature(symbol: "📋", heading: t("onboarding:welcome.features.readout.title"),
                            words: t("onboarding:welcome.features.readout.description"))
                    Feature(symbol: "🔒", heading: t("onboarding:welcome.features.privacy.title"),
                            words: t("onboarding:welcome.features.privacy.description"))
                }
                Spacer(size: xxl)
                Text(t("onboarding:welcome.themeLabel"), style: caption, color: text_disabled, weight: semibold,
                     upper: true, tracking: 1)
                Spacer(size: md)
                Row(spacing: md) {
                    ThemeChoice(symbol: "☀️", name: t("onboarding:welcome.themeOptions.light"),
                                tag: "onboarding-welcome-theme-light", chosen: theme_light, tap: choose_light)
                    ThemeChoice(symbol: "🌙", name: t("onboarding:welcome.themeOptions.dark"),
                                tag: "onboarding-welcome-theme-dark", chosen: theme_dark, tap: choose_dark)
                    ThemeChoice(symbol: "📱", name: t("onboarding:welcome.themeOptions.auto"),
                                tag: "onboarding-welcome-theme-system", chosen: theme_system, tap: choose_system)
                }
            }
            // The footer stays put under the scrolling content.
            Column(spacing: lg, padding: lg) {
                if !scrolled {
                    Text(t("onboarding:welcome.scrollHint"), style: caption, color: text_disabled, weight: semibold,
                         upper: true, tracking: 1, align: center)
                }
                Card(action: get_started, id: "onboarding-get-started", radius: radius_lg, background: primary,
                     border: primary, padding_x: 0, padding_y: md, spacing: 0, align: center) {
                    Text(t("onboarding:welcome.getStarted"), style: body_large, weight: semibold, color: on_primary)
                }
                Text(t("onboarding:welcome.privacy"), style: caption, color: text_disabled, align: center)
            }
        }
    }
}

twinui::screen! {
    /// Step 1 of 4 (NameScreen.kt): the person's name, and what they go by.
    pub struct Name {
        name: String,
        nickname: String,
    }

    impl Name {
        fn back(&mut self) {
            twinui::navigation::back();
        }

        fn has_name(&self) -> bool {
            !self.name.trim().is_empty()
        }

        fn save(&mut self) {
            let (name, nickname) = (self.name.trim().to_owned(), self.nickname.trim().to_owned());
            let store = store();
            // gap: nijii shows "Failed to save" under the fields when this fails.
            let saved = store
                .save_profile(|p| nijii_core::store::ProfileEntity { name, nickname: Some(nickname).filter(|n| !n.is_empty()), ..p })
                .and_then(|_| store.complete_step("profile_name"));
            drop(store);
            match saved {
                Ok(()) => {
                    analytics::step(true, "profile_name");
                    twinui::navigation::push(Photo::ROUTE);
                }
                Err(e) => analytics::save_failed("onboarding_name", "save", &e),
            }
        }
    }

    view {
        Column(spacing: 0, background: background) {
            // OnboardingScaffold: the steps scroll (xl at the sides, 20 on top) above a footer.
            Scroll(spacing: 0, padding_x: xl, padding_y: 0, background: background) {
                Spacer(size: 20)
                StepHeader(w1: 24, c1: primary, w2: 8, c2: border, w3: 8, c3: border, w4: 8, c4: border)
                Text(t("onboarding:name.title"), style: title, color: text)
                Spacer(size: sm)
                Text(t("onboarding:name.subtitle"), style: body, color: text_secondary)
                Spacer(size: xxl)
                Text(t("onboarding:name.nameLabel"), style: body_bold, color: text)
                Spacer(size: sm)
                Input(value: name, hint: t("onboarding:name.namePlaceholder"), tag: "onboarding-name-input")
                Spacer(size: xl)
                Text(t("onboarding:name.nicknameLabel"), style: body_bold, color: text)
                Spacer(size: sm)
                Input(value: nickname, hint: t("onboarding:name.nicknamePlaceholder"), tag: "onboarding-name-nickname")
                Spacer(size: sm)
                Text(t("onboarding:name.nicknameHint"), style: body, color: text_disabled)
            }
            Column(spacing: md, padding: lg) {
                Card(action: save, enabled: has_name, id: "onboarding-name-continue", radius: radius_lg, background: primary,
                     border: primary, padding_x: 0, padding_y: md, spacing: 0, align: center) {
                    Text(t("onboarding:name.continue"), style: body_large, weight: semibold, color: on_primary)
                }
            }
        }
    }
}

twinui::screen! {
    /// Step 2 of 4 (PhotoScreen.kt): a recent photo, taken or chosen and cropped square.
    pub struct Photo {
        photo: String,
        saving: bool,
    }

    impl Photo {
        fn back(&mut self) {
            twinui::navigation::back();
        }

        fn take(&mut self) {
            analytics::event(Event::ProfilePhotoTaken);
            Self::pick(twinui_photos::Source::Camera);
        }
        fn choose(&mut self) {
            analytics::event(Event::ProfilePhotoChosen);
            Self::pick(twinui_photos::Source::Library);
        }
        fn pick(source: twinui_photos::Source) {
            twinui_photos::pick(source, |photo| {
                if let Some(uri) = crate::keep_photo(photo) {
                    PhotoModel::shared().update(|screen| screen.photo = uri);
                }
            });
        }
        fn has_photo(&self) -> bool { !self.photo.is_empty() }
        fn no_photo(&self) -> bool { self.photo.is_empty() }
        fn continue_words(&self) -> String {
            crate::tr(if self.saving { "common" } else { "onboarding" }, if self.saving { "saving" } else { "photo.continue" })
        }
        fn can_continue(&self) -> bool { !self.photo.is_empty() && !self.saving }

        fn skip(&mut self) {
            analytics::step(false, "profile_photo");
            let _ = store().complete_step("profile_photo");
            twinui::navigation::push(Appearance::ROUTE);
        }

        /// Saves the photo to the profile, then on to Appearance.
        fn keep(&mut self) {
            self.saving = true;
            let store = store();
            let photo = self.photo.clone();
            let _ = store.save_profile(|p| nijii_core::store::ProfileEntity { photo_uri: Some(photo), ..p });
            let _ = store.complete_step("profile_photo");
            drop(store);
            analytics::step(true, "profile_photo");
            self.saving = false;
            twinui::navigation::push(Appearance::ROUTE);
        }
    }

    component OutlineButton(words, tag, tap) {
        Card(action: tap, id: tag, radius: radius_lg, background: clear, border: primary, padding_x: 0, padding_y: 15,
             spacing: 0, align: center) {
            Text(words, style: body_bold, color: primary)
        }
    }

    view {
        Column(spacing: 0, background: background) {
            Scroll(spacing: 0, padding_x: xl, padding_y: 0, background: background) {
                Spacer(size: 20)
                StepHeader(w1: 8, c1: primary, w2: 24, c2: primary, w3: 8, c3: border, w4: 8, c4: border)
                Text(t("onboarding:photo.title"), style: title, color: text)
                Spacer(size: sm)
                Text(t("onboarding:photo.subtitle"), style: body, color: text_secondary)
                Spacer(size: xl)
                Row(spacing: 0, align: center) {
                    if has_photo {
                        Photo(photo, size: 200, shape: circle, id: "onboarding-photo-preview", decorative: true)
                    }
                    // gap: nijii's circle has a dashed border.
                    if no_photo {
                        Card(size: 200, radius: round, background: surface, border: border, border_width: 2, padding: 0) {
                            Text("📷", style: icon_large)
                            Spacer(size: sm)
                            Text(t("onboarding:photo.noPhoto"), style: body, color: text_secondary)
                        }
                    }
                }
                Spacer(size: xl)
                Column(spacing: md) {
                    OutlineButton(words: t("onboarding:photo.takePhoto"), tag: "onboarding-photo-take", tap: take)
                    OutlineButton(words: t("onboarding:photo.chooseLibrary"), tag: "onboarding-photo-library", tap: choose)
                }
                Spacer(size: xl)
                Text(t("onboarding:photo.tip"), style: note, color: text_disabled, italic: true, align: center)
            }
            Column(spacing: md, padding: lg) {
                SkipButton(words: t("onboarding:photo.skip"), tag: "onboarding-photo-skip", tap: skip)
                Card(action: keep, enabled: can_continue, id: "onboarding-photo-continue", radius: radius_lg, background: primary,
                     border: primary, padding_x: 0, padding_y: md, spacing: 0, align: center) {
                    Text(continue_words, style: button, color: on_primary)
                }
            }
        }
    }
}

twinui::screen! {
    /// Step 3 of 4 (AppearanceScreen.kt): what they look like. Height and weight are formatted
    /// as they're typed, by nijii's core.
    pub struct Appearance {
        height: String,
        weight: String,
        hair: String,
        eyes: String,
        marks: String,
    }

    impl Appearance {
        fn back(&mut self) {
            twinui::navigation::back();
        }

        fn format_height(&mut self) {
            self.height = nijii_core::formatters::format_height_input(&self.height);
        }

        fn format_weight(&mut self) {
            self.weight = nijii_core::formatters::format_weight_input(&self.weight);
        }

        fn skip(&mut self) {
            analytics::step(false, "profile_appearance");
            let _ = store().complete_step("profile_appearance");
            twinui::navigation::push(Contact::ROUTE);
        }

        fn save(&mut self) {
            let some = |s: &str| Some(s.trim().to_owned()).filter(|s| !s.is_empty());
            let (height, weight, hair, eyes, marks) =
                (some(&self.height), some(&self.weight), some(&self.hair), some(&self.eyes), some(&self.marks));
            let store = store();
            let _ = store.save_profile(|p| nijii_core::store::ProfileEntity {
                height,
                weight,
                hair_color: hair,
                eye_color: eyes,
                identifying_marks: marks,
                ..p
            });
            let _ = store.complete_step("profile_appearance");
            drop(store);
            analytics::step(true, "profile_appearance");
            twinui::navigation::push(Contact::ROUTE);
        }
    }

    component Labeled(label, value, hint, tag) {
        Column(spacing: sm) {
            Text(label, style: body_bold, color: text)
            SmallInput(value: value, hint: hint, tag: tag)
        }
    }

    view {
        Column(spacing: 0, background: background) {
            Scroll(spacing: 0, padding_x: xl, padding_y: 0, background: background) {
                Spacer(size: 20)
                StepHeader(w1: 8, c1: primary, w2: 8, c2: primary, w3: 24, c3: primary, w4: 8, c4: border)
                Text(t("onboarding:appearance.title"), style: title, color: text)
                Spacer(size: sm)
                Text(t("onboarding:appearance.subtitle"), style: body, color: text_secondary_dim)
                Spacer(size: xxl)
                Column(spacing: 20) {
                    Row(spacing: md) {
                        Column(spacing: sm) {
                            Text(t("onboarding:appearance.heightLabel"), style: body_bold, color: text)
                            TextField(height, placeholder: t("onboarding:appearance.heightPlaceholder"),
                                      id: "onboarding-appearance-height", style: input_small,
                                      background: input_background, border: input_border, radius: radius_lg,
                                      height: 48, padding_x: lg, keyboard: number, on_change: format_height)
                        }
                        Column(spacing: sm) {
                            Text(t("onboarding:appearance.weightLabel"), style: body_bold, color: text)
                            TextField(weight, placeholder: t("onboarding:appearance.weightPlaceholder"),
                                      id: "onboarding-appearance-weight", style: input_small,
                                      background: input_background, border: input_border, radius: radius_lg,
                                      height: 48, padding_x: lg, keyboard: number, on_change: format_weight)
                        }
                    }
                    Row(spacing: md) {
                        Labeled(label: t("onboarding:appearance.hairLabel"), value: hair,
                                hint: t("onboarding:appearance.hairPlaceholder"), tag: "onboarding-appearance-hair")
                        Labeled(label: t("onboarding:appearance.eyeLabel"), value: eyes,
                                hint: t("onboarding:appearance.eyePlaceholder"), tag: "onboarding-appearance-eyes")
                    }
                    Column(spacing: sm) {
                        Text(t("onboarding:appearance.marksLabel"), style: body_bold, color: text)
                        TextField(marks, placeholder: t("onboarding:appearance.marksPlaceholder"),
                                  id: "onboarding-appearance-marks", style: input_small,
                                  background: input_background, border: input_border, radius: radius_lg,
                                  padding_x: lg, lines: 4)
                    }
                }
                Spacer(size: 20)
            }
            Column(spacing: md, padding: lg) {
                SkipButton(words: t("onboarding:appearance.skip"), tag: "onboarding-appearance-skip", tap: skip)
                PrimaryButton(words: t("onboarding:appearance.continue"), tag: "onboarding-appearance-continue", tap: save)
            }
        }
    }
}

twinui::screen! {
    /// Step 4 of 4 (ContactScreen.kt): the first emergency contact, the primary caregiver.
    pub struct Contact {
        name: String,
        phone: String,
        relationship: String,
        error: String,
    }

    impl Contact {
        fn back(&mut self) {
            twinui::navigation::back();
        }

        fn format_phone(&mut self) {
            self.phone = nijii_core::phone::format_phone_input(&self.phone);
            self.error.clear();
        }

        fn complete(&self) -> bool {
            !self.name.trim().is_empty() && !self.phone.trim().is_empty()
        }

        fn incomplete(&self) -> bool {
            !self.complete()
        }

        fn has_error(&self) -> bool {
            !self.error.is_empty()
        }

        fn skip(&mut self) {
            analytics::step(false, "emergency_contact");
            let _ = store().complete_step("emergency_contact");
            twinui::navigation::push(Complete::ROUTE);
        }

        fn save(&mut self) {
            if !self.complete() {
                self.error = crate::tr("onboarding", "contact.required");
                return;
            }
            let contact = nijii_core::store::ContactEntity {
                name: self.name.trim().to_owned(),
                phone: self.phone.trim().to_owned(),
                relationship: Some(self.relationship.trim().to_owned()).filter(|r| !r.is_empty()),
                role: Some("primary_caregiver".into()),
                notify_on_emergency: true,
                share_medical_info: true,
                ..Default::default()
            };
            let store = store();
            let saved = store.add_contact(contact, None).and_then(|_| store.complete_step("emergency_contact"));
            drop(store);
            match saved {
                Ok(()) => {
                    analytics::step(true, "emergency_contact");
                    twinui::navigation::push(Complete::ROUTE);
                }
                Err(e) => {
                    analytics::save_failed("onboarding_contact", "save", &e);
                    self.error = crate::tr("common", "saveFailed");
                }
            }
        }
    }

    view {
        Column(spacing: 0, background: background) {
            Scroll(spacing: 0, padding_x: xl, padding_y: 0, background: background) {
                Spacer(size: 20)
                StepHeader(w1: 8, c1: primary, w2: 8, c2: primary, w3: 8, c3: primary, w4: 24, c4: primary)
                Text(t("onboarding:contact.title"), style: title, color: text)
                Spacer(size: sm)
                Text(t("onboarding:contact.subtitle"), style: body, color: text_secondary)
                Spacer(size: xxl)
                Column(spacing: 20) {
                    Column(spacing: sm) {
                        Text(t("onboarding:contact.nameLabel"), style: body_bold, color: text)
                        TextField(name, placeholder: t("onboarding:contact.namePlaceholder"),
                                  id: "onboarding-contact-name", style: input_small, background: input_background,
                                  border: input_border, radius: radius_lg, height: 48, padding_x: lg,
                                  capitalize: words)
                    }
                    Column(spacing: sm) {
                        Text(t("onboarding:contact.phoneLabel"), style: body_bold, color: text)
                        TextField(phone, placeholder: t("onboarding:contact.phonePlaceholder"),
                                  id: "onboarding-contact-phone", style: input_small, background: input_background,
                                  border: input_border, radius: radius_lg, height: 48, padding_x: lg,
                                  keyboard: phone, on_change: format_phone)
                    }
                    Column(spacing: sm) {
                        Text(t("onboarding:contact.relationshipLabel"), style: body_bold, color: text)
                        TextField(relationship, placeholder: t("onboarding:contact.relationshipPlaceholder"),
                                  id: "onboarding-contact-relationship", style: input_small,
                                  background: input_background, border: input_border, radius: radius_lg, height: 48,
                                  padding_x: lg, capitalize: words)
                    }
                    if has_error {
                        Text(error, style: note, color: error)
                    }
                }
                Spacer(size: xl)
                Card(radius: radius_lg, background: primary_light, border: primary_light, padding: lg, spacing: 0) {
                    Text(t("onboarding:contact.infoBox.title"), style: body_bold, color: text)
                    Spacer(size: sm)
                    Text(t("onboarding:contact.infoBox.body"), style: info, color: text_secondary)
                }
                Spacer(size: 20)
            }
            Column(spacing: md, padding: lg) {
                SkipButton(words: t("onboarding:contact.skip"), tag: "onboarding-contact-skip", tap: skip)
                // Dimmed until both are there, but still tappable: a tap says what's missing.
                Card(action: save, dimmed: incomplete, id: "onboarding-contact-continue", radius: radius_lg,
                     background: primary, border: primary, padding_x: 0, padding_y: md, spacing: 0, align: center) {
                    Text(t("onboarding:contact.continue"), style: button, color: on_primary)
                }
            }
        }
    }
}

twinui::screen! {
    /// The end (CompleteScreen.kt): what to add later, and home.
    pub struct Complete {}

    impl Complete {
        fn go_home(&mut self) {
            analytics::step(true, "complete");
            analytics::event(Event::OnboardingCompleted);
            analytics::screen("home", json!({ "source": "onboarding" }));
            let _ = store().complete_step("complete");
            // No way back into onboarding.
            twinui::navigation::reset(crate::home::Home::ROUTE);
        }
    }

    component NextStep(words) {
        Row(spacing: 0) {
            Divider(color: border, thickness: 3)
            Column(spacing: 0, padding: sm) {
                Text(words, style: body_bold, color: text_secondary)
            }
        }
    }

    view {
        Column(spacing: 0, background: background) {
            Scroll(spacing: 0, padding_x: xl, padding_y: 0, background: background) {
                Spacer(size: 60)
                Column(spacing: 0, align: center) {
                    Card(size: 100, radius: round, background: success, border: success, padding: 0) {
                        Text(t("onboarding:complete.icon"), style: icon_large, color: on_primary)
                    }
                    Spacer(size: xxl)
                    Text(t("onboarding:complete.title"), style: display, color: text, align: center)
                    Spacer(size: lg)
                    Text(t("onboarding:complete.description"), style: body, color: text_secondary, align: center)
                    Spacer(size: xxl)
                }
                Column(spacing: sm) {
                    Text(t("onboarding:complete.addMoreLater"), style: title, color: text)
                    Spacer(size: 0)
                    NextStep(words: t("onboarding:complete.nextSteps.details"))
                    NextStep(words: t("onboarding:complete.nextSteps.deescalation"))
                    NextStep(words: t("onboarding:complete.nextSteps.destinations"))
                    NextStep(words: t("onboarding:complete.nextSteps.contacts"))
                    NextStep(words: t("onboarding:complete.nextSteps.checklist"))
                }
            }
            // xl around, xxl below (xl + 8).
            Column(spacing: 0, padding: xl) {
                Card(action: go_home, id: "onboarding-complete-home", radius: radius_lg, background: primary, border: primary,
                     padding_x: 0, padding_y: lg, spacing: 0, align: center) {
                    Text(t("onboarding:complete.goHome"), style: button, color: on_primary)
                }
                Spacer(size: sm)
            }
        }
    }
}
