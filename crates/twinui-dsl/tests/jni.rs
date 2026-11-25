//! With JNI bindings the app crate compiles their scaffolding, and its root screen (twinui.toml's
//! `root`) is where: it names the variable the CLI sets, so cargo rebuilds when it changes, and
//! includes the file it names. Other screens don't.

use quote::quote;

fn crate_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("twinui-dsl-jni-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("twinui.toml"), "[app]\nid = \"dev.example.app\"\nroot = \"Home\"\n").unwrap();
    dir
}

#[test]
fn the_root_screen_names_the_scaffolding_others_dont() {
    let dir = crate_dir("root");
    let home = twinui_dsl::expand_screen(quote! { pub struct Home { n: u32 } view { Text("hi") } }, Some(&dir)).to_string();
    let other = twinui_dsl::expand_screen(quote! { pub struct Other { n: u32 } view { Text("hi") } }, Some(&dir)).to_string();
    let named = format!("option_env ! (\"{}\")", twinui_dsl::JNI_SCAFFOLDING);
    assert!(home.contains(&named), "{home}");
    assert!(!other.contains(&named), "{other}");
    // The variable isn't set in tests: nothing included.
    assert!(!home.contains("include !"), "{home}");
    // Without a crate directory (the editor's tests), nothing.
    let bare = twinui_dsl::expand_screen(quote! { pub struct Home { n: u32 } view { Text("hi") } }, None).to_string();
    assert!(!bare.contains(&named), "{bare}");
    std::fs::remove_dir_all(dir).unwrap();
}
