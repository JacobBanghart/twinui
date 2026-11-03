//! `screen!`: checks the screen at compile time (names, types, the Canvas shader) and expands
//! to the state, its UniFFI model object and the canvas objects. The SwiftUI and Compose for
//! the same screen come from `twinui-gen`, which runs the same checker.

use proc_macro::TokenStream;

#[proc_macro]
pub fn screen(input: TokenStream) -> TokenStream {
    let manifest_dir = std::env::var_os("CARGO_MANIFEST_DIR").map(std::path::PathBuf::from);
    twinui_dsl::expand_screen(input.into(), manifest_dir.as_deref()).into()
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

/// `t!("ns:key", name = value, …)`: words in the app's language, as a String. The key and the
/// argument names are checked against the catalog twinui.toml's `[i18n]` names, as a view's
/// `t()` is; `name` alone is `name = name`.
#[proc_macro]
pub fn t(input: TokenStream) -> TokenStream {
    let manifest_dir = std::env::var_os("CARGO_MANIFEST_DIR").map(std::path::PathBuf::from);
    twinui_dsl::i18n::expand_t(input.into(), manifest_dir.as_deref()).into()
}

/// `catalog!()`: the app's catalog (twinui.toml `[i18n]`), compiled in, for
/// `twinui::i18n::install(twinui::catalog!())`.
#[proc_macro]
pub fn catalog(input: TokenStream) -> TokenStream {
    let manifest_dir = std::env::var_os("CARGO_MANIFEST_DIR").map(std::path::PathBuf::from);
    twinui_dsl::i18n::expand_catalog(input.into(), manifest_dir.as_deref()).into()
}
