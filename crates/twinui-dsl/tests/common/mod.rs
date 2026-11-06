//! What the workspace's tests share.

use std::path::{Path, PathBuf};

/// Where to read `app` from when its catalog can be missing. nijii's is in the private nijii-rust,
/// which a checkout of twinui alone (CI's) doesn't have (docs/building-nijii.md): then a copy of the
/// app without its twinui.toml, so its keys aren't checked and the screens read the same.
pub fn app_root(app: &Path) -> PathBuf {
    let catalog = std::fs::read_to_string(app.join("twinui.toml")).ok().and_then(|toml| {
        let table: toml::Table = toml.parse().ok()?;
        table.get("i18n")?.get("catalog")?.as_str().map(str::to_owned)
    });
    if catalog.is_none_or(|catalog| app.join(catalog).is_dir()) {
        return app.to_path_buf();
    }
    let name = app.file_name().expect("an app's directory");
    let copy = Path::new(env!("CARGO_TARGET_TMPDIR")).join("no-catalog").join(name);
    std::fs::create_dir_all(&copy).unwrap();
    for entry in std::fs::read_dir(app).unwrap() {
        let entry = entry.unwrap();
        if entry.file_name() != "twinui.toml" && entry.file_name() != "target" {
            let link = copy.join(entry.file_name());
            if !link.exists() {
                let _ = std::os::unix::fs::symlink(entry.path().canonicalize().unwrap(), link);
            }
        }
    }
    copy
}
