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
pub mod list;
pub mod navigation;
pub mod platform;
pub mod task;

#[doc(hidden)]
pub mod __private {
    pub use std::sync::{Arc, Mutex, OnceLock, PoisonError};
    use std::cell::RefCell;

    thread_local! {
        /// The models this thread is changing (an action or update running), innermost last.
        static WRITING: RefCell<Vec<usize>> = const { RefCell::new(Vec::new()) };
    }

    /// While it lives, this thread is changing `model`'s state.
    pub struct Writing(());

    impl Drop for Writing {
        fn drop(&mut self) {
            WRITING.with(|w| w.borrow_mut().pop());
        }
    }

    pub fn writing(model: usize) -> Writing {
        WRITING.with(|w| w.borrow_mut().push(model));
        Writing(())
    }

    /// Whether this thread is inside one of `model`'s actions (or updates): an update would
    /// wait for a lock it holds itself. Another thread's action only makes it wait its turn.
    pub fn is_writing(model: usize) -> bool {
        WRITING.with(|w| w.borrow().contains(&model))
    }

    /// Whether this thread is inside any screen's action.
    pub fn in_action() -> bool {
        WRITING.with(|w| !w.borrow().is_empty())
    }
}
