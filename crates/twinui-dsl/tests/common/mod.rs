//! What the workspace's tests share.

use std::path::Path;

/// `app`'s screen, read as the CLI reads it, or, when its catalog is missing, without its keys
/// checked: nijii's is in the private nijii-rust, which a checkout of twinui alone (CI's) doesn't
/// have (docs/building-nijii.md). The screens read the same.
pub fn parse_screen(tokens: proc_macro2::TokenStream, app: &Path) -> syn::Result<twinui_dsl::Screen> {
    let catalog = std::fs::read_to_string(app.join("twinui.toml")).ok().and_then(|toml| {
        let table: toml::Table = toml.parse().ok()?;
        table.get("i18n")?.get("catalog")?.as_str().map(str::to_owned)
    });
    if catalog.is_none_or(|catalog| app.join(catalog).is_dir()) {
        twinui_dsl::parse_screen(tokens, Some(app))
    } else {
        twinui_dsl::parse_screen_without_catalog(tokens, Some(app))
    }
}
