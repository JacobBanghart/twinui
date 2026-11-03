// Embeds nijii's catalog (read-only, from ../../../../../nijii-rust/i18n/locales) and its
// Fluent conversion (../ftl), as (locale, namespace, text) slices.
use std::path::Path;
fn slice(dir: &Path, ext: &str) -> String {
    let mut entries = vec![];
    for locale in std::fs::read_dir(dir).unwrap().flatten() {
        let l = locale.file_name().into_string().unwrap();
        for f in std::fs::read_dir(locale.path()).unwrap().flatten() {
            let p = f.path();
            if p.extension().is_some_and(|e| e == ext) {
                let ns = p.file_stem().unwrap().to_string_lossy().into_owned();
                entries.push(format!("({l:?}, {ns:?}, include_str!({:?})),", p.canonicalize().unwrap().display().to_string()));
            }
        }
    }
    entries.sort();
    format!("&[\n{}\n]", entries.join("\n"))
}
fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let json = std::env::var("NIJII_LOCALES").map(Into::into).unwrap_or_else(|_| root.join("../../../../../nijii-rust/i18n/locales"));
    let ftl = root.join("../ftl");
    println!("cargo:rerun-if-changed={}", ftl.display());
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).to_path_buf();
    std::fs::write(out.join("catalog_json.rs"), format!("pub const JSON: &[(&str, &str, &str)] = {};\n", slice(&json, "json"))).unwrap();
    std::fs::write(out.join("catalog_ftl.rs"), format!("pub const FTL: &[(&str, &str, &str)] = {};\n", slice(&ftl, "ftl"))).unwrap();
}
