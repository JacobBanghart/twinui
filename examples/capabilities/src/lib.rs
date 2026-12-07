//! The capabilities example: the phone's address book, photo library and camera, haptics and
//! analytics, from Rust, one button each, with what each answered. It's here so that
//! `scripts/verify` compiles every capability's adapters (one no example installs is compiled by
//! nothing), and so flows/ can drive the real ones on a phone.

use twinui_contacts::Pick;
use twinui_photos::{Photo, PickOptions, Source};

/// The longest side of a picked photo: the seeded 640 x 480 photo's square crop is 480 px, so the
/// flow sees the cap at work.
pub const PHOTO_MAX_SIDE: u32 = 256;

/// A JPEG's width and height, from its first frame header.
pub fn jpeg_size(bytes: &[u8]) -> Option<(u32, u32)> {
    let mut at = 2;
    while at + 9 <= bytes.len() {
        let (marker, length) = (bytes[at + 1], u16::from_be_bytes([bytes[at + 2], bytes[at + 3]]) as usize);
        if matches!(marker, 0xC0..=0xC3) {
            let height = u16::from_be_bytes([bytes[at + 5], bytes[at + 6]]);
            let width = u16::from_be_bytes([bytes[at + 7], bytes[at + 8]]);
            return Some((width.into(), height.into()));
        }
        at += 2 + length;
    }
    None
}

uniffi::setup_scaffolding!();

/// At launch (twinui.toml `start`): PostHog without a project key, as a build without one is. It
/// stays off, and every event is dropped in Rust before it reaches the SDK.
#[uniffi::export]
pub fn start() {
    twinui_posthog::setup(twinui_posthog::Config::default());
    // A pick answered after Android ended the app while the picker or the cropper was up.
    twinui_photos::on_pick_after_restart(photo_answered);
}

/// How a photo pick ended, on the screen: its own pick's answer, or one after a restart.
fn photo_answered(photo: Photo) {
    CapabilitiesModel::shared().update(|s| match photo {
        Photo::Picked { path } => {
            let bytes = std::fs::read(&path).unwrap_or_default();
            let (width, height) = jpeg_size(&bytes).unwrap_or((0, 0));
            s.photo_status = format!("Picked a square photo, {width} x {height} px, {} KB", bytes.len() / 1024);
            s.photo = path;
        }
        Photo::Cancelled => s.photo_status = "Cancelled".into(),
        Photo::Failed => s.photo_status = "The picker failed".into(),
    });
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
            twinui_photos::pick_with(source, PickOptions { max_side: Some(PHOTO_MAX_SIDE) }, photo_answered);
        }

        /// What the OS says is installed: twinui.toml's version and build, as built.
        fn version_line(&self) -> String {
            format!("Version {} ({})", twinui::platform::app_version(), twinui::platform::app_build())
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
            Text(version_line, style: caption, id: "caps-version")
            Spacer()
        }
    }
}
