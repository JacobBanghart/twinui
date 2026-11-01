//! `screen!`: checks the screen at compile time (names, types, the Canvas shader) and expands
//! to the state, its UniFFI model object and the canvas objects. The SwiftUI and Compose for
//! the same screen come from `twinui-gen`, which runs the same checker.

use proc_macro::TokenStream;

#[proc_macro]
pub fn screen(input: TokenStream) -> TokenStream {
    let manifest_dir = std::env::var_os("CARGO_MANIFEST_DIR").map(std::path::PathBuf::from);
    match twinui_dsl::parse_screen(input.into(), manifest_dir.as_deref()) {
        Ok(screen) => twinui_dsl::rust::emit(&screen).into(),
        Err(error) => error.to_compile_error().into(),
    }
}

/// `components! { component Name(param, …) { … } … }` in a crate's `src/components.rs`: pieces of
/// view every `screen!` in the crate can use. `screen!` and the CLI read the file; here it's only
/// checked for syntax and expands to nothing.
#[proc_macro]
pub fn components(input: TokenStream) -> TokenStream {
    match twinui_dsl::parse_components(input.into()) {
        Ok(_) => TokenStream::new(),
        Err(error) => error.to_compile_error().into(),
    }
}
