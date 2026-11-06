//! docs/versioning.md promises a capability's adapter part of the native runtime: what a
//! capability here uses must be in that promise, so a new use is a decision and not a surprise.

use std::path::{Path, PathBuf};

fn kotlin_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            kotlin_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "kt") {
            out.push(path);
        }
    }
}

#[test]
fn the_adapters_use_only_what_the_versioning_doc_promises() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let versioning = std::fs::read_to_string(root.join("docs/versioning.md")).unwrap();
    let promise = versioning.lines().find(|l| l.starts_with("| **The native runtime")).expect("the native runtime's row");
    let promised = promise.split('|').nth(1).unwrap();

    let mut used = Vec::new();
    for entry in std::fs::read_dir(root.join("crates")).unwrap() {
        let crate_dir = entry.unwrap().path();
        let android = crate_dir.join("android/kotlin");
        if crate_dir.file_name().is_some_and(|n| n == "twinui") || !android.is_dir() {
            continue;
        }
        let mut files = Vec::new();
        kotlin_files(&android, &mut files);
        for file in files {
            let source = std::fs::read_to_string(&file).unwrap();
            let names = source.lines().filter_map(|l| l.strip_prefix("import dev.twinui.runtime."));
            used.extend(names.map(str::to_owned));
            used.extend(source.match_indices("TwinRuntime.").map(|(at, m)| {
                let member: String = source[at + m.len()..].chars().take_while(|c| c.is_alphanumeric()).collect();
                format!("TwinRuntime.{member}")
            }));
        }
    }
    used.sort();
    used.dedup();
    assert!(used.iter().any(|name| name == "TwinResult"), "no adapter was read: {used:?}");
    for name in used {
        assert!(promised.contains(&format!("`{name}`")) || name == "TwinRuntime", "an adapter uses `{name}`: add it to docs/versioning.md's row, or don't");
    }
}
