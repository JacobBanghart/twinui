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
    /// The twinui-dsl the app's proc macro uses (the Rust side of every screen), as resolved.
    pub dsl: Resolved,
    /// The translations twinui.toml's `[i18n]` names: the languages the OS is told about, and
    /// the words of `{ t = "ns:key" }` settings.
    pub catalog: Option<twinui_dsl::i18n::Catalog>,
    /// Every twinui crate in the app (`twinui`, `twinui-*`), as resolved: one release, or a mix.
    pub family: Vec<Resolved>,
    /// What the app's Cargo.toml asks for as `twinui` (None: it gets twinui through another
    /// crate).
    pub wanted: Option<Wanted>,
    /// Every UniFFI in the app, as resolved: one, or the app's own beside twinui's.
    pub uniffi: Vec<String>,
}

/// Kotlin or Swift without its comments, so a comment naming a view doesn't declare it.
fn code_of(source: &str) -> String {
    let (mut code, mut rest) = (String::new(), source);
    while let Some(at) = rest.find("//").into_iter().chain(rest.find("/*")).min() {
        code.push_str(&rest[..at]);
        let end = if rest[at..].starts_with("//") { "\n" } else { "*/" };
        rest = rest[at..].find(end).map_or("", |to| &rest[at + to + end.len()..]);
        code.push('\n');
    }
    code + rest
}

/// A package as cargo resolved it for the app.
pub struct Resolved {
    pub name: String,
    pub version: String,
    /// Where it comes from: a directory (path dependency) or the registry/git source.
    pub source: String,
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
    /// `start` on a thread of its own while the main thread prepares the first frame. Everything
    /// that touches the app waits for it: the first screen, links, tapped notifications, activity
    /// results, the capabilities' receivers, and what Rust posts to the main thread.
    #[serde(default)]
    pub start_in_background: bool,
    /// URL schemes the app opens (`myapp://…`); each link reaches `twinui::platform::on_link`.
    #[serde(default)]
    pub links: Vec<String>,
    /// Android's minimum API level: 26 by default, 24 at the lowest. Below 26 the build adds
    /// java.time (core library desugaring) and a square launcher icon.
    #[serde(default = "default_min_sdk")]
    pub min_sdk: u32,
    /// Lets the phone back up the app's data (Android's Auto Backup and transfer to a new phone,
    /// iCloud on iOS). Off by default: what an app keeps stays on the phone unless it says
    /// otherwise.
    #[serde(default)]
    pub backup: bool,
    /// After the OS ends the app in the background, it comes back on the screens it showed
    /// (Android's saved instance state; on iOS a file written as the app goes to the background): every stack, each screen's route
    /// parameters, the chosen tabs. Off by default: a screen its opener fills in can't fill
    /// itself in a new process, and comes back empty; a screen with `#[param]`s that loads in
    /// `on_enter` can.
    #[serde(default)]
    pub restore_navigation: bool,
    /// Behind the icon on Android, where it's cut to the launcher's shape ("#RRGGBB"; white when
    /// absent).
    #[serde(default)]
    pub icon_background: Option<String>,
    /// Android's adaptive icon drawn for it, in place of assets/icon.png there (iOS keeps that):
    /// the foreground layer, a square image of all 108 dp, used as it is. Launchers show the
    /// middle 72 dp and cut it to their shape inside the middle 66.
    #[serde(default)]
    pub android_icon_foreground: Option<String>,
    /// The adaptive icon's background layer as an image (square, all 108 dp), in place of
    /// `icon-background`'s color.
    #[serde(default)]
    pub android_icon_background: Option<String>,
    /// Which ways the app turns: `any` (the default: as the phone is held) or `portrait`, on
    /// both platforms.
    #[serde(default)]
    pub orientation: Orientation,
}

#[derive(Deserialize, Clone, Copy, Debug, Default, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum Orientation {
    #[default]
    Any,
    Portrait,
}

/// `id` is Android's application id, iOS's bundle id, the generated code's package and a path
/// under the generated project (from which the CLI deletes what it no longer writes), so it can't
/// be just anything: `com.example.app`, at least two parts, each a letter then letters, digits or
/// `_`.
fn check_id(id: &str) -> Result<(), String> {
    let part = |part: &str| part.starts_with(|c: char| c.is_ascii_alphabetic()) && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_');
    if id.split('.').count() >= 2 && id.split('.').all(part) {
        Ok(())
    } else {
        Err(format!("twinui.toml: id = \"{id}\" isn't an app id: write it like \"com.example.app\" (at least two parts, each a letter then letters, digits or `_`)"))
    }
}

/// White, behind an Android icon with no `icon-background`.
pub const DEFAULT_ICON_BACKGROUND: &str = "#FFFFFF";

/// One background behind Android's icon: a color or an image.
fn check_icon_background(app: &AppConfig) -> Result<(), String> {
    match (&app.icon_background, &app.android_icon_background) {
        (Some(color), Some(image)) => Err(format!(
            "icon-background = \"{color}\" and android-icon-background = \"{image}\": the icon has one background, a color or an image: remove one"
        )),
        _ => Ok(()),
    }
}

/// twinui's runtime and adapters run on API 24 and up.
fn check_min_sdk(min_sdk: u32) -> Result<(), String> {
    let lowest = crate::android::LOWEST_MIN_SDK;
    if min_sdk < lowest { Err(format!("min-sdk = {min_sdk}, and twinui runs on API {lowest} and up: raise it")) } else { Ok(()) }
}

fn default_min_sdk() -> u32 {
    26
}

/// Each package's features in this app. `cargo metadata` can't say: it answers for the whole
/// workspace, where another member's features would count for this app.
fn app_features(manifest: &Path) -> Result<HashMap<String, HashSet<String>>, String> {
    let output = std::process::Command::new("cargo")
        .args(["tree", "-e", "normal", "--target", "all", "--prefix", "none", "-f", "{p}|{f}", "--manifest-path"])
        .arg(manifest)
        .output()
        .map_err(|e| format!("cargo tree: {e}"))?;
    if !output.status.success() {
        return Err(format!("cargo tree failed:\n{}", String::from_utf8_lossy(&output.stderr)));
    }
    Ok(parse_features(&String::from_utf8_lossy(&output.stdout)))
}

/// `cargo tree -f '{p}|{f}'`: `name v1.0.0 (/path)|a,b`, with ` (*)` where it's been listed before.
fn parse_features(tree: &str) -> HashMap<String, HashSet<String>> {
    let mut out: HashMap<String, HashSet<String>> = HashMap::new();
    for line in tree.lines() {
        let Some((package, features)) = line.trim_end_matches(" (*)").rsplit_once('|') else { continue };
        let Some(name) = package.split_whitespace().next() else { continue };
        out.entry(name.to_owned()).or_default().extend(features.split(',').filter(|f| !f.is_empty()).map(str::to_owned));
    }
    out
}

/// A crate with a `[package.metadata.twinui]` section: its Rust API is a dependency like any
/// other; this says how its native side goes into the app.
pub struct Capability {
    pub package: String,
    /// The package with `-` as `_`: the Rust crate name, and UniFFI's.
    pub crate_name: String,
    pub dir: PathBuf,
    pub meta: CapabilityMeta,
    /// Its Cargo features the app turns on, as cargo resolved them for the app alone.
    pub features: HashSet<String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct CapabilityMeta {
    /// Its section in twinui.toml.
    pub name: String,
    pub android_namespace: Option<String>,
    #[serde(default)]
    pub android_compose: bool,
    /// Its native code links the NDK's shared C++ runtime (whisper.cpp, built by CMake): the
    /// app ships `libc++_shared.so` beside its library.
    #[serde(default)]
    pub android_cxx_shared: bool,
    /// Called with the Application at startup.
    pub android_install: Option<String>,
    /// Manifest placeholder → key in the capability's twinui.toml section.
    #[serde(default)]
    pub android_placeholders: BTreeMap<String, String>,
    /// App resource (`string/<name>` or `bool/<name>`) → key in the capability's twinui.toml
    /// section, for XML a manifest placeholder can't reach (an accessibility service's
    /// `res/xml`). The app's value overrides the capability module's resource of that name.
    #[serde(default)]
    pub android_resources: BTreeMap<String, String>,
    /// Optional `true`/`false` key in the capability's twinui.toml section → app resources
    /// (`string/<name>`, `bool/<name>`) written with these raw values when it's true (`@null`,
    /// `true`): a switch the capability's `res/xml` or adapter reads. Absent or false writes
    /// nothing, and the module's own resources stay.
    #[serde(default)]
    pub android_resources_if: BTreeMap<String, BTreeMap<String, String>>,
    /// Drawable → optional key in the capability's twinui.toml section naming a file in the app
    /// crate (`assets/notification.xml`): the app's picture in place of the module's drawable of
    /// that name (a notification's small icon). Absent, the module's stays.
    #[serde(default)]
    pub android_drawables: BTreeMap<String, String>,
    #[serde(default)]
    pub android_dependencies: Vec<String>,
    /// Maven repositories (URLs) its dependencies come from, besides Google's and Maven Central.
    #[serde(default)]
    pub android_repositories: Vec<String>,
    /// What goes into the app only with one of the crate's features on: feature → what.
    #[serde(default)]
    pub android_features: BTreeMap<String, AndroidFeature>,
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
    /// What goes into the iOS app only with one of the crate's features on: feature → what.
    #[serde(default)]
    pub ios_features: BTreeMap<String, IosFeature>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct IosFeature {
    /// Info.plist key → key in the capability's twinui.toml section, as `ios-info`.
    #[serde(default)]
    pub info: BTreeMap<String, String>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
pub struct AndroidFeature {
    #[serde(default)]
    pub dependencies: Vec<String>,
    #[serde(default)]
    pub repositories: Vec<String>,
    /// Its android/network-security.xml goes into the config the CLI writes for pins.
    #[serde(default)]
    pub network_security: bool,
    /// Permissions the app's manifest asks for (`android.permission.READ_CONTACTS`): what an API
    /// behind the feature needs, which an app without the feature doesn't ask for.
    #[serde(default)]
    pub permissions: Vec<String>,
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

    /// What its features on the app's side bring: an AAR's manifest, for one, is the app's manifest.
    fn android_features(&self) -> impl Iterator<Item = &AndroidFeature> {
        self.meta.android_features.iter().filter(|(feature, _)| self.features.contains(*feature)).map(|(_, wanted)| wanted)
    }

    /// Its Maven dependencies in this app.
    pub fn android_dependencies(&self) -> impl Iterator<Item = &String> {
        self.meta.android_dependencies.iter().chain(self.android_features().flat_map(|f| &f.dependencies))
    }

    /// The Maven repositories they come from.
    pub fn android_repositories(&self) -> impl Iterator<Item = &String> {
        self.meta.android_repositories.iter().chain(self.android_features().flat_map(|f| &f.repositories))
    }

    /// The permissions its features on the app's side ask for.
    pub fn android_permissions(&self) -> impl Iterator<Item = &String> {
        self.android_features().flat_map(|f| &f.permissions)
    }

    /// Info.plist keys it asks for, and the twinui.toml key of each: its own, then its features'.
    pub fn ios_info(&self) -> impl Iterator<Item = (&String, &String)> {
        let features = self.meta.ios_features.iter().filter(|(feature, _)| self.features.contains(*feature)).flat_map(|(_, f)| &f.info);
        self.meta.ios_info.iter().chain(features)
    }

    /// Whether its android/network-security.xml goes into the app's: only for a feature that needs it.
    pub fn adds_network_security(&self) -> bool {
        self.android_features().any(|f| f.network_security)
    }
}

impl Project {
    pub fn load(dir: &Path) -> Result<Project, String> {
        let dir = dir.canonicalize().map_err(|e| format!("{}: {e}", dir.display()))?;
        let config_path = dir.join("twinui.toml");
        let config_text = std::fs::read_to_string(&config_path)
            .map_err(|e| format!("{}: {e} (an app needs a twinui.toml next to its Cargo.toml)", config_path.display()))?;
        let config: Config = toml::from_str(&config_text).map_err(|e| format!("{}: {e}", config_path.display()))?;
        check_id(&config.app.id)?;
        check_min_sdk(config.app.min_sdk).map_err(|e| format!("{}: {e}", config_path.display()))?;
        check_icon_background(&config.app).map_err(|e| format!("{}: {e}", config_path.display()))?;
        if config.app.start_in_background && config.app.start.is_none() {
            return Err(format!("{}: start-in-background = true, but there's no start to run", config_path.display()));
        }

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

        // Every package the app depends on, directly or not; not its tests' (a dev-dependency
        // on a capability, for its types in a fake, doesn't put it in the app).
        let deps: HashMap<&str, Vec<&str>> = metadata
            .resolve
            .nodes
            .iter()
            .map(|n| {
                let shipped = n.deps.iter().filter(|d| d.dep_kinds.is_empty() || d.dep_kinds.iter().any(|k| k.kind.as_deref() != Some("dev")));
                (n.id.as_str(), shipped.map(|d| d.pkg.as_str()).collect())
            })
            .collect();
        let mut seen = HashSet::new();
        let mut queue = VecDeque::from([app.id.as_str()]);
        while let Some(id) = queue.pop_front() {
            if seen.insert(id) {
                queue.extend(deps.get(id).into_iter().flatten());
            }
        }

        let mut features = app_features(&manifest)?;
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
                features: features.remove(&package.name).unwrap_or_default(),
            });
        }
        capabilities.sort_by(|a, b| (a.package != "twinui", &a.package).cmp(&(b.package != "twinui", &b.package)));
        if capabilities.first().is_none_or(|c| c.package != "twinui") {
            return Err("the app doesn't depend on twinui".into());
        }

        // The proc macro writes each screen's Rust from the app's twinui-dsl; this CLI writes its
        // Kotlin and Swift from its own. Different emitters give a model and views that don't
        // agree (names, change notifications), found at best by Gradle and at worst at run time.
        let dsl = metadata
            .packages
            .iter()
            .find(|p| p.name == "twinui-dsl" && seen.contains(p.id.as_str()))
            .map(Package::resolved)
            .ok_or("the app doesn't depend on twinui-dsl (through twinui)")?;
        let mut family: Vec<Resolved> = metadata
            .packages
            .iter()
            .filter(|p| seen.contains(p.id.as_str()) && (p.name == "twinui" || p.name.starts_with("twinui-")))
            .map(Package::resolved)
            .collect();
        family.sort_by(|a, b| (a.name != "twinui", &a.name).cmp(&(b.name != "twinui", &b.name)));
        let wanted = app.dependencies.iter().find(|d| d.name == "twinui").map(DepSpec::wanted);
        let mut uniffi: Vec<String> =
            metadata.packages.iter().filter(|p| p.name == "uniffi" && seen.contains(p.id.as_str())).map(|p| p.version.clone()).collect();
        uniffi.sort();
        uniffi.dedup();

        // A screen the CLI can't read may be one written for another twinui: say so.
        let screens = find_screens(&dir).map_err(|e| match version_problem(&dsl) {
            Some(problem) => format!("{e}\n(and: {problem})"),
            None => e,
        })?;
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
            dsl,
            catalog,
            family,
            wanted,
            uniffi,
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
            sources.push_str(&code_of(&std::fs::read_to_string(&file).unwrap_or_default()));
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

    /// A file in the app crate that a top-level key of twinui.toml names (`value`): None when
    /// it's absent, an error when it names no file.
    pub fn app_file(&self, key: &str, value: Option<&str>) -> Result<Option<PathBuf>, String> {
        let Some(relative) = value else { return Ok(None) };
        let path = self.dir.join(relative);
        if !path.is_file() {
            return Err(format!("twinui.toml {key} = \"{relative}\": no such file in {}", self.dir.display()));
        }
        Ok(Some(path))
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

    /// A `true`/`false` from a capability's section of twinui.toml, required.
    pub fn setting_bool(&self, capability: &Capability, key: &str, why: &str) -> Result<bool, String> {
        self.config
            .sections
            .get(&capability.meta.name)
            .and_then(|section| section.get(key))
            .and_then(|value| value.as_bool())
            .ok_or_else(|| format!("{} needs `{key} = true` or `false` under [{}] in twinui.toml: {why}", capability.package, capability.meta.name))
    }

    /// A `true`/`false` from a capability's section of twinui.toml, optional (absent is false).
    pub fn setting_switch(&self, capability: &Capability, key: &str, why: &str) -> Result<bool, String> {
        match self.config.sections.get(&capability.meta.name).and_then(|section| section.get(key)) {
            None => Ok(false),
            Some(value) => value.as_bool().ok_or_else(|| {
                format!("{}: `{key}` under [{}] in twinui.toml must be `true` or `false`: {why}", capability.package, capability.meta.name)
            }),
        }
    }

    /// A file in the app crate that a capability's section of twinui.toml names, optional: None
    /// when the key is absent, an error when it isn't a string or names no file.
    pub fn setting_file(&self, capability: &Capability, key: &str, why: &str) -> Result<Option<PathBuf>, String> {
        let Some(value) = self.config.sections.get(&capability.meta.name).and_then(|section| section.get(key)) else { return Ok(None) };
        let section = &capability.meta.name;
        let relative = value.as_str().ok_or_else(|| format!("twinui.toml [{section}] {key}: a path in the app crate (\"assets/…\"): {why}"))?;
        let path = self.dir.join(relative);
        if !path.is_file() {
            return Err(format!("twinui.toml [{section}] {key} = \"{relative}\": no such file in {}", self.dir.display()));
        }
        Ok(Some(path))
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

impl Project {
    /// Before generating: the CLI and the app's proc macro emit from the same twinui-dsl, and
    /// the app's twinui crates are one release.
    /// `TWINUI_ALLOW_MISMATCH=1` goes on anyway, with a warning.
    pub fn check_versions(&self) -> Result<(), String> {
        let Some(message) = version_problem(&self.dsl).or_else(|| family_problem(&self.family)) else { return Ok(()) };
        if std::env::var_os("TWINUI_ALLOW_MISMATCH").is_some() {
            eprintln!("twinui: warning: {message}");
            return Ok(());
        }
        Err(format!("{message}; TWINUI_ALLOW_MISMATCH=1 to go on anyway"))
    }
}

/// Whether the app's twinui-dsl differs from the CLI's: another version; for a path dependency
/// (a checkout), another directory; for a git dependency, when this CLI was itself installed
/// from git (`cargo install --git`), another commit.
pub fn version_problem(dsl: &Resolved) -> Option<String> {
    let cli = env!("CARGO_PKG_VERSION");
    let own = Path::new(env!("CARGO_MANIFEST_DIR")).join("../twinui-dsl");
    let own = own.canonicalize().unwrap_or(own);
    let problem = if dsl.version != cli {
        Some(format!("the app uses twinui {} and this is the twinui {cli} CLI", dsl.version))
    } else if Path::new(&dsl.source).is_dir() && own.is_dir() && Path::new(&dsl.source).canonicalize().ok().as_deref() != Some(own.as_path()) {
        Some(format!("the app's twinui is the checkout at {}, and this CLI was built from {}", dsl.source, own.display()))
    } else {
        match (git_commit(&dsl.source), checkout_commit(Path::new(env!("CARGO_MANIFEST_DIR")))) {
            (Some(app), Some(cli)) if !app.starts_with(cli) => {
                Some(format!("the app's twinui is commit {} and this CLI was installed from commit {cli}", &app[..app.len().min(7)]))
            }
            _ => None,
        }
    };
    let problem = problem?;
    Some(format!(
        "{problem}: the screens' Rust (the proc macro) and their Kotlin and Swift (this CLI) would come from different emitters. \
         Run the CLI that matches the app ({})",
        matching_cli(dsl)
    ))
}

/// The commit of a git source as cargo metadata writes it: `git+https://…?tag=v0.2.0#<sha>`.
fn git_commit(source: &str) -> Option<&str> {
    source.strip_prefix("git+")?.rsplit_once('#').map(|(_, sha)| sha)
}

/// The short commit of a crate cargo checked out from git: its directory is
/// `$CARGO_HOME/git/checkouts/<repo>-<hash>/<short sha>/crates/<crate>`.
fn checkout_commit(crate_dir: &Path) -> Option<&str> {
    let commit = crate_dir.parent()?.parent()?;
    let checkouts = commit.parent()?.parent()?;
    (checkouts.file_name()? == "checkouts" && checkouts.parent()?.file_name()? == "git").then(|| commit.file_name()?.to_str())?
}

/// How to get the CLI of the app's twinui, from where the app gets it.
fn matching_cli(dsl: &Resolved) -> String {
    if let Some(git) = dsl.source.strip_prefix("git+") {
        // git+https://github.com/…/twinui?tag=v0.2.0#<sha>
        let (url, query) = git.split('#').next().unwrap_or(git).split_once('?').unwrap_or((git, ""));
        let pin = query.split('&').find_map(|kv| kv.split_once('=')).map(|(k, v)| format!(" --{k} {v}")).unwrap_or_default();
        format!("`cargo install --locked --git {url}{pin} twinui-cli`")
    } else if Path::new(&dsl.source).is_dir() {
        "`cargo run -p twinui-cli` in the app's twinui checkout".into()
    } else {
        format!("`cargo install --locked twinui-cli --version ={}`", dsl.version)
    }
}

/// Twinui crates of more than one release in one app (a capability pinned to another tag than
/// twinui, or taken from another checkout): their Rust and their Kotlin/Swift adapters, or the
/// runtime's, may not agree.
pub fn family_problem(family: &[Resolved]) -> Option<String> {
    let twinui = family.iter().find(|r| r.name == "twinui")?;
    // A path dependency's crate is <checkout>/crates/<name>.
    let checkout = |r: &Resolved| Path::new(&r.source).parent().map(Path::to_path_buf);
    let odd: Vec<String> = family
        .iter()
        .filter(|r| {
            r.version != twinui.version
                || (r.source.starts_with("git+") && r.source != twinui.source)
                || (Path::new(&r.source).is_absolute() && Path::new(&twinui.source).is_absolute() && checkout(r) != checkout(twinui))
        })
        .map(|r| format!("{} {} ({})", r.name, r.version, r.source))
        .collect();
    (!odd.is_empty()).then(|| {
        format!(
            "twinui crates from more than one release: twinui {} ({}), but {}; take every twinui crate from the same tag (docs/versioning.md)",
            twinui.version,
            twinui.source,
            odd.join(", ")
        )
    })
}

/// More than one UniFFI in an app (its own code on another minor than twinui's): one library
/// can't carry two sets of scaffolding, and its bindings come from one generator.
pub fn uniffi_problem(versions: &[String]) -> Option<String> {
    (versions.len() > 1).then(|| {
        format!("UniFFI {} in one app: put the app's uniffi on twinui's minor version (`uniffi = \"0.33\"` for twinui's 0.33.x)", versions.join(" and "))
    })
}

/// A git tag that names a release (`v0.2.0`) whose crates say another version: a tag put on the
/// wrong commit.
pub fn tag_problem(wanted: &Wanted, version: &str) -> Option<String> {
    let tag = wanted.tag.as_deref()?;
    let release = tag.strip_prefix('v')?;
    (release.split('.').count() == 3 && release != version)
        .then(|| format!("the app pins tag {tag}, but twinui there is version {version}: the tag isn't a twinui release"))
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
    version: String,
    /// None for a path dependency; "registry+…" or "git+…" otherwise.
    source: Option<String>,
    manifest_path: String,
    targets: Vec<Target>,
    metadata: Option<serde_json::Value>,
    #[serde(default)]
    dependencies: Vec<DepSpec>,
}

impl Package {
    fn resolved(&self) -> Resolved {
        Resolved {
            name: self.name.clone(),
            version: self.version.clone(),
            source: self.source.clone().unwrap_or_else(|| Path::new(&self.manifest_path).parent().unwrap().display().to_string()),
        }
    }
}

/// A dependency as the app's Cargo.toml writes it.
#[derive(Deserialize)]
struct DepSpec {
    name: String,
    /// "git+https://…?tag=v0.2.0" for a git dependency.
    source: Option<String>,
    req: String,
    path: Option<String>,
}

/// What an app asks for as `twinui`, from its Cargo.toml.
pub struct Wanted {
    /// "tag v0.2.0 of https://github.com/…/twinui", "version ^0.2", "the checkout at …".
    pub describe: String,
    pub tag: Option<String>,
}

impl DepSpec {
    fn wanted(&self) -> Wanted {
        let mut tag = None;
        let describe = match (&self.source, &self.path) {
            (Some(git), _) if git.starts_with("git+") => {
                let git = &git["git+".len()..];
                match git.split_once('?') {
                    Some((url, pin)) => {
                        tag = pin.strip_prefix("tag=").map(str::to_owned);
                        format!("{} of {url}", pin.replacen('=', " ", 1))
                    }
                    None => format!("the default branch of {git} (pin a tag: docs/versioning.md)"),
                }
            }
            (_, Some(path)) => format!("the checkout at {}", Path::new(path).parent().and_then(Path::parent).unwrap_or(Path::new(path)).display()),
            _ => format!("version {}", self.req),
        };
        Wanted { describe, tag }
    }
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
    #[serde(default)]
    dep_kinds: Vec<DepKind>,
}

/// `null` for a normal dependency, "dev" or "build".
#[derive(Deserialize)]
struct DepKind {
    kind: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dep(source: Option<&str>, path: Option<&str>, req: &str) -> DepSpec {
        DepSpec { name: "twinui".into(), source: source.map(Into::into), req: req.into(), path: path.map(Into::into) }
    }

    fn resolved(name: &str, version: &str, source: &str) -> Resolved {
        Resolved { name: name.into(), version: version.into(), source: source.into() }
    }

    #[test]
    fn what_the_app_asks_for() {
        let tag = dep(Some("git+https://github.com/o/twinui?tag=v0.2.0"), None, "*").wanted();
        assert_eq!(tag.describe, "tag v0.2.0 of https://github.com/o/twinui");
        assert_eq!(tag.tag.as_deref(), Some("v0.2.0"));
        let branch = dep(Some("git+https://github.com/o/twinui"), None, "*").wanted();
        assert!(branch.describe.starts_with("the default branch of https://github.com/o/twinui"), "{}", branch.describe);
        assert_eq!(dep(None, Some("/src/twinui/crates/twinui"), "*").wanted().describe, "the checkout at /src/twinui");
        assert_eq!(dep(None, None, "^0.2").wanted().describe, "version ^0.2");
    }

    /// `start-in-background` runs the app's start: without one it's a mistake, not a no-op.
    #[test]
    fn a_background_start_needs_a_start() {
        let dir = std::env::temp_dir().join(format!("twinui-background-start-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("twinui.toml"), "[app]\nid = \"com.example.app\"\nname = \"App\"\nversion = \"1.0\"\nbuild = 1\nroot = \"Home\"\nstart-in-background = true\n").unwrap();
        let error = Project::load(&dir).err().unwrap();
        assert!(error.ends_with("start-in-background = true, but there's no start to run"), "{error}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_tag_on_the_wrong_commit() {
        let wanted = Wanted { describe: String::new(), tag: Some("v0.2.0".into()) };
        assert_eq!(tag_problem(&wanted, "0.2.0"), None);
        assert!(tag_problem(&wanted, "0.1.0").unwrap().contains("isn't a twinui release"));
        let other = Wanted { describe: String::new(), tag: Some("before-the-rename".into()) };
        assert_eq!(tag_problem(&other, "0.1.0"), None);
    }

    #[test]
    fn the_crates_of_one_release() {
        let git = "git+https://github.com/o/twinui?tag=v0.2.0#abc";
        let one = [resolved("twinui", "0.2.0", git), resolved("twinui-links", "0.2.0", git)];
        assert!(family_problem(&one).is_none());
        let mixed = [resolved("twinui", "0.2.0", git), resolved("twinui-links", "0.2.0", "git+https://github.com/o/twinui?tag=v0.2.1#def")];
        assert!(family_problem(&mixed).unwrap().contains("twinui-links 0.2.0"));
        let checkouts = [resolved("twinui", "0.2.0", "/a/twinui/crates/twinui"), resolved("twinui-links", "0.2.0", "/b/twinui/crates/twinui-links")];
        assert!(family_problem(&checkouts).is_some());
        let checkout = [resolved("twinui", "0.2.0", "/a/twinui/crates/twinui"), resolved("twinui-links", "0.2.0", "/a/twinui/crates/twinui-links")];
        assert!(family_problem(&checkout).is_none());
    }

    /// The Android project takes what a crate declares only for its features: without
    /// `platform-verifier`, nothing of the verifier's reaches the app.
    #[test]
    fn a_feature_brings_what_it_declares() {
        let meta: CapabilityMeta = serde_json::from_value(serde_json::json!({
            "name": "http",
            "android-dependencies": ["always:a:1"],
            "android-repositories": ["https://always"],
            "android-features": { "verifier": { "dependencies": ["only:b:1"], "repositories": ["https://only"], "network-security": true } },
        }))
        .unwrap();
        let mut capability = Capability { package: "x".into(), crate_name: "x".into(), dir: PathBuf::new(), meta, features: HashSet::new() };
        assert!(!capability.adds_network_security());
        assert_eq!(capability.android_dependencies().collect::<Vec<_>>(), ["always:a:1"]);
        assert_eq!(capability.android_repositories().collect::<Vec<_>>(), ["https://always"]);
        capability.features.insert("verifier".into());
        assert!(capability.adds_network_security());
        assert_eq!(capability.android_dependencies().collect::<Vec<_>>(), ["always:a:1", "only:b:1"]);
        assert_eq!(capability.android_repositories().collect::<Vec<_>>(), ["https://always", "https://only"]);
    }

    #[test]
    fn features_as_cargo_tree_prints_them() {
        let tree = "feed v0.1.0 (/a/examples/feed)|default,http\ntwinui-http v0.1.0 (/a/crates/twinui-http)|platform-verifier,rust\nserde v1.0.0|\ntwinui-http v0.1.0 (/a/crates/twinui-http)|platform-verifier,rust (*)\nmacros v1.0.0 (proc-macro)|std\n";
        let features = parse_features(tree);
        assert_eq!(features["twinui-http"], HashSet::from(["platform-verifier".to_string(), "rust".to_string()]));
        assert!(features["serde"].is_empty());
        assert!(features["macros"].contains("std"));
    }

    #[test]
    fn an_id_is_an_app_id() {
        for good in ["com.example.app", "dev.twinui.notes", "a.b", "com.example.my_app2"] {
            assert_eq!(check_id(good), Ok(()), "{good}");
        }
        for bad in ["/home/me/project", "../../etc", "com/example/app", "com..app", ".com.example", "com.example.", "app", "", "com.1app", "com.example.my-app", "com.exa mple"] {
            assert!(check_id(bad).unwrap_err().contains("com.example.app"), "{bad}");
        }
    }

    #[test]
    fn min_sdk_is_24_at_the_lowest() {
        assert_eq!(check_min_sdk(24), Ok(()));
        assert_eq!(check_min_sdk(default_min_sdk()), Ok(()));
        assert_eq!(check_min_sdk(23), Err("min-sdk = 23, and twinui runs on API 24 and up: raise it".into()));
    }

    #[test]
    fn androids_icon_has_one_background() {
        let mut app: AppConfig = toml::from_str("id = \"com.example.app\"\nname = \"App\"\nversion = \"1.0\"\nbuild = 1\nroot = \"Home\"\n").unwrap();
        assert_eq!(check_icon_background(&app), Ok(()));
        app.icon_background = Some("#16574A".into());
        assert_eq!(check_icon_background(&app), Ok(()));
        app.android_icon_background = Some("assets/back.png".into());
        assert_eq!(
            check_icon_background(&app),
            Err("icon-background = \"#16574A\" and android-icon-background = \"assets/back.png\": the icon has one background, a color or an image: remove one".into())
        );
        app.icon_background = None;
        assert_eq!(check_icon_background(&app), Ok(()));
    }

    #[test]
    fn one_uniffi() {
        assert_eq!(uniffi_problem(&["0.33.0".into()]), None);
        assert!(uniffi_problem(&["0.32.2".into(), "0.33.0".into()]).unwrap().contains("0.32.2 and 0.33.0"));
    }

    #[test]
    fn the_commit_a_cli_was_installed_from() {
        assert_eq!(git_commit("git+https://github.com/o/twinui?tag=v0.2.0#0123abcd"), Some("0123abcd"));
        assert_eq!(git_commit("registry+https://github.com/rust-lang/crates.io-index"), None);
        let installed = Path::new("/home/u/.cargo/git/checkouts/twinui-6f17d22bba15001f/0123abc/crates/twinui-cli");
        assert_eq!(checkout_commit(installed), Some("0123abc"));
        assert_eq!(checkout_commit(Path::new("/home/u/src/twinui/crates/twinui-cli")), None);
        let dsl = resolved("twinui-dsl", "0.2.0", "git+https://github.com/o/twinui?tag=v0.2.0#0123abcd");
        assert_eq!(matching_cli(&dsl), "`cargo install --locked --git https://github.com/o/twinui --tag v0.2.0 twinui-cli`");
    }
}

#[cfg(test)]
mod code_of_tests {
    #[test]
    fn a_comment_declares_nothing() {
        let code = super::code_of("// fun Old(\n/* fun Older(\n */ fun New(a: Int) {} // end\nfun Last(");
        assert!(!code.contains("Old"), "{code}");
        assert!(code.contains("fun New(a: Int)") && code.contains("fun Last("), "{code}");
    }
}
