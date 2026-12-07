//! twinui: write a screen once in Rust (state, actions and layout) and ship it as SwiftUI on
//! iOS and Jetpack Compose on Android, with wgpu canvases wherever the UI wants custom GPU
//! drawing.
//!
//! - [`screen!`] checks the screen at compile time and generates its UniFFI model.
//! - `twinui-gen` writes the matching SwiftUI and Compose.
//! - [`canvas::ShaderCanvas`] is the GPU surface both platforms embed.

pub use twinui_macros::{catalog, components, screen, t};
#[doc(hidden)]
pub use twinui_macros::__screen_with_components;

pub use date::{Date, Time};

uniffi::setup_scaffolding!();

#[cfg(all(feature = "canvas", target_os = "android"))]
mod android;
#[cfg(target_os = "ios")]
mod ios_log;
pub mod appearance;
#[cfg(feature = "canvas")]
pub mod canvas;
pub mod clipboard;
mod date;
pub mod dialog;
#[cfg(target_os = "android")]
#[doc(hidden)]
pub mod jni;
pub mod i18n;
pub mod list;
pub mod navigation;
mod panics;
pub mod platform;
pub mod saved;
pub mod task;
pub mod view;

#[doc(hidden)]
pub mod __private {
    pub use std::sync::{Arc, Mutex, OnceLock, PoisonError};
    /// The JNI bindings' runtime, for the scaffolding twinui-cli has the app crate compile, and
    /// what twinui puts in place of two parts of it.
    #[cfg(target_os = "android")]
    pub use uniffi_bindgen_kotlin_jni_runtime as jni_runtime;
    #[cfg(target_os = "android")]
    pub use crate::jni;
    use std::cell::RefCell;

    pub use crate::panics::{Running, Site, first_panic, install as install_panic_hook, poisoned, running};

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
    /// platforms. Implemented through [`Shown`] by one blanket impl, so a type that isn't one
    /// gets this message alone, without a list of the types that are.
    #[diagnostic::on_unimplemented(
        message = "a view can't show `{Self}` as text",
        label = "Text shows a String, &str, char, number, or an Option of one",
        note = "make words of it in the expression: `format!(\"…\", …)`, `.to_string()`, or one of its fields"
    )]
    pub trait ViewText {
        fn view_text(&self) -> String;
    }

    #[diagnostic::do_not_recommend]
    impl<T: Shown + ?Sized> ViewText for T {
        fn view_text(&self) -> String {
            self.shown()
        }
    }

    /// The types [`ViewText`] shows.
    pub trait Shown {
        fn shown(&self) -> String;
    }

    macro_rules! shown_by_display {
        ($($ty:ty),*) => {$(
            impl Shown for $ty {
                fn shown(&self) -> String {
                    ::std::string::ToString::to_string(self)
                }
            }
        )*};
    }
    shown_by_display!(String, str, char, crate::Date, crate::Time, i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64);

    impl Shown for std::borrow::Cow<'_, str> {
        fn shown(&self) -> String {
            self.to_string()
        }
    }

    impl<T: Shown + ?Sized> Shown for &T {
        fn shown(&self) -> String {
            (**self).shown()
        }
    }

    impl<T: Shown> Shown for Option<T> {
        fn shown(&self) -> String {
            self.as_ref().map(Shown::shown).unwrap_or_default()
        }
    }

    /// What a view expression in a number attribute (`progress:`, `size:`) may be. Rust's
    /// integer literals are i32, so `if wide { 2 } else { 1 }` is one too.
    #[diagnostic::on_unimplemented(
        message = "a view can't use `{Self}` as a number",
        label = "this attribute takes a number: f64, f32, or an integer up to 32 bits",
        note = "convert it in the expression: `count as f64`"
    )]
    pub trait ViewNumber {
        fn view_number(&self) -> f64;
    }

    #[diagnostic::do_not_recommend]
    impl<T: Number + ?Sized> ViewNumber for T {
        fn view_number(&self) -> f64 {
            self.number()
        }
    }

    /// The types [`ViewNumber`] takes.
    pub trait Number {
        fn number(&self) -> f64;
    }

    macro_rules! number_as_f64 {
        ($($ty:ty),*) => {$(
            impl Number for $ty {
                fn number(&self) -> f64 {
                    f64::from(*self)
                }
            }
        )*};
    }
    number_as_f64!(i8, i16, i32, u8, u16, u32, f32, f64);

    impl<T: Number + ?Sized> Number for &T {
        fn number(&self) -> f64 {
            (**self).number()
        }
    }
}
