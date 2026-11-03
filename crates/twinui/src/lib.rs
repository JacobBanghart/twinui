//! twinui: write a screen once in Rust (state, actions and layout) and ship it as SwiftUI on
//! iOS and Jetpack Compose on Android, with wgpu canvases wherever the UI wants custom GPU
//! drawing.
//!
//! - [`screen!`] checks the screen at compile time and generates its UniFFI model.
//! - `twinui-gen` writes the matching SwiftUI and Compose.
//! - [`canvas::ShaderCanvas`] is the GPU surface both platforms embed.

pub use twinui_macros::{components, screen};

uniffi::setup_scaffolding!();

#[cfg(all(feature = "canvas", target_os = "android"))]
mod android;
pub mod appearance;
#[cfg(feature = "canvas")]
pub mod canvas;
pub mod clipboard;
pub mod dialog;
pub mod i18n;
pub mod navigation;
pub mod platform;
pub mod view;

#[doc(hidden)]
pub mod __private {
    pub use std::sync::{Arc, Mutex, OnceLock, PoisonError, TryLockError};
}
