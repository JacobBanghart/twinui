//! What `screen!` gives the editor: a use of each name the view writes, spanned there, under
//! `cfg(rust_analyzer)`; and with errors, the screen's own Rust as well.

use quote::quote;

fn expanded(tokens: proc_macro2::TokenStream) -> String {
    twinui_dsl::expand_screen(tokens, None).to_string()
}

#[test]
fn the_views_names_are_used_for_the_editor() {
    let out = expanded(quote! {
        struct S { draft: String }
        impl S { fn add(&mut self) {} }
        view { Column(spacing: 4) { TextField(draft) Button("Add", action: add) } }
    });
    assert!(out.starts_with("# [cfg (rust_analyzer)]"), "the editor's part comes first: {out}");
    for used in ["let _ = & state . draft ;", "let _ = S :: add ;", "let _ = :: twinui :: view :: Column ;", "let _ = :: twinui :: view :: Column :: spacing ;"] {
        assert!(out.contains(used), "{used} in {out}");
    }
}

#[test]
fn a_screen_with_errors_keeps_its_rust_for_the_editor() {
    let out = expanded(quote! {
        struct S { draft: String }
        view { Column { TextField(dra) Card(rad: 4) { Text("x") } } }
    });
    assert!(out.contains("compile_error"), "{out}");
    assert!(out.contains("# [cfg (rust_analyzer)] struct S"), "{out}");
    assert!(out.contains("let _ = & state . dra ;") && out.contains(":: twinui :: view :: Card :: rad ;"), "half-typed names, for completion: {out}");
    let editor = &out[..out.find("compile_error").unwrap()];
    assert!(editor.contains("fn view"), "the editor's part comes before the errors, as on success: {out}");
}
