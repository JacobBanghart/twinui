//! The JNI side of a canvas on Android: Kotlin hands over its `Surface`, Rust gets the
//! `ANativeWindow` wgpu draws into.

use std::ffi::c_void;
use std::ptr::NonNull;

#[link(name = "android")]
unsafe extern "C" {
    fn ANativeWindow_fromSurface(env: *mut c_void, surface: *mut c_void) -> *mut c_void;
    fn ANativeWindow_release(window: *mut c_void);
}

/// `dev.twinui.runtime.TwinNative.windowFromSurface(Surface): Long`. The reference it returns
/// belongs to whoever the caller hands it to: `attach_android`.
///
/// # Safety
/// Called by the JVM with a valid `JNIEnv` and a `android.view.Surface` reference.
#[unsafe(no_mangle)]
pub unsafe extern "system" fn Java_dev_twinui_runtime_TwinNative_windowFromSurface(
    env: *mut c_void,
    _class: *mut c_void,
    surface: *mut c_void,
) -> i64 {
    init_logging();
    // SAFETY: the JVM passes a valid env and Surface.
    unsafe { ANativeWindow_fromSurface(env, surface) as i64 }
}

pub fn init_logging() {
    android_logger::init_once(android_logger::Config::default().with_tag("twinui").with_max_level(log::LevelFilter::Info));
}

/// One reference to an `ANativeWindow`, released on drop.
pub struct OwnedWindow(NonNull<c_void>);

// SAFETY: ANativeWindow is reference counted and thread safe.
unsafe impl Send for OwnedWindow {}
unsafe impl Sync for OwnedWindow {}

impl OwnedWindow {
    /// # Safety
    /// `window` is an `ANativeWindow*` reference the caller gives up.
    pub unsafe fn adopt(window: u64) -> Option<Self> {
        NonNull::new(window as *mut c_void).map(OwnedWindow)
    }

    pub fn as_ptr(&self) -> NonNull<c_void> {
        self.0
    }
}

impl Drop for OwnedWindow {
    fn drop(&mut self) {
        // SAFETY: we own this reference.
        unsafe { ANativeWindow_release(self.0.as_ptr()) }
    }
}
