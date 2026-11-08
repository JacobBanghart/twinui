//! What the workspace's tests share.

#![allow(dead_code)]

use std::path::{Path, PathBuf};

use syn::visit::Visit;

/// The test-only app (tests/big-app/README.md): bigger than any example, so it's the input for
/// the tests that need a screen cut into many pieces, or many components as functions.
pub fn big_app() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/big-app")
}

/// Every app twinui's tests read: each example with a twinui.toml, then the test-only app.
pub fn apps() -> Vec<PathBuf> {
    let examples = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../examples");
    let mut apps: Vec<PathBuf> = std::fs::read_dir(examples).unwrap().map(|e| e.unwrap().path()).filter(|p| p.join("twinui.toml").is_file()).collect();
    apps.sort();
    assert!(apps.len() >= 5 && apps.iter().any(|a| a.ends_with("gallery")), "examples/ wasn't read: {apps:?}");
    apps.push(big_app());
    apps
}

/// Every `screen!` in an app's src/, in file order, checked as the CLI does (with its theme,
/// components and catalog).
pub fn screens(app: &Path) -> Vec<twinui_dsl::Screen> {
    let mut files = Vec::new();
    let mut dirs = vec![app.join("src")];
    while let Some(dir) = dirs.pop() {
        for path in std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().path()) {
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "rs") {
                files.push(path);
            }
        }
    }
    files.sort();
    #[derive(Default)]
    struct Finder(Vec<proc_macro2::TokenStream>);
    impl<'a> Visit<'a> for Finder {
        fn visit_item_macro(&mut self, item: &'a syn::ItemMacro) {
            if item.mac.path.segments.last().is_some_and(|s| s.ident == "screen") {
                self.0.push(item.mac.tokens.clone());
            }
        }
    }
    let mut screens = Vec::new();
    for file in files {
        let mut finder = Finder::default();
        finder.visit_file(&syn::parse_file(&std::fs::read_to_string(&file).unwrap()).unwrap());
        for tokens in finder.0 {
            screens.push(twinui_dsl::parse_screen(tokens, Some(app)).unwrap_or_else(|e| panic!("{}: {e}", file.display())));
        }
    }
    screens
}
