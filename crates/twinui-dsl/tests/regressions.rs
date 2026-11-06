//! What the adversarial review of the compiler found, each held by what went wrong: a check
//! that says so, or the generated code that used to be wrong (Gradle fails on what emit.rs's
//! substrings pass, so what's about Kotlin compiling is in the gallery too).

use quote::quote;

fn screen(tokens: proc_macro2::TokenStream) -> twinui_dsl::Screen {
    twinui_dsl::parse_screen(tokens, None).unwrap_or_else(|e| panic!("expected it to check: {e}"))
}

fn kotlin(tokens: proc_macro2::TokenStream) -> String {
    let options = twinui_dsl::KotlinOptions { package: "app".into(), bindings_package: "uniffi.app".into(), library: "app".into() };
    twinui_dsl::kotlin::emit(&screen(tokens), &options)
}

fn swift(tokens: proc_macro2::TokenStream) -> String {
    twinui_dsl::swift::emit(&screen(tokens))
}

fn errors(tokens: proc_macro2::TokenStream) -> String {
    match twinui_dsl::parse_screen(tokens, None) {
        Ok(_) => panic!("expected an error"),
        Err(error) => error.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"),
    }
}

/// A crate directory with this theme, as the proc macro sees CARGO_MANIFEST_DIR.
fn crate_with_theme(name: &str, theme: &str) -> std::path::PathBuf {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("regressions").join(name);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("theme.toml"), theme).unwrap();
    dir
}

fn themed_errors(name: &str, theme: &str, tokens: proc_macro2::TokenStream) -> String {
    match twinui_dsl::parse_screen(tokens, Some(&crate_with_theme(name, theme))) {
        Ok(_) => panic!("expected an error"),
        Err(error) => error.into_iter().map(|e| e.to_string()).collect::<Vec<_>>().join("\n"),
    }
}

#[test]
fn a_translation_with_a_row_argument_is_the_rows() {
    let tokens = quote! {
        struct S { steps: Vec<Step> }
        struct Step { name: String }
        view { Column { for step in steps { Text(t("a:b", n: step.name)) } } }
    };
    let (kotlin, swift) = (kotlin(tokens.clone()), swift(tokens));
    assert!(kotlin.contains("text = step.tAB,"), "{kotlin}");
    assert!(swift.contains("Text(step.tAB)"), "{swift}");
}
