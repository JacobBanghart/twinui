//! The `screen!` language. One parser and checker, shared by the proc macro (which emits the
//! Rust/UniFFI side at compile time) and `twinui-gen` (which emits SwiftUI and Compose), so the
//! three outputs always come from the same checked tree.
//!
//! ```text
//! screen! {
//!     pub struct Notes { draft: String, notes: Vec<String> }
//!     impl Notes { fn add(&mut self) { … } }
//!     view {
//!         Column(spacing: 12) {
//!             TextField(draft, placeholder: "New note", on_submit: add)
//!             List(notes) |note| { Text(note) }
//!         }
//!     }
//! }
//! ```

mod ast;
mod check;
pub mod kotlin;
pub mod rust;
pub mod swift;
pub mod text;
pub mod theme;

use std::path::Path;

use proc_macro2::TokenStream;

pub use check::{Animate, Hooks, Screen, validate_shader};
pub use kotlin::KotlinOptions;

/// Prepended to every Canvas shader: the uniforms and the full-canvas vertex shader.
pub const SHADER_PRELUDE: &str = include_str!("prelude.wgsl");

/// Parses and checks a `screen!` body. With `shader_root` (the crate's manifest directory),
/// Canvas shaders are read and validated too.
/// The body of a `components! { … }`, checked for syntax (screen! checks each use).
pub fn parse_components(tokens: TokenStream) -> syn::Result<()> {
    syn::parse2::<ast::SharedComponents>(tokens).map(|_| ())
}

pub fn parse_screen(tokens: TokenStream, shader_root: Option<&Path>) -> syn::Result<Screen> {
    let raw: ast::RawScreen = syn::parse2(tokens)?;
    check::check(raw, shader_root)
}
