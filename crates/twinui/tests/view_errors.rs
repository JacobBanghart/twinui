//! What an author sees for the mistakes view expressions make easy (wrong types, typos,
//! closures), compiled for real: rustc's errors at the view's own tokens, and twinui's, with no
//! second errors from twinui's internals. Pinned in view-errors.stderr; `TWINUI_BLESS=1`
//! rewrites it (read the diff first).

use std::path::Path;
use std::process::Command;

#[test]
fn view_expression_mistakes_read_as_pinned() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace = here.join("../..").canonicalize().unwrap();
    let cases = here.join("tests/view-errors");
    // A crate of its own (outside the workspace), built in a target of its own.
    let dir = workspace.join("target/view-errors");
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let manifest = format!(
        "[package]\nname = \"view-errors\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"{}\"\n\n[dependencies]\ntwinui = {{ path = \"{}\" }}\nuniffi = \"0.33.0\"\n\n[workspace]\n",
        cases.join("src/lib.rs").display(),
        here.display()
    );
    std::fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    // The workspace's versions, so nothing new is fetched.
    std::fs::copy(workspace.join("Cargo.lock"), dir.join("Cargo.lock")).unwrap();
    let output = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()))
        .args(["check", "--offline", "--quiet", "--color", "never"])
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", dir.join("target"))
        .env_remove("RUSTFLAGS")
        // rustc's own messages: a wrapper adds its own (sccache: "ignoring -C extra-filename").
        .env_remove("RUSTC_WRAPPER")
        .output()
        .unwrap();
    assert!(!output.status.success(), "the mistakes compiled");
    let stderr = String::from_utf8_lossy(&output.stderr);
    // Paths as the author's crate would show them.
    let seen = stderr.replace(&format!("{}/", cases.display()), "").replace(&format!("{}/", workspace.display()), "");
    let pinned = here.join("tests/view-errors.stderr");
    if std::env::var_os("TWINUI_BLESS").is_some() {
        std::fs::write(&pinned, seen.as_bytes()).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&pinned).unwrap_or_default();
    assert!(seen == expected, "the errors changed (TWINUI_BLESS=1 to accept):\n{seen}");
}
