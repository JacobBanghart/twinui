//! The reference docs and `twinui::view` come from the checker's own vocabulary: every
//! attribute it asks for has words, and the generated files are current.

use std::path::Path;

fn current(path: &Path, generated: &str) {
    if std::env::var_os("TWINUI_BLESS").is_some() {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, generated).unwrap();
        return;
    }
    let written = std::fs::read_to_string(path).unwrap_or_default();
    assert!(written == generated, "{} is stale: TWINUI_BLESS=1 cargo test -p twinui-dsl --test reference", path.display());
}

#[test]
fn every_attribute_has_words() {
    let (undocumented, stale) = twinui_dsl::reference::gaps(&twinui_dsl::vocabulary());
    assert!(undocumented.is_empty(), "attributes the checker takes with no words in reference.rs: {undocumented:?}");
    assert!(stale.is_empty(), "reference.rs documents attributes the checker doesn't take: {stale:?}");
}

#[test]
fn generated_reference_is_current() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let vocabulary = twinui_dsl::vocabulary();
    current(&root.join("docs/reference/elements.md"), &twinui_dsl::reference::markdown(&vocabulary));
    current(&root.join("crates/twinui/src/view.rs"), &twinui_dsl::reference::rust(&vocabulary));
}

#[test]
fn every_view_argument_has_words() {
    let documented: Vec<&str> = twinui_dsl::reference::HOOKS.iter().map(|(name, _)| *name).collect();
    assert_eq!(documented, twinui_dsl::Hooks::NAMES, "reference.rs's HOOKS and check.rs's Hooks::NAMES differ");
}
