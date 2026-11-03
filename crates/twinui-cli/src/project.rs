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
    pub name: String,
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
        })
    }

    /// Where the generated native projects go: target/twinui/<app>/<platform>.
    pub fn out_dir(&self, platform: &str) -> PathBuf {
        self.target_dir.join("twinui").join(&self.package).join(platform)
    }

    /// The app's own native views (`Native("Name", …)` in a screen): each must be in its crate's
    /// `android/kotlin/` (`fun Name(`) or `ios/` (`struct Name`), as `dir` names. A missing one is
    /// an error with the stub the screen calls, rather than a compiler's later.
    pub fn check_natives(&self, dir: &str, declares: &str, stubs: impl Fn(&twinui_dsl::Screen) -> Vec<(String, String)>) -> Result<(), String> {
        let mut sources = String::new();
        let mut files = Vec::new();
        let root = self.dir.join(dir);
        if root.is_dir() {
            crate::util::files(&root, &mut files).map_err(|e| format!("{}: {e}", root.display()))?;
        }
        for file in files {
            sources.push_str(&std::fs::read_to_string(&file).unwrap_or_default());
        }
        let declared = |name: &str| {
            sources.match_indices(&format!("{declares} {name}")).any(|(at, m)| {
                sources[at + m.len()..].starts_with(|c: char| !c.is_alphanumeric() && c != '_')
            })
        };
        let missing: Vec<String> = self
            .screens
            .iter()
            .flat_map(|screen| stubs(screen).into_iter().map(move |stub| (screen.name.to_string(), stub)))
            .filter(|(_, (name, _))| !declared(name))
            .map(|(screen, (name, stub))| format!("Native(\"{name}\") in {screen}: nothing in {} declares `{declares} {name}`; {screen} calls\n\n{stub}", root.display()))
            .collect();
        if missing.is_empty() { Ok(()) } else { Err(missing.join("\n\n")) }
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

    /// A value from a capability's section of twinui.toml, required.
    pub fn setting(&self, capability: &Capability, key: &str, why: &str) -> Result<String, String> {
        self.config
            .sections
            .get(&capability.meta.name)
            .and_then(|section| section.get(key))
            .and_then(|value| value.as_str())
            .map(str::to_owned)
            .ok_or_else(|| format!("{} needs `{key} = \"…\"` under [{}] in twinui.toml: {why}", capability.package, capability.meta.name))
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
