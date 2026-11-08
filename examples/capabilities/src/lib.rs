//! The capabilities example: the phone's address book, photo library and camera, haptics and
//! analytics, from Rust, one button each, with what each answered. It's here so that
//! `scripts/verify` compiles every capability's adapters (one no example installs is compiled by
//! nothing), and so flows/ can drive the real ones on a phone.

use twinui_contacts::Pick;
use twinui_photos::{Photo, Source};

uniffi::setup_scaffolding!();

/// At launch (twinui.toml `start`): PostHog without a project key, as a build without one is. It
/// stays off, and every event is dropped in Rust before it reaches the SDK.
#[uniffi::export]
pub fn start() {
    twinui_posthog::setup(twinui_posthog::Config::default());
}

twinui::screen! {
    /// One row per capability: a button, and what it last answered.
    pub struct Capabilities {
        /// Each answer to the last contact button, in the order they came.
        contact: Vec<String>,
        /// The picked photo's file.
        photo: String,
        /// How the last photo pick ended.
        photo_status: String,
        haptic: String,
        analytics: String,
    }

    impl Capabilities {
        fn pick_contact(&mut self) {
            self.contact.clear();
            twinui_contacts::pick(|pick| {
                let answer = match pick {
                    Pick::Picked { name, phone } => format!("{name}, {phone}"),
                    Pick::Denied => "Not allowed to read contacts".into(),
                    Pick::Cancelled => "Cancelled".into(),
                    Pick::Failed => "Couldn't read the contact".into(),
                };
                CapabilitiesModel::shared().update(|s| s.contact.push(answer));
            });
        }

        /// Two picks in one action, as a double tap makes: one picker shows, the second pick is
        /// answered Cancelled at once, and the first gets the person (twinui-contacts' rule).
        fn pick_contact_twice(&mut self) {
            self.pick_contact();
            self.pick_contact();
        }

        fn contact_answers(&self) -> String {
            if self.contact.is_empty() { "No contact yet".into() } else { self.contact.join(" · ") }
        }

        fn choose_photo(&mut self) {
            Self::pick_photo(Source::Library);
        }

        fn take_photo(&mut self) {
            Self::pick_photo(Source::Camera);
        }

        fn pick_photo(source: Source) {
            twinui_photos::pick(source, |photo| {
                CapabilitiesModel::shared().update(|s| match photo {
                    Photo::Picked { path } => {
                        let kb = std::fs::metadata(&path).map_or(0, |m| m.len() / 1024);
                        s.photo_status = format!("Picked a square photo, {kb} KB");
                        s.photo = path;
                    }
                    Photo::Cancelled => s.photo_status = "Cancelled".into(),
                    Photo::Failed => s.photo_status = "The picker failed".into(),
                });
            });
        }

        fn has_photo(&self) -> bool {
            !self.photo.is_empty()
        }

        fn buzz(&mut self) {
            twinui_haptics::play(twinui_haptics::Haptic::Warning);
            self.haptic = "Played a warning".into();
        }

        /// With no key (`start`), this sends nothing.
        fn track(&mut self) {
            twinui_posthog::capture("example_tapped", &serde_json::Map::new());
            self.analytics = "Sent nothing: no PostHog key".into();
        }
    }

    view {
        Column(gap: 12, padding: 16) {
            Text("Capabilities", style: title)
            Row(gap: 8) {
                Button("Pick a contact", action: pick_contact, id: "caps-pick-contact")
                Button("Pick twice", action: pick_contact_twice, style: plain, id: "caps-pick-twice")
            }
            Text(contact_answers, id: "caps-contact")
            Row(gap: 8) {
                Button("Choose a photo", action: choose_photo, id: "caps-choose-photo")
                Button("Take a photo", action: take_photo, style: plain, id: "caps-take-photo")
            }
            Text(photo_status, id: "caps-photo-status")
            if has_photo {
                Photo(photo, label: "The picked photo", size: 96, shape: rounded, id: "caps-photo")
            }
            Button("Buzz", action: buzz, id: "caps-buzz")
            Text(haptic, id: "caps-haptic")
            Button("Send an event", action: track, id: "caps-track")
            Text(analytics, id: "caps-analytics")
            Spacer()
        }
    }
}
