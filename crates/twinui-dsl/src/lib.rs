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
mod text;
pub mod theme;

use std::path::Path;

use proc_macro2::TokenStream;

pub use check::{Animate, Screen, validate_shader};
pub use kotlin::KotlinOptions;

/// Prepended to every Canvas shader: the uniforms and the full-canvas vertex shader.
pub const SHADER_PRELUDE: &str = include_str!("prelude.wgsl");

/// Parses and checks a `screen!` body. With `shader_root` (the crate's manifest directory),
/// Canvas shaders are read and validated too.
pub fn parse_screen(tokens: TokenStream, shader_root: Option<&Path>) -> syn::Result<Screen> {
    let raw: ast::RawScreen = syn::parse2(tokens)?;
    check::check(raw, shader_root)
}

/// What `screen!` expands to: the checked screen's Rust (its UniFFI model and canvases), or its
/// errors. The proc macro and the CLI's JNI bindings (which expand every `screen!` for the
/// generator) both call this.
pub fn expand_screen(tokens: TokenStream, shader_root: Option<&Path>) -> TokenStream {
    match parse_screen(tokens, shader_root) {
        Ok(screen) => with_jni_scaffolding(rust::emit(&screen), &screen, shader_root),
        Err(error) => error.to_compile_error(),
    }
}

/// The variable twinui-cli sets, for the Android build of an app with JNI bindings (`[android]
/// bindings = "jni"`), to the scaffolding it generated: the `Java_…` functions the Kotlin
/// bindings call, which reach the app's items by their `crate::` paths, so they're compiled into
/// the app crate.
pub const JNI_SCAFFOLDING: &str = "TWINUI_JNI_SCAFFOLDING";

/// The app's root screen (twinui.toml's `root`, read from `crate_dir`) includes the JNI
/// scaffolding when the CLI asks for it; once per crate, as there's one root. It always names the
/// variable (`option_env!`), so cargo rebuilds the crate when it's set or unset.
fn with_jni_scaffolding(mut out: TokenStream, screen: &Screen, crate_dir: Option<&Path>) -> TokenStream {
    let Some(dir) = crate_dir else { return out };
    let root = std::fs::read_to_string(dir.join("twinui.toml"))
        .ok()
        .and_then(|text| text.parse::<toml::Table>().ok())
        .and_then(|t| t.get("app")?.get("root")?.as_str().map(str::to_owned));
    if root.as_deref() != Some(screen.name.to_string().as_str()) {
        return out;
    }
    out.extend(quote::quote! {
        const _: ::core::option::Option<&str> = ::core::option_env!(#JNI_SCAFFOLDING);
    });
    if let Some(path) = std::env::var(JNI_SCAFFOLDING).ok().filter(|p| !p.is_empty()) {
        out.extend(quote::quote! { include!(#path); });
    }
    out
}
