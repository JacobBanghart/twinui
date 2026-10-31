// SKETCH, not compiled: nijii's Home screen (rust-port android HomeScreen.kt / ios HomeView.swift)
// as one twinui screen!. It uses DSL features twinui doesn't have yet: design-token styles,
// reusable components, navigation, images, an appear hook and a ticking timer. Written to size
// what a shared definition costs against the two native versions, with the same behaviour:
// same strings, analytics, test IDs, accessibility grouping and F-16 countdown rule.

twinui::screen! {
    pub struct Home {
        profile: Option<Profile>,
        contact_count: u32,
        emergency: Option<ActiveEmergency>,
        seconds_left: i32,
    }

    impl Home {
        /// Every time Home is shown (useFocusEffect).
        fn appeared(&mut self, app: &App) {
            app.analytics.screen("home");
            self.profile = app.store.profile().ok().flatten();
            self.contact_count = app.store.contacts().map_or(0, |c| c.len() as u32);
            self.emergency = app.store.active_emergency().ok().flatten();
            self.tick(app);
        }

        /// Re-derived from the start time every tick; counting ticks drifts in the background (F-16).
        fn tick(&mut self, app: &App) {
            if let Some(emergency) = &self.emergency {
                self.seconds_left = seconds_remaining(emergency.started_at_ms(), app.clock.now_ms());
            }
        }

        fn has_profile(&self) -> bool {
            self.profile.as_ref().is_some_and(|p| !p.name.is_empty())
        }

        fn title(&self, t: &Translate) -> String {
            if self.has_profile() { self.profile.as_ref().unwrap().name.clone() } else { t.get("appTitle") }
        }

        fn expired(&self) -> bool {
            self.emergency.is_some() && self.seconds_left == 0
        }

        fn button_title(&self, t: &Translate, app: &App) -> String {
            match (&self.emergency, self.expired()) {
                (None, _) => t.get("emergencyButton.startTitle"),
                (Some(_), true) => t.with("emergencyButton.timerExpiredTitle", [("emergencyNumber", app.emergency_number())]),
                (Some(_), false) => t.get("emergencyButton.activeTitle"),
            }
        }

        fn button_subtitle(&self, t: &Translate) -> String {
            match (&self.emergency, self.expired()) {
                (None, _) => t.get("emergencyButton.startSubtitle"),
                (Some(_), true) => t.get("emergencyButton.timerExpiredSubtitle"),
                (Some(e), false) => t.with("emergencyButton.remaining", [
                    ("time", format_countdown(self.seconds_left)),
                    ("checked", e.checked_steps.len().to_string()),
                    ("total", STEP_COUNT.to_string()),
                ]),
            }
        }

        /// How much of the search window has passed: the red sweep across the button.
        fn sweep(&self) -> f32 {
            if self.emergency.is_none() || self.expired() { return 0.0 }
            (SEARCH_WINDOW_SECONDS - self.seconds_left) as f32 / SEARCH_WINDOW_SECONDS as f32
        }

        fn contacts_subtitle(&self, t: &Translate) -> String {
            if self.contact_count == 0 { t.get("quickActions.contactsNone") }
            else { t.with("quickActions.contactsSaved", [("count", self.contact_count.to_string())]) }
        }

        fn info_items(&self) -> Vec<(String, String)> {
            let Some(p) = &self.profile else { return vec![] };
            [
                ("emergencyInfo.healthNotes", &p.medical_conditions),
                ("emergencyInfo.medications", &p.medications),
                ("emergencyInfo.cognitiveStatus", &p.cognitive_status),
                ("emergencyInfo.deescalation", &p.deescalation_techniques),
            ]
            .into_iter()
            .filter_map(|(label, value)| value.clone().filter(|v| !v.is_empty()).map(|v| (label.to_owned(), v)))
            .collect()
        }

        fn open(&mut self, app: &App, route: Route) {
            app.analytics.track(AnalyticsEvent::ScreenViewed, [("screen", route.name()), ("source", "home")]);
            app.navigate(route);
        }

        fn open_places(&mut self, app: &App) {
            app.analytics.track(AnalyticsEvent::DestinationAddTapped, [("source", "home")]);
            app.navigate(Route::Destinations);
        }
    }

    view(on_appear: appeared, every_second: tick) {
        Scroll(padding: [lg, lg, lg, xxl], background: background) {
            Row(padding: [xs, 0, xl, 0]) {
                Column(spacing: xxs, grow: 1) {
                    if has_profile {
                        Text(t("caringFor"), upper, style: caption.weight(600).spacing(0.8), color: text_secondary)
                    }
                    Text(title, style: headline, lines: 1)
                }
                Pressable(action: open(Route::Profile), id: "home-profile", padding: [0, 0, 0, md]) {
                    Avatar(photo: profile.photo_uri, size: 56, badge: "pencil", id: "home-photo")
                }
            }
            EmergencyButton(title: button_title, subtitle: button_subtitle, active: emergency.is_some(),
                            sweep: sweep, id: "home-start-emergency", action: open(Route::Emergency))
            Row(spacing: md, padding: [0, 0, lg, 0]) {
                QuickAction(emoji: "📞", title: t("quickActions.contacts"), subtitle: contacts_subtitle,
                            id: "home-contacts", action: open(Route::Contacts))
                QuickAction(emoji: "📍", title: t("quickActions.places"), subtitle: t("quickActions.placesSubtitle"),
                            id: "home-places", action: open_places)
            }
            if has_profile {
                InfoCard(items: info_items, id: "home-readout", action: open(Route::Readout))
            }
            Card(id: "home-settings", action: open(Route::Settings), padding: [0, 0, sm, 0]) {
                Row(spacing: sm) {
                    Icon("gearshape", 18, color: text_secondary)
                    Text(t("settingsLink"), grow: 1)
                    Icon("chevron.right", 16, color: text_secondary)
                }
            }
        }
    }
}

// Components used only by Home. Shared ones (Card, Avatar, Pressable) live in the app's
// component file, like ui/Cards.kt and UI/Cards.swift today.

twinui::component! {
    QuickAction(emoji: String, title: String, subtitle: String, id: String, action: Action) {
        Card(id: id, action: action, grow: 1, min_height: 110, align: center, spacing: xs) {
            Text(emoji, size: 22, line_height: 24, circle: [44, primary_light], padding: [0, 0, xs, 0])
            Text(title, style: body_bold)
            Text(subtitle, style: caption, color: text_secondary)
        }
    }
}

twinui::component! {
    EmergencyButton(title: String, subtitle: String, active: bool, sweep: f32, id: String, action: Action) {
        // One accessible element read as its texts, like RN's touchable (Maestro matches it).
        Pressable(action: action, id: id, a11y: [title, subtitle], radius: xl, shadow: md, padding: [0, 0, lg, 0],
                  background: if active { "#B91C1C" } else { "#EF4444" }, fill: ["#EF4444", sweep]) {
            Row(padding: [lg, xl]) {
                Row(spacing: md, grow: 1) {
                    Icon("exclamationmark.triangle.fill", 28, color: on_primary, circle: [44, "#FFFFFF33"])
                    Column(grow: 1) {
                        Text(title, style: body_bold, color: on_primary, padding: [0, 0, 2, 0])
                        Text(subtitle, style: caption, color: "#FFFFFFCC")
                    }
                }
                Icon("chevron.right", 20, color: "#FFFFFFB3")
            }
        }
    }
}

twinui::component! {
    InfoCard(items: Vec<(String, String)>, id: String, action: Action) {
        Card(id: id, action: action, padding: [0, 0, lg, 0]) {
            Row {
                Text(t("emergencyInfo.title"), style: body_bold, grow: 1)
                Row(spacing: xxs, radius: md, background: primary_light, padding: [xs, sm]) {
                    Text(t("emergencyInfo.script911"), style: caption.weight(600), color: tint)
                    Icon("chevron.right", 14, color: tint)
                }
            }
            if !items.is_empty() {
                Divider(padding: [md, 0, 0, 0])
                Column(spacing: md, padding: [md, 0, 0, 0]) {
                    for (label, value) in items {
                        Column {
                            Text(t(label), upper, style: small.weight(700).spacing(0.6), color: text_secondary, padding: [0, 0, xxs, 0])
                            Text(value, style: body, lines: 2)
                        }
                    }
                }
            }
        }
    }
}
