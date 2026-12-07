//! The phone's haptics, from Rust: the feedback an app gives with an in-app alert, each the
//! platform's own (iOS's notification feedback, Android's vibrator and view haptics).
//!
//! ```ignore
//! twinui_haptics::play(twinui_haptics::Haptic::Warning);
//! ```

use std::sync::{Arc, PoisonError, RwLock};

uniffi::setup_scaffolding!();

/// What the phone does.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq)]
pub enum Haptic {
    /// A light tap, as a control gives when it's touched: iOS's light impact; Android's view
    /// click haptic (`CONTEXT_CLICK`).
    Tap,
    /// Something needs attention soon: iOS's warning feedback; Android's double click (a short
    /// double buzz before Android 10).
    Warning,
    /// Something failed or is over: iOS's error feedback; Android's reject haptic.
    Error,
    /// Time's up, and it must be felt: iOS's error feedback and the long vibration; Android's
    /// two half-second buzzes.
    Alarm,
}

/// The native side: twinui-haptics' Kotlin and Swift implement it, and install it at startup.
#[uniffi::export(with_foreign)]
pub trait HapticsPlatform: Send + Sync {
    fn play(&self, haptic: Haptic);
}

static PLATFORM: RwLock<Option<Arc<dyn HapticsPlatform>>> = RwLock::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_haptics_platform(platform: Arc<dyn HapticsPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Plays `haptic` (nothing where the phone can't, or the user turned haptics off).
pub fn play(haptic: Haptic) {
    let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
    match platform {
        Some(platform) => platform.play(haptic),
        None => log::warn!("twinui-haptics: no platform installed; not playing {haptic:?}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    #[derive(Default)]
    struct Recorder(Mutex<Vec<Haptic>>);

    impl HapticsPlatform for Recorder {
        fn play(&self, haptic: Haptic) {
            self.0.lock().unwrap().push(haptic);
        }
    }

    #[test]
    fn plays_through_the_platform() {
        play(Haptic::Warning);
        let recorder = Arc::new(Recorder::default());
        install_haptics_platform(recorder.clone());
        play(Haptic::Warning);
        play(Haptic::Alarm);
        play(Haptic::Tap);
        assert_eq!(*recorder.0.lock().unwrap(), [Haptic::Warning, Haptic::Alarm, Haptic::Tap]);
    }
}
