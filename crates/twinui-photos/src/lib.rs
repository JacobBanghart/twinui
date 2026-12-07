//! A photo from the library or the camera, cropped square, with the platform's own screens:
//! Android's photo picker (or camera) then a square cropper; iOS's UIImagePickerController with
//! its square editing. The JPEG lands in a temporary file whose path comes back to a closure (on
//! the UI thread and outside any action, never before `pick` returns, so it may update a screen);
//! the app moves it where it keeps photos.
//!
//! One picker at a time: a `pick` while one is showing (a double tap, or the library tapped while
//! the camera is up) shows nothing and answers [`Photo::Cancelled`] at once; the picker that's up
//! keeps its answer.
//!
//! ```ignore
//! twinui_photos::pick(Source::Library, |photo| {
//!     if let Photo::Picked { path } = photo { … }
//! });
//! // At most 1024 px a side, whatever the camera takes:
//! twinui_photos::pick_with(Source::Camera, PickOptions { max_side: Some(1024) }, |photo| { … });
//! ```
//!
//! The cropped photo is scaled and written off the UI thread on both platforms.

use std::sync::{Arc, Mutex, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// Where the photo comes from.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq)]
pub enum Source {
    Library,
    Camera,
}

/// How a pick ended.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum Photo {
    /// A square JPEG in a temporary file.
    Picked { path: String },
    Cancelled,
    /// The picker or the cropper failed (or there's no camera).
    Failed,
}

/// How the picked photo is written.
#[derive(uniffi::Record, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PickOptions {
    /// The longest side of the JPEG, in pixels: a larger crop is scaled down to fit, keeping its
    /// shape (a square crop of a 50 MP photo is about 7,000 px a side). None keeps the crop's
    /// own size.
    pub max_side: Option<u32>,
}

/// The native side: twinui-photos' Kotlin and Swift implement it, and install it at startup.
#[uniffi::export(with_foreign)]
pub trait PhotosPlatform: Send + Sync {
    /// Shows the picker; the answer comes back through [`photos_picked`].
    fn pick(&self, source: Source, options: PickOptions);
}

static PLATFORM: RwLock<Option<Arc<dyn PhotosPlatform>>> = RwLock::new(None);
/// The answer of the picker that's showing.
static ANSWER: Mutex<Option<Box<dyn FnOnce(Photo) + Send>>> = Mutex::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_photos_platform(platform: Arc<dyn PhotosPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Shows the library or the camera, then the cropper; `answer` gets how it ended. While a picker
/// is showing (from either source), shows nothing and answers [`Photo::Cancelled`]. The photo is
/// the crop's own size: [`pick_with`] caps it.
pub fn pick(source: Source, answer: impl FnOnce(Photo) + Send + 'static) {
    pick_with(source, PickOptions::default(), answer);
}

/// [`pick`], with the photo written as `options` say.
pub fn pick_with(source: Source, options: PickOptions, answer: impl FnOnce(Photo) + Send + 'static) {
    {
        let mut waiting = ANSWER.lock().unwrap_or_else(PoisonError::into_inner);
        if waiting.is_some() {
            log::warn!("twinui-photos: a picker is showing already; this pick answers Cancelled");
            return twinui::task::on_main(move || answer(Photo::Cancelled));
        }
        *waiting = Some(Box::new(answer));
    }
    let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
    match platform {
        Some(platform) => platform.pick(source, options),
        None => {
            log::warn!("twinui-photos: no platform installed");
            photos_picked(Photo::Failed);
        }
    }
}

/// The native adapter, when the picker (and cropper) are done.
#[uniffi::export]
pub fn photos_picked(photo: Photo) {
    let answer = ANSWER.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(answer) = answer {
        twinui::task::on_main(move || answer(photo));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake;
    impl PhotosPlatform for Fake {
        fn pick(&self, source: Source, _: PickOptions) {
            let path = if source == Source::Camera { "/tmp/camera.jpg" } else { "/tmp/library.jpg" };
            photos_picked(Photo::Picked { path: path.into() });
        }
    }

    /// The platform is global: one test at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    /// The fake answers at once, inside the call, as no device does: the answer still waits for
    /// the action that asked to end, and comes on the UI thread (`settle` runs its queue here).
    #[test]
    fn answers_wait_for_the_action_to_end() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_photos_platform(Arc::new(Fake));
        let got = Arc::new(Mutex::new(None));
        let seen = got.clone();
        pick(Source::Library, move |p| *seen.lock().unwrap() = Some((p, std::thread::current().id())));
        assert_eq!(*got.lock().unwrap(), None, "the platform answered at once; the answer waits");
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), Some((Photo::Picked { path: "/tmp/library.jpg".into() }, std::thread::current().id())));
    }

    /// Shows the picker and leaves it up, as a person choosing does: the test answers.
    #[derive(Default)]
    struct Showing(Mutex<Vec<Source>>, Mutex<Vec<PickOptions>>);
    impl PhotosPlatform for Showing {
        fn pick(&self, source: Source, options: PickOptions) {
            self.0.lock().unwrap().push(source);
            self.1.lock().unwrap().push(options);
        }
    }

    /// The cap goes to the platform with the pick; a plain pick has none.
    #[test]
    fn the_size_cap_reaches_the_platform() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let showing = Arc::new(Showing::default());
        install_photos_platform(showing.clone());
        pick_with(Source::Camera, PickOptions { max_side: Some(1024) }, |_| {});
        photos_picked(Photo::Cancelled);
        pick(Source::Library, |_| {});
        photos_picked(Photo::Cancelled);
        twinui::task::settle();
        assert_eq!(*showing.1.lock().unwrap(), [PickOptions { max_side: Some(1024) }, PickOptions { max_side: None }]);
    }

    /// The camera tapped while the library is up: no second picker, Cancelled for the camera,
    /// and the library's photo for the first.
    #[test]
    fn a_second_pick_while_one_shows_is_cancelled() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let showing = Arc::new(Showing::default());
        install_photos_platform(showing.clone());
        let got = Arc::new(Mutex::new(Vec::new()));
        let (first, second) = (got.clone(), got.clone());
        pick(Source::Library, move |p| first.lock().unwrap().push(("library", p)));
        pick(Source::Camera, move |p| second.lock().unwrap().push(("camera", p)));
        assert_eq!(*showing.0.lock().unwrap(), [Source::Library], "one picker");
        assert!(got.lock().unwrap().is_empty(), "never before pick returns");
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [("camera", Photo::Cancelled)]);

        let photo = Photo::Picked { path: "/tmp/library.jpg".into() };
        photos_picked(photo.clone());
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [("camera", Photo::Cancelled), ("library", photo)]);

        // Answered: the next pick shows a picker again.
        let third = got.clone();
        pick(Source::Camera, move |p| third.lock().unwrap().push(("camera again", p)));
        assert_eq!(*showing.0.lock().unwrap(), [Source::Library, Source::Camera]);
        photos_picked(Photo::Failed);
        twinui::task::settle();
        assert_eq!(got.lock().unwrap().last(), Some(&("camera again", Photo::Failed)));
    }

    #[test]
    fn no_platform_answers_failed() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        *PLATFORM.write().unwrap() = None;
        let got = Arc::new(Mutex::new(None));
        let seen = got.clone();
        pick(Source::Camera, move |p| *seen.lock().unwrap() = Some(p));
        assert_eq!(*got.lock().unwrap(), None, "never before pick returns");
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), Some(Photo::Failed));
    }
}
