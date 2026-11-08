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
        view { Column(gap: 4) { TextField(draft) Button("Add", action: add) } }
    });
    assert!(out.starts_with("# [cfg (rust_analyzer)]"), "the editor's part comes first: {out}");
    for used in ["let _ = & state . draft ;", "let _ = S :: add ;", "let _ = :: twinui :: view :: Column ;", "let _ = :: twinui :: view :: Column :: gap ;"] {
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

/// What's inside a component's children is the screen's: its fields, methods and row fields are
/// used for the editor where they're written, as anywhere in the view (hover, go to definition,
/// rename), whether the use is a function of its own or not; and a half-typed name there expands
/// to the same shape as a whole one (what completion compares).
#[test]
fn names_in_a_components_children_are_used_for_the_editor() {
    let screen = |name: proc_macro2::TokenStream| {
        quote! {
            struct S { draft: String, notes: Vec<Note> }
            struct Note { words: String }
            impl S { fn add(&mut self) {} }
            component Section(title) { Card { Text(title) children } }
            view {
                Column {
                    Section(title: t("s:a")) {
                        TextField(#name)
                        Button("Add", action: add)
                        for note in notes { Text(note.words) }
                    }
                }
            }
        }
    };
    let whole = expanded(screen(quote!(draft)));
    for used in ["let _ = & state . draft ;", "let _ = S :: add ;", "let _ = | row : & Note | { let _ = & row . words ; } ;", "let _ = Section ;", "let _ = :: twinui :: view :: TextField ;"] {
        assert!(whole.contains(used), "{used} in {whole}");
    }
    let half = expanded(screen(quote!(dra)));
    assert!(half.contains("let _ = & state . dra ;"), "{half}");
    let editor = |out: &str| out[..out.find("fn view").unwrap() + out[out.find("fn view").unwrap()..].find("mod tokens").unwrap()].matches("let _").count();
    assert_eq!(editor(&whole), editor(&half), "the same shape:\n{whole}\n{half}");
}

/// A held record's field bound by an input is used for the editor where it's written, as in an
/// expression: hover and go to definition on `agree` in `Toggle(bind: form.agree)`.
#[test]
fn a_held_field_bound_by_an_input_is_used_for_the_editor() {
    let out = expanded(quote! {
        struct S { form: Form }
        struct Form { pub agree: bool, pub name: String }
        view { Column { Toggle("Agree", bind: form.agree) TextField(form.name) } }
    });
    for used in ["let _ = & state . form . agree ;", "let _ = & state . form . name ;"] {
        assert!(out.contains(used), "{used} in {out}");
    }
}
