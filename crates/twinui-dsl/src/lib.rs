//! The `screen!` language. One parser and checker, shared by the proc macro (which emits the
//! Rust/UniFFI side at compile time) and `twinui-gen` (which emits SwiftUI and Compose), so the
//! three outputs always come from the same checked tree. SwiftUI and Compose print
//! [`lower::Lowered`], made from it, so what they'd each decide is decided once.
//!
//! ```text
//! screen! {
//!     pub struct Notes { draft: String, notes: Vec<String> }
//!     impl Notes { fn add(&mut self) { … } }
//!     view {
//!         Column(gap: 12) {
//!             TextField(draft, placeholder: "New note", on_submit: add)
//!             List(notes) |note| { Text(note) }
//!         }
//!     }
//! }
//! ```

mod ast;
pub mod attributes;
mod check;
mod expr;
pub mod i18n;
pub mod kotlin;
pub mod lower;
pub mod reference;
pub mod rust;
pub mod swift;
pub mod text;
pub mod theme;

use std::path::Path;

use proc_macro2::TokenStream;

pub use check::{Animate, ELEMENTS, Hooks, Screen, ViewRef, inline_components, validate_shader, vocabulary};
pub use kotlin::KotlinOptions;

/// Prepended to every Canvas shader: the uniforms and the full-canvas vertex shader.
pub const SHADER_PRELUDE: &str = include_str!("prelude.wgsl");

/// The body of a `components! { … }`, checked for syntax and the use of its slots (screen!
/// checks each use).
pub fn parse_components(tokens: TokenStream) -> syn::Result<()> {
    let shared = syn::parse2::<ast::SharedComponents>(tokens)?;
    let mut errors = shared.0.iter().flat_map(ast::definition_errors);
    match errors.next() {
        Some(mut first) => {
            errors.for_each(|e| first.combine(e));
            Err(first)
        }
        None => Ok(()),
    }
}

/// What `components! { … }` expands to: nothing for the compiler; for the editor, each
/// component's name where it's declared and the docs of what its body writes (see
/// [`rust::components_editor`]); or its errors.
pub fn expand_components(tokens: TokenStream) -> TokenStream {
    let shared = match syn::parse2::<ast::SharedComponents>(tokens.clone()) {
        Ok(shared) => shared,
        Err(error) => return error.to_compile_error(),
    };
    let mut out = rust::components_editor(&shared.0);
    // The components' tokens, for a `screen!` with errors to check again with their spans
    // (expand_screen); each macro passes the screen on to the next file's `components!`.
    if let Some(first) = shared.0.first() {
        let name = ast::forwarding_macro(&first.name);
        out.extend(quote::quote! {
            #[doc(hidden)]
            #[allow(unused_macros)]
            macro_rules! #name {
                ([] $($screen:tt)*) => { ::twinui::__screen_with_components! { { #tokens } $($screen)* } };
                ([$next:ident $($rest:ident)*] $($screen:tt)*) => { crate::components::$next! { [$($rest)*] { #tokens } $($screen)* } };
            }
            #[doc(hidden)]
            #[allow(unused_imports)]
            pub(crate) use #name;
        });
    }
    if let Err(error) = parse_components(tokens) {
        out.extend(error.to_compile_error());
    }
    out
}

/// What `screen!` expands to: the Rust side of a checked screen; or its errors, with what the
/// editor needs to keep working (see [`rust::editor`]).
pub fn expand_screen(tokens: TokenStream, shader_root: Option<&Path>) -> TokenStream {
    let raw: ast::RawScreen = match syn::parse2(tokens.clone()) {
        Ok(raw) => raw,
        Err(error) => return error.to_compile_error(),
    };
    match check::check_for_editor(raw, shader_root) {
        Ok(screen) => rust::emit(&screen),
        Err((error, partial)) => {
            // The shared components were read from src/components.rs, so their tokens' spans are
            // the whole `screen!` here: a proc macro can't point into another file. Their own
            // `components!` has the tokens with their spans, and a macro that brings them back
            // (screen_with_components!), so a mistake in one is reported at its line.
            let forward = shader_root
                .filter(|root| check::loose_components(root).is_none())
                .and_then(ast::shared_invocations)
                .filter(|firsts| !firsts.is_empty() && ast::shared_components(shader_root.unwrap()).is_ok());
            if let Some(firsts) = forward {
                let first = ast::forwarding_macro(&firsts[0]);
                let rest = firsts[1..].iter().map(ast::forwarding_macro);
                return quote::quote! { crate::components::#first! { [#(#rest)*] #tokens } };
            }
            screen_errors(error, &partial)
        }
    }
}

/// A screen with errors: the editor's part first, as on success (completion compares the two),
/// then the errors.
fn screen_errors(error: syn::Error, partial: &check::Partial) -> TokenStream {
    let mut out = rust::editor(partial);
    out.extend(error.to_compile_error());
    out
}

/// `screen_with_components! { { components } … screen }`: a `screen!` that had errors, checked
/// again with its crate's shared components as their `components!` was given them, so an error in
/// one has its span in src/components.rs. The tokens keep where they were written and resolve
/// as the screen's own.
pub fn expand_screen_with_components(tokens: TokenStream, shader_root: Option<&Path>) -> TokenStream {
    let mut tokens = tokens.into_iter().peekable();
    let mut given = Vec::new();
    while let Some(proc_macro2::TokenTree::Group(group)) = tokens.peek() {
        if group.delimiter() != proc_macro2::Delimiter::Brace {
            break;
        }
        // A `components!` that doesn't parse says so itself; the file's are checked instead.
        if let Ok(shared) = syn::parse2::<ast::SharedComponents>(located(group.stream())) {
            given.extend(shared.0);
        }
        tokens.next();
    }
    let raw: ast::RawScreen = match syn::parse2(tokens.collect()) {
        Ok(raw) => raw,
        Err(error) => return error.to_compile_error(),
    };
    match check::check_with_shared(raw, shader_root, given) {
        Ok(screen) => rust::emit(&screen),
        Err((error, partial)) => screen_errors(error, &partial),
    }
}

/// Tokens a `macro_rules!` passed on: where they were written, resolved at the call site (as
/// the screen's own tokens are), not with the macro's hygiene.
fn located(tokens: TokenStream) -> TokenStream {
    use proc_macro2::{Group, Span, TokenTree};
    tokens
        .into_iter()
        .map(|token| {
            let span = Span::call_site().located_at(token.span());
            match token {
                TokenTree::Group(group) => {
                    let mut inner = Group::new(group.delimiter(), located(group.stream()));
                    inner.set_span(span);
                    TokenTree::Group(inner)
                }
                mut other => {
                    other.set_span(span);
                    other
                }
            }
        })
        .collect()
}

/// Parses and checks a `screen!` body. With `shader_root` (the crate's manifest directory),
/// Canvas shaders are read and validated too, and translation keys against the crate's catalog,
/// which a crate that says `t()` must have.
pub fn parse_screen(tokens: TokenStream, shader_root: Option<&Path>) -> syn::Result<Screen> {
    let raw: ast::RawScreen = syn::parse2(tokens)?;
    check::check(raw, shader_root)
}

