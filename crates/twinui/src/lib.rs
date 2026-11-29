//! twinui: write a screen once in Rust (state, actions and layout) and ship it as SwiftUI on
//! iOS and Jetpack Compose on Android, with wgpu canvases wherever the UI wants custom GPU
//! drawing.
//!
//! - [`screen!`] checks the screen at compile time and generates its UniFFI model.
//! - `twinui-gen` writes the matching SwiftUI and Compose.
//! - [`canvas::ShaderCanvas`] is the GPU surface both platforms embed.

pub use twinui_macros::screen;

uniffi::setup_scaffolding!();

#[cfg(all(feature = "canvas", target_os = "android"))]
mod android;
#[cfg(feature = "canvas")]
pub mod canvas;
#[cfg(target_os = "android")]
#[doc(hidden)]
pub mod jni;
pub mod navigation;

#[doc(hidden)]
pub mod __private {
    pub use std::sync::{Arc, Mutex, OnceLock, PoisonError, TryLockError};
    /// The JNI bindings' runtime, for the scaffolding twinui-cli has the app crate compile, and
    /// what twinui puts in place of two parts of it.
    #[cfg(target_os = "android")]
    pub use uniffi_bindgen_kotlin_jni_runtime as jni_runtime;
    #[cfg(target_os = "android")]
    pub use crate::jni;
}
