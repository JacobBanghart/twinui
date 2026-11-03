//! The app being built: its twinui.toml, its crate (from cargo metadata), the capabilities in
//! its dependencies, and its screens.

use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};

use serde::Deserialize;
use syn::visit::Visit;

pub struct Project {
    /// The app crate's directory (where twinui.toml is).
    pub dir: PathBuf,
    pub package: String,
    /// The library target's name: lib<name>.so / lib<name>.a, and UniFFI's crate name.
    pub lib: String,
    pub target_dir: PathBuf,
    pub config: Config,
    /// The twinui runtime first, then each capability crate the app depends on.
    pub capabilities: Vec<Capability>,
    pub screens: Vec<twinui_dsl::Screen>,
    /// The crate's theme.toml (design tokens); empty without one.
    pub theme: twinui_dsl::theme::Theme,
    /// The translations twinui.toml's `[i18n]` names: the languages the OS is told about, and
    /// the words of `{ t = "ns:key" }` settings.
    pub catalog: Option<twinui_dsl::i18n::Catalog>,
}

/// Words in twinui.toml: as written, or `{ t = "ns:key" }` from the catalog (so the app's name
/// and its permission prompts are localized like the rest).
#[derive(Deserialize, Clone, Debug)]
#[serde(untagged)]
pub enum Words {
    Text(String),
    Key {
        t: String,
    },
}

#[derive(Deserialize)]
pub struct Config {
    pub app: AppConfig,
    /// Capability sections ([notifications], …), read by the capability that names them.
    #[serde(flatten)]
    pub sections: BTreeMap<String, toml::Table>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct AppConfig {
    pub id: String,
    pub name: Words,
    pub version: String,
    pub build: u32,
    pub root: String,
    /// A `#[uniffi::export] fn` in the app crate the app calls once at launch, after the runtime
    /// and the capabilities and before any screen (to open a database, install a translator).
    #[serde(default)]
    pub start: Option<String>,
    /// URL schemes the app opens (`myapp://…`); each link reaches `twinui::platform::on_link`.
    #[serde(default)]
    pub links: Vec<String>,
    #[serde(default = "default_min_sdk")]
    pub min_sdk: u32,
    /// Behind the icon on Android, where it's cut to the launcher's shape ("#RRGGBB").
    #[serde(default = "default_icon_background")]
    pub icon_background: String,
}

fn default_icon_background() -> String {
    "#FFFFFF".into()
}

fn default_min_sdk() -> u32 {
    26
}

/// A crate with a `[package.metadata.twinui]` section: its Rust API is a dependency like any
/// other; this says how its native side goes into the app.
pub struct Capability {
    pub package: String,
    /// The package with `-` as `_`: the Rust crate name, and UniFFI's.
    pub crate_name: String,
    pub dir: PathBuf,
    pub meta: CapabilityMeta,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct CapabilityMeta {
    /// Its section in twinui.toml.
    pub name: String,
    pub android_namespace: Option<String>,
    #[serde(default)]
    pub android_compose: bool,
    /// Called with the Application at startup.
    pub android_install: Option<String>,
    /// Manifest placeholder → key in the capability's twinui.toml section.
    #[serde(default)]
    pub android_placeholders: BTreeMap<String, String>,
    #[serde(default)]
    pub android_dependencies: Vec<String>,
    /// Called at startup.
    pub ios_install: Option<String>,
    #[serde(default)]
    pub ios_frameworks: Vec<String>,
    #[serde(default)]
    pub ios_entitlements: Vec<String>,
    /// Info.plist key → key in the capability's twinui.toml section (a usage description).
    #[serde(default)]
    pub ios_info: BTreeMap<String, String>,
    /// Swift packages its Swift uses (the PostHog SDK): XcodeGen `packages`, linked to the app.
    #[serde(default)]
    pub ios_packages: Vec<SwiftPackage>,
}

/// `{ name = "PostHog", url = "https://github.com/PostHog/posthog-ios", from = "3.0.0" }`; the
/// product linked is the package's name.
#[derive(Deserialize, Clone, Debug, PartialEq)]
pub struct SwiftPackage {
    pub name: String,
    pub url: String,
    pub from: String,
}

impl Capability {
    /// Its Gradle module (`:twinui-notifications`).
    pub fn module(&self) -> &str {
        &self.package
    }
}

impl Project {
    pub fn load(dir: &Path) -> Result<Project, String> {
        let dir = dir.canonicalize().map_err(|e| format!("{}: {e}", dir.display()))?;
        let config_path = dir.join("twinui.toml");
        let config_text = std::fs::read_to_string(&config_path)
            .map_err(|e| format!("{}: {e} (an app needs a twinui.toml next to its Cargo.toml)", config_path.display()))?;
        let config: Config = toml::from_str(&config_text).map_err(|e| format!("{}: {e}", config_path.display()))?;

        let output = std::process::Command::new("cargo")
            .args(["metadata", "--format-version", "1", "--manifest-path"])
            .arg(dir.join("Cargo.toml"))
            .output()
            .map_err(|e| format!("cargo metadata: {e}"))?;
        if !output.status.success() {
            return Err(format!("cargo metadata failed:\n{}", String::from_utf8_lossy(&output.stderr)));
        }
        let metadata: Metadata = serde_json::from_slice(&output.stdout).map_err(|e| format!("cargo metadata: {e}"))?;

        let manifest = dir.join("Cargo.toml");
        let app = metadata
            .packages
            .iter()
            .find(|p| Path::new(&p.manifest_path) == manifest)
            .ok_or_else(|| format!("no package for {}", manifest.display()))?;
        let lib = app
            .targets
            .iter()
            .find(|t| t.kind.iter().any(|k| k == "cdylib"))
            .map(|t| t.name.replace('-', "_"))
            .ok_or_else(|| format!("{}: the app crate needs a library with crate-type [\"lib\", \"cdylib\", \"staticlib\"]", manifest.display()))?;

        // Every package the app depends on, directly or not.
        let deps: HashMap<&str, Vec<&str>> = metadata
            .resolve
            .nodes
            .iter()
            .map(|n| (n.id.as_str(), n.deps.iter().map(|d| d.pkg.as_str()).collect()))
            .collect();
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([app.id.as_str()]);
        while let Some(id) = queue.pop_front() {
            if seen.insert(id) {
                queue.extend(deps.get(id).into_iter().flatten());
            }
        }

        let mut capabilities = Vec::new();
        for package in metadata.packages.iter().filter(|p| seen.contains(p.id.as_str())) {
            let Some(twinui) = package.metadata.as_ref().and_then(|m| m.get("twinui")) else { continue };
            let meta: CapabilityMeta = serde_json::from_value(twinui.clone())
                .map_err(|e| format!("{}: [package.metadata.twinui]: {e}", package.manifest_path))?;
            capabilities.push(Capability {
                package: package.name.clone(),
                crate_name: package.name.replace('-', "_"),
                dir: Path::new(&package.manifest_path).parent().unwrap().to_path_buf(),
                meta,
            });
        }
        capabilities.sort_by(|a, b| (a.package != "twinui", &a.package).cmp(&(b.package != "twinui", &b.package)));
        if capabilities.first().is_none_or(|c| c.package != "twinui") {
            return Err("the app doesn't depend on twinui".into());
        }

        let screens = find_screens(&dir)?;
        let theme = twinui_dsl::theme::Theme::load(&dir)?;
        let catalog = twinui_dsl::i18n::Catalog::load(&dir)?;
        let problems = catalog.as_ref().map(twinui_dsl::i18n::Catalog::parity).unwrap_or_default();
        for problem in problems.iter().take(20) {
            eprintln!("twinui: i18n: {problem}");
        }
        if problems.len() > 20 {
            eprintln!("twinui: i18n: … and {} more", problems.len() - 20);
        }
        if !screens.iter().any(|s| s.name == config.app.root) {
            let names: Vec<_> = screens.iter().map(|s| s.name.to_string()).collect();
            return Err(format!("twinui.toml: root = \"{}\", but the screens are: {}", config.app.root, names.join(", ")));
        }

        Ok(Project {
            dir,
            package: app.name.clone(),
            lib,
            target_dir: PathBuf::from(metadata.target_directory),
            config,
            capabilities,
            screens,
            theme,
            catalog,
        })
        .and_then(|project| {
            project.words(&project.config.app.name, None).map_err(|e| format!("twinui.toml [app] name: {e}"))?;
            Ok(project)
        })
    }

    /// `words` in `locale` (None: the source language).
    pub fn words(&self, words: &Words, locale: Option<&str>) -> Result<String, String> {
        match words {
            Words::Text(text) => Ok(text.clone()),
            Words::Key { t } => {
                let catalog = self.catalog.as_ref().ok_or_else(|| format!("{{ t = \"{t}\" }} needs a catalog: [i18n] in twinui.toml"))?;
                let locale = locale.unwrap_or(&catalog.source);
                catalog.text(locale, t).map(str::to_owned).ok_or_else(|| format!("no `{t}` in the catalog ({})", catalog.source))
            }
        }
    }

    /// The locales the OS is told the app has: the shipped ones in a release build, every one
    /// in the catalog in a debug build (the source first).
    pub fn locales(&self, release: bool) -> Vec<String> {
        let Some(catalog) = &self.catalog else { return Vec::new() };
        let mut locales = vec![catalog.source.clone()];
        let all: Vec<&String> = if release { catalog.shipped.iter().collect() } else { catalog.locales.keys().collect() };
        locales.extend(all.into_iter().filter(|l| **l != catalog.source).cloned());
        locales
    }

    /// Where the generated native projects go: target/twinui/<app>/<platform>.
    pub fn out_dir(&self, platform: &str) -> PathBuf {
        self.target_dir.join("twinui").join(&self.package).join(platform)
    }

    /// The app's icon (assets/icon.png in the crate): square, 1024 px, no transparency.
    pub fn icon(&self) -> Option<PathBuf> {
        Some(self.dir.join("assets/icon.png")).filter(|p| p.is_file())
    }

    /// The host build of the app's library, which the bindings are generated from.
    pub fn host_library(&self) -> PathBuf {
        let file = if cfg!(target_os = "macos") { format!("lib{}.dylib", self.lib) } else { format!("lib{}.so", self.lib) };
        self.target_dir.join("debug").join(file)
    }

    /// A value from a capability's section of twinui.toml, required, in the source language.
    pub fn setting(&self, capability: &Capability, key: &str, why: &str) -> Result<String, String> {
        let words = self.setting_words(capability, key, why)?;
        self.words(&words, None).map_err(|e| format!("twinui.toml [{}] {key}: {e}", capability.meta.name))
    }

    /// A value from a capability's section of twinui.toml, required: words, or `{ t = "ns:key" }`.
    pub fn setting_words(&self, capability: &Capability, key: &str, why: &str) -> Result<Words, String> {
        self.config
            .sections
            .get(&capability.meta.name)
            .and_then(|section| section.get(key))
            .and_then(|value| value.clone().try_into::<Words>().ok())
            .ok_or_else(|| format!("{} needs `{key} = \"…\"` (or `{{ t = \"ns:key\" }}`) under [{}] in twinui.toml: {why}", capability.package, capability.meta.name))
    }
}

/// Every `screen!` in the crate's sources, parsed and checked the way the proc macro did (with
/// the crate's shaders, assets and theme).
fn find_screens(dir: &Path) -> Result<Vec<twinui_dsl::Screen>, String> {
    let src = &dir.join("src");
    #[derive(Default)]
    struct Finder(Vec<proc_macro2::TokenStream>);
    impl<'ast> Visit<'ast> for Finder {
        fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
            if item.mac.path.segments.last().is_some_and(|s| s.ident == "screen") {
                self.0.push(item.mac.tokens.clone());
            }
        }
    }

    let mut files = Vec::new();
    crate::util::rust_files(src, &mut files).map_err(|e| format!("{}: {e}", src.display()))?;
    files.sort();
    let mut screens = Vec::new();
    for file in files {
        let source = std::fs::read_to_string(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        let syntax = syn::parse_file(&source).map_err(|e| format!("{}: {e}", file.display()))?;
        let mut finder = Finder::default();
        finder.visit_file(&syntax);
        for tokens in finder.0 {
            screens.push(twinui_dsl::parse_screen(tokens, Some(dir)).map_err(|e| format!("{}: {e}", file.display()))?);
        }
    }
    if screens.is_empty() {
        return Err(format!("no screen! in {}", src.display()));
    }
    Ok(screens)
}

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
    resolve: Resolve,
    target_directory: String,
}

#[derive(Deserialize)]
struct Package {
    id: String,
    name: String,
    manifest_path: String,
    targets: Vec<Target>,
    metadata: Option<serde_json::Value>,
}

#[derive(Deserialize)]
struct Target {
    name: String,
    kind: Vec<String>,
}

#[derive(Deserialize)]
struct Resolve {
    nodes: Vec<Node>,
}

#[derive(Deserialize)]
struct Node {
    id: String,
    deps: Vec<Dep>,
}

#[derive(Deserialize)]
struct Dep {
    pkg: String,
}
