//! twinui: write a screen once in Rust (state, actions and layout) and ship it as SwiftUI on
//! iOS and Jetpack Compose on Android, with wgpu canvases wherever the UI wants custom GPU
//! drawing.
//!
//! - [`screen!`] checks the screen at compile time and generates its UniFFI model.
//! - `twinui-gen` writes the matching SwiftUI and Compose.
//! - [`canvas::ShaderCanvas`] is the GPU surface both platforms embed.

pub use twinui_macros::{catalog, components, screen, t};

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
pub mod view;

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

    pub use crate::i18n::{Refresh, arg, refresh_on_language};

    /// What a view expression in a Text (`Text(contacts.len())`) may be: words, a number, or
    /// an Option of one (None shows nothing). Rust formats it, so it reads the same on both
    /// platforms.
    #[diagnostic::on_unimplemented(
        message = "a view can't show `{Self}` as text",
        label = "Text shows a String, &str, char, number, or an Option of one",
        note = "make words of it in the expression: `format!(\"…\", …)`, `.to_string()`, or one of its fields"
    )]
    pub trait ViewText {
        fn view_text(&self) -> String;
    }

    /// The text of a view expression (the macro's Text methods call this).
    pub fn view_text<T: ViewText + ?Sized>(value: &T) -> String {
        value.view_text()
    }

    macro_rules! shown_by_display {
        ($($ty:ty),*) => {$(
            impl ViewText for $ty {
                fn view_text(&self) -> String {
                    ::std::string::ToString::to_string(self)
                }
            }
        )*};
    }
    shown_by_display!(String, str, char, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64);

    impl ViewText for std::borrow::Cow<'_, str> {
        fn view_text(&self) -> String {
            self.to_string()
        }
    }

    impl<T: ViewText + ?Sized> ViewText for &T {
        fn view_text(&self) -> String {
            (**self).view_text()
        }
    }

    impl<T: ViewText> ViewText for Option<T> {
        fn view_text(&self) -> String {
            self.as_ref().map(ViewText::view_text).unwrap_or_default()
        }
    }
}
