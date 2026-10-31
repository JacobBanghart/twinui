//! twinui: write a screen once in Rust (state, actions and layout) and ship it as SwiftUI on
//! iOS and Jetpack Compose on Android, with wgpu canvases wherever the UI wants custom GPU
//! drawing.
//!
//! - [`screen!`] checks the screen at compile time and generates its UniFFI model.
//! - `twinui-gen` writes the matching SwiftUI and Compose.
//! - [`canvas::ShaderCanvas`] is the GPU surface both platforms embed.

pub use twinui_macros::screen;

#[cfg(all(feature = "canvas", target_os = "android"))]
mod android;
#[cfg(feature = "canvas")]
pub mod canvas;

#[doc(hidden)]
pub mod __private {
    pub use std::sync::{Arc, Mutex, PoisonError};
}
