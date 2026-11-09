// Embeds an app's catalog (CATALOG_JSON: its i18next locales dir, read only) and its Fluent
// conversion (CATALOG_FTL: json2ftl.py's output), as (locale, namespace, text) slices.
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
    let dir = |name: &str| -> std::path::PathBuf { std::env::var(name).unwrap_or_else(|_| panic!("{name}: the catalog to measure")).into() };
    let (json, ftl) = (dir("CATALOG_JSON"), dir("CATALOG_FTL"));
    println!("cargo:rerun-if-env-changed=CATALOG_JSON");
    println!("cargo:rerun-if-env-changed=CATALOG_FTL");
    println!("cargo:rerun-if-changed={}", ftl.display());
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).to_path_buf();
    std::fs::write(out.join("catalog_json.rs"), format!("pub const JSON: &[(&str, &str, &str)] = {};\n", slice(&json, "json"))).unwrap();
    std::fs::write(out.join("catalog_ftl.rs"), format!("pub const FTL: &[(&str, &str, &str)] = {};\n", slice(&ftl, "ftl"))).unwrap();
}
