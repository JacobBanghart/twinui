//! nijii's translations (i18n/locales/<locale>/<namespace>.json in the nijii repo), compiled in:
//! OUT_DIR/locales.rs is a slice of (locale, namespace, JSON).

use std::path::Path;

fn main() {
    let locales = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../nijii-rust/i18n/locales");
    let locales = locales.canonicalize().expect("nijii's i18n/locales next to this repo");
    println!("cargo:rerun-if-changed={}", locales.display());
    let mut entries = Vec::new();
    for locale in std::fs::read_dir(&locales).unwrap().flatten() {
        let name = locale.file_name().into_string().unwrap();
        for file in std::fs::read_dir(locale.path()).unwrap().flatten() {
            let path = file.path();
            if path.extension().is_some_and(|e| e == "json") {
                let ns = path.file_stem().unwrap().to_string_lossy().into_owned();
                entries.push(format!("({name:?}, {ns:?}, include_str!({:?})),", path.display().to_string()));
            }
        }
    }
    entries.sort();
    let out = Path::new(&std::env::var("OUT_DIR").unwrap()).join("locales.rs");
    std::fs::write(out, format!("&[\n{}\n]", entries.join("\n"))).unwrap();
}
