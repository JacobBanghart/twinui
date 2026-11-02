//! Onboarding (android/app/.../onboarding/): welcome, the person's name, a photo, appearance,
//! a first contact, done. Each step marks itself complete in the store, as nijii's do.

use nijii_core::Store;

use crate::store;

twinui::screen! {
    /// The first step (WelcomeScreen.kt): what the app does, the theme, Get Started.
    pub struct Welcome {
        theme: String,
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

        // gap: applying the theme app-wide (as in Settings).
        fn choose(&mut self, theme: &str) {
            let _ = store().put_setting(Store::THEME_PREFERENCE, theme);
            self.theme = theme.into();
        }

        fn get_started(&mut self) {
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
            Scroll(spacing: 0, padding: xl, background: background) {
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
                // gap: nijii hides the hint once the content has scrolled (a scroll-position hook).
                Text(t("onboarding:welcome.scrollHint"), style: caption, color: text_disabled, weight: semibold,
                     upper: true, tracking: 1, align: center)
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
            if saved.is_ok() {
                // gap: the photo step and on (item 17, part 3).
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
