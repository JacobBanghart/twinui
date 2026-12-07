//! A mistake inside a shared component (src/components.rs) is reported at its own line there,
//! not at the whole `screen!` that uses it; one at a use, at the use. Compiled for real, pinned
//! in component-errors.stderr; `TWINUI_BLESS=1` rewrites it (read the diff first).

use std::path::Path;
use std::process::Command;

#[test]
fn component_mistakes_point_at_their_lines() {
    let here = Path::new(env!("CARGO_MANIFEST_DIR"));
    let workspace = here.join("../..").canonicalize().unwrap();
    let cases = here.join("tests/component-errors");
    // A crate of its own (outside the workspace), built in a target of its own. screen! reads
    // src/components.rs under the crate's manifest directory, so the sources are copied there.
    let dir = workspace.join("target/component-errors");
    let _ = std::fs::remove_dir_all(dir.join("src"));
    std::fs::create_dir_all(dir.join("src")).unwrap();
    for file in ["lib.rs", "components.rs"] {
        std::fs::copy(cases.join("src").join(file), dir.join("src").join(file)).unwrap();
    }
    let manifest = format!(
        "[package]\nname = \"component-errors\"\nversion = \"0.0.0\"\nedition = \"2024\"\npublish = false\n\n[dependencies]\ntwinui = {{ path = \"{}\" }}\nuniffi = \"0.33.0\"\n\n[workspace]\n",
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
    let seen = stderr.replace(&format!("{}/", dir.display()), "").replace(&format!("{}/", workspace.display()), "");
    let pinned = here.join("tests/component-errors.stderr");
    if std::env::var_os("TWINUI_BLESS").is_some() {
        std::fs::write(&pinned, seen.as_bytes()).unwrap();
        return;
    }
    let expected = std::fs::read_to_string(&pinned).unwrap_or_default();
    assert!(seen == expected, "the errors changed (TWINUI_BLESS=1 to accept):\n{seen}");
}
