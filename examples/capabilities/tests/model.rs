//! The capabilities screen with fakes standing in for the native adapters: what the app asks the
//! phone to do, and what the screen shows with each answer.

use std::sync::{Arc, Mutex, PoisonError};

use capabilities::CapabilitiesModel;
use twinui_contacts::{ContactsPlatform, Pick};
use twinui_haptics::{Haptic, HapticsPlatform};
use twinui_photos::{Photo, PhotosPlatform, Source};
use twinui_posthog::{Config, PostHogPlatform};

/// A phone whose pickers stay up until the test answers, as a person choosing does.
#[derive(Default)]
struct Phone {
    contact_pickers: Mutex<u32>,
    photo_pickers: Mutex<Vec<Source>>,
    photo_options: Mutex<Vec<twinui_photos::PickOptions>>,
    haptics: Mutex<Vec<Haptic>>,
    analytics: Mutex<Vec<String>>,
}

impl ContactsPlatform for Phone {
    fn pick(&self) {
        *self.contact_pickers.lock().unwrap() += 1;
    }
    fn pick_phone(&self) {
        unreachable!("this example picks contacts")
    }
    fn permission(&self) -> twinui_contacts::ContactsPermission {
        twinui_contacts::ContactsPermission::Granted
    }
    fn request_permission(&self) {}
    fn find(&self, id: u64, _name: String) {
        twinui_contacts::contacts_found(id, Vec::new(), None);
    }
}

impl PhotosPlatform for Phone {
    fn pick(&self, source: Source, options: twinui_photos::PickOptions) {
        self.photo_pickers.lock().unwrap().push(source);
        self.photo_options.lock().unwrap().push(options);
    }
}

impl HapticsPlatform for Phone {
    fn play(&self, haptic: Haptic) {
        self.haptics.lock().unwrap().push(haptic);
    }
}

impl PostHogPlatform for Phone {
    fn setup(&self, config: Config) {
        self.analytics.lock().unwrap().push(format!("setup {}", config.key));
    }
    fn capture(&self, event: String, _: String) {
        self.analytics.lock().unwrap().push(event);
    }
    fn screen(&self, name: String, _: String) {
        self.analytics.lock().unwrap().push(name);
    }
    fn identify(&self, id: String) {
        self.analytics.lock().unwrap().push(id);
    }
    fn flush(&self) {
        self.analytics.lock().unwrap().push("flush".into());
    }
    fn reset(&self) {
        self.analytics.lock().unwrap().push("reset".into());
    }
}

/// The installed platforms and the UI thread's queue are the process's: one test at a time.
static SERIAL: Mutex<()> = Mutex::new(());

fn phone() -> Arc<Phone> {
    let phone = Arc::new(Phone::default());
    twinui_contacts::install_contacts_platform(phone.clone());
    twinui_photos::install_photos_platform(phone.clone());
    twinui_haptics::install_haptics_platform(phone.clone());
    twinui_posthog::install_posthog_platform(phone.clone());
    phone
}

#[test]
fn a_picked_contact_shows() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let phone = phone();
    let model = CapabilitiesModel::shared();
    model.pick_contact();
    assert_eq!(*phone.contact_pickers.lock().unwrap(), 1);
    // A pick starts from nothing, whatever an earlier test left: the model is the process's.
    assert_eq!(model.contact_answers(), "No contact yet");
    // The adapter answers from wherever the picker told it.
    std::thread::spawn(|| twinui_contacts::contacts_picked(Pick::Picked { name: "Ada Lovelace".into(), phone: "+15550100100".into() }))
        .join()
        .unwrap();
    twinui::task::settle();
    assert_eq!(model.contact_answers(), "Ada Lovelace, +15550100100");
}

/// The "Pick twice" button: one picker, the second pick answered Cancelled at once, the person
/// to the first.
#[test]
fn two_picks_show_one_picker() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let phone = phone();
    let model = CapabilitiesModel::shared();
    model.pick_contact_twice();
    assert_eq!(*phone.contact_pickers.lock().unwrap(), 1);
    twinui::task::settle();
    assert_eq!(model.contact_answers(), "Cancelled");
    twinui_contacts::contacts_picked(Pick::Picked { name: "Ada Lovelace".into(), phone: "+15550100100".into() });
    twinui::task::settle();
    assert_eq!(model.contact_answers(), "Cancelled · Ada Lovelace, +15550100100");
}

#[test]
fn a_picked_photo_shows() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let phone = phone();
    let model = CapabilitiesModel::shared();
    let file = std::env::temp_dir().join("capabilities-model-photo.jpg");
    // The seeded photo the flows pick, 640 x 480: the platform scales; the fake doesn't.
    std::fs::copy(concat!(env!("CARGO_MANIFEST_DIR"), "/flows/media/photo.jpg"), &file).unwrap();
    let kb = std::fs::metadata(&file).unwrap().len() / 1024;

    model.take_photo();
    twinui_photos::photos_picked(Photo::Cancelled);
    twinui::task::settle();
    assert_eq!(model.photo_status(), "Cancelled");
    assert!(!model.has_photo());

    model.choose_photo();
    twinui_photos::photos_picked(Photo::Picked { path: file.to_string_lossy().into_owned() });
    twinui::task::settle();
    assert_eq!(*phone.photo_pickers.lock().unwrap(), [Source::Camera, Source::Library]);
    assert_eq!(model.photo_status(), format!("Picked a square photo, 640 x 480 px, {kb} KB"));
    let capped = twinui_photos::PickOptions { max_side: Some(capabilities::PHOTO_MAX_SIDE) };
    assert_eq!(*phone.photo_options.lock().unwrap(), [capped, capped], "both sources capped");
    assert!(model.has_photo());
    assert_eq!(model.photo(), file.to_string_lossy());
    std::fs::remove_file(file).unwrap();
}

/// Haptics reach the phone; analytics without a key reach nothing, not even the SDK's setup.
#[test]
fn a_buzz_plays_and_analytics_without_a_key_sends_nothing() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let phone = phone();
    let model = CapabilitiesModel::shared();
    capabilities::start();
    model.buzz();
    model.track();
    assert_eq!(*phone.haptics.lock().unwrap(), [Haptic::Warning]);
    assert_eq!(model.haptic(), "Played a warning");
    assert!(phone.analytics.lock().unwrap().is_empty(), "{:?}", phone.analytics.lock().unwrap());
    assert_eq!(model.analytics(), "Sent nothing: no PostHog key");
}
