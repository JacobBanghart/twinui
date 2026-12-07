//! `twinui new <dir>`: a starter app that builds and runs on both platforms as it is. Two screens
//! (a list, and a detail screen opened with a route parameter), a component, a theme with light
//! and dark colors, a translation catalog, an icon, model tests, a Maestro flow and a README, from
//! templates/new/. Its twinui is pinned the way an app outside this repository takes it: a git
//! dependency at the commit this CLI was built from (or `--rev`, `--tag`), or a checkout
//! (`--path`, for working on twinui and an app together).

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::util::write;

pub const USAGE: &str = "usage: twinui new <dir> [--name \"My App\"] [--id com.example.myapp] [--rev <commit> | --tag <tag> | --path <twinui checkout>]";

/// Where twinui is.
pub const REPOSITORY: &str = "https://github.com/JacobBanghart/twinui";

/// twinui's UniFFI, which the app's must be exactly (one library, one set of bindings). A test
/// holds it to the workspace's.
pub const UNIFFI: &str = "0.33.0";

/// The template, as written into the app: (path, content). `__NAME__` and the rest are filled in.
const TEMPLATE: &[(&str, &str)] = &[
    ("Cargo.toml", include_str!("../templates/new/Cargo.toml.in")),
    ("twinui.toml", include_str!("../templates/new/twinui.toml.in")),
    ("theme.toml", include_str!("../templates/new/theme.toml")),
    ("mise.toml", include_str!("../templates/new/mise.toml.in")),
    (".cargo/config.toml", include_str!("../templates/new/cargo-config.toml")),
    (".gitignore", include_str!("../templates/new/gitignore")),
    ("README.md", include_str!("../templates/new/README.md")),
    ("src/lib.rs", include_str!("../templates/new/src/lib.rs")),
    ("src/components.rs", include_str!("../templates/new/src/components.rs")),
    ("i18n/locales/en/app.json", include_str!("../templates/new/i18n/locales/en/app.json")),
    ("tests/model.rs", include_str!("../templates/new/tests/model.rs")),
    ("flows/places.yaml", include_str!("../templates/new/flows/places.yaml")),
];

/// The icon's background, and the color behind it on Android (twinui.toml's `icon-background`):
/// the theme's `teal.800`.
const ICON_BACKGROUND: [u8; 3] = [0x16, 0x57, 0x4A];

/// What the app takes twinui from.
#[derive(Clone, Debug, PartialEq)]
pub enum Twinui {
    /// The repository at a commit.
    Rev(String),
    /// The repository at a release tag.
    Tag(String),
    /// A checkout, by its root.
    Path(PathBuf),
}

/// The app to make.
#[derive(Debug)]
pub struct Starter {
    /// The Cargo package: the directory's name.
    pub package: String,
    pub name: String,
    pub id: String,
    pub twinui: Twinui,
}

impl Starter {
    /// The library: `lib<lib>.so`, `lib<lib>.a`, UniFFI's crate name.
    pub fn lib(&self) -> String {
        self.package.replace('-', "_")
    }
}

pub fn run(args: impl Iterator<Item = String>) -> Result<(), String> {
    let (dir, starter) = parse(args)?;
    create(&dir, &starter)?;
    let pin = match &starter.twinui {
        Twinui::Rev(rev) => format!("twinui at commit {}", &rev[..rev.len().min(12)]),
        Twinui::Tag(tag) => format!("twinui {tag}"),
        Twinui::Path(path) => format!("twinui from the checkout at {}", path.display()),
    };
    eprintln!("twinui: created {}: {} ({}), on {pin}", dir.display(), starter.name, starter.id);
    if matches!(&starter.twinui, Twinui::Rev(rev) if own_commit().as_ref() == Some(rev)) {
        eprintln!("twinui: that's the commit this CLI was built from; cargo fetches it from {REPOSITORY}, so it must be pushed there");
    }
    eprintln!("next:\n  cd {}\n  twinui doctor\n  twinui run android      # or, on a Mac: twinui run ios\n  maestro test flows/places.yaml", dir.display());
    Ok(())
}

fn parse(mut args: impl Iterator<Item = String>) -> Result<(PathBuf, Starter), String> {
    let (mut dir, mut name, mut id, mut twinui) = (None, None, None, None);
    while let Some(arg) = args.next() {
        if !arg.starts_with("--") {
            if dir.replace(PathBuf::from(&arg)).is_some() {
                return Err(format!("one directory, not two\n{USAGE}"));
            }
            continue;
        }
        let value = args.next().ok_or_else(|| format!("{arg} needs a value\n{USAGE}"))?;
        let pin = match arg.as_str() {
            "--name" => {
                name = Some(value);
                continue;
            }
            "--id" => {
                id = Some(value);
                continue;
            }
            "--rev" => Twinui::Rev(value),
            "--tag" => Twinui::Tag(value),
            "--path" => {
                let checkout = Path::new(&value).canonicalize().map_err(|e| format!("--path {value}: {e}"))?;
                if !checkout.join("crates/twinui/Cargo.toml").is_file() {
                    return Err(format!("--path {value}: not a twinui checkout (no crates/twinui/Cargo.toml)"));
                }
                Twinui::Path(checkout)
            }
            _ => return Err(format!("unknown option {arg}\n{USAGE}")),
        };
        if twinui.replace(pin).is_some() {
            return Err(format!("one of --rev, --tag and --path\n{USAGE}"));
        }
    }
    let dir = dir.ok_or_else(|| USAGE.to_string())?;
    let twinui = match twinui {
        Some(twinui) => twinui,
        None => Twinui::Rev(own_commit().ok_or_else(|| {
            format!(
                "which twinui commit is this CLI? Its source ({}) isn't a git checkout: say which with --rev <commit> or --tag <tag>, or --path <a twinui checkout>",
                env!("CARGO_MANIFEST_DIR")
            )
        })?),
    };
    let starter = starter(&dir, name, id, twinui)?;
    Ok((dir, starter))
}

/// The app for `dir`, with what was given and defaults from the directory's name for the rest,
/// checked.
pub fn starter(dir: &Path, name: Option<String>, id: Option<String>, twinui: Twinui) -> Result<Starter, String> {
    let base = dir.file_name().and_then(|n| n.to_str()).ok_or_else(|| format!("{}: give the app a directory of its own", dir.display()))?;
    let package = package_name(base)?;
    let name = name.unwrap_or_else(|| display_name(&package));
    check_name(&name)?;
    let id = id.unwrap_or_else(|| format!("com.example.{}", package.replace(['-', '_'], "")));
    check_id(&id)?;
    Ok(Starter { package, name, id, twinui })
}

/// The Cargo package for a directory: its name, lowercased.
fn package_name(base: &str) -> Result<String, String> {
    let package = base.to_ascii_lowercase();
    let valid = package.starts_with(|c: char| c.is_ascii_lowercase())
        && package.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    if !valid {
        return Err(format!(
            "`{base}` can't name the app's crate: name its directory with a letter, then letters, digits, `-` or `_` (my-app)"
        ));
    }
    // The crate's own name can't be one it depends on, a Rust keyword or a library Rust has.
    let lib = package.replace('-', "_");
    if RESERVED.contains(&lib.as_str()) || lib.starts_with("twinui") || lib == "uniffi" {
        return Err(format!("`{base}` can't name the app's crate: it's taken (by Rust, twinui or UniFFI); call the directory something else"));
    }
    Ok(package)
}

/// Rust's keywords and its own crates, which a crate can't be called.
const RESERVED: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern", "false", "fn", "for", "gen", "if", "impl", "in", "let",
    "loop", "match", "mod", "move", "mut", "pub", "ref", "return", "self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
    "where", "while", "abstract", "become", "box", "do", "final", "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
    "std", "core", "alloc", "proc_macro", "test",
];

/// `my-app` → `My App`.
fn display_name(package: &str) -> String {
    package
        .split(['-', '_'])
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut chars = word.chars();
            chars.next().map(|first| first.to_ascii_uppercase().to_string() + chars.as_str()).unwrap_or_default()
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// The name under the icon: words on one line.
fn check_name(name: &str) -> Result<(), String> {
    if name.trim().is_empty() || name.trim() != name || name.chars().any(char::is_control) || name.chars().count() > 50 {
        return Err(format!("--name {name:?}: the name under the icon is words on one line, without spaces around them, 50 characters at most (\"My App\")"));
    }
    Ok(())
}

/// Stricter than twinui.toml's check (project.rs): what both stores take. iOS's bundle ids have no
/// `_`, and Android's package parts can't be Java keywords (`com.example.new`).
fn check_id(id: &str) -> Result<(), String> {
    let explain = format!("--id {id}: an app id is the Android application id and the iOS bundle id, written like com.example.myapp: at least two parts, each a letter, then letters or digits");
    let parts: Vec<&str> = id.split('.').collect();
    let valid = |part: &&str| part.starts_with(|c: char| c.is_ascii_alphabetic()) && part.chars().all(|c| c.is_ascii_alphanumeric());
    if parts.len() < 2 || !parts.iter().all(valid) {
        return Err(explain);
    }
    if let Some(keyword) = parts.iter().find(|part| JAVA_KEYWORDS.contains(part)) {
        return Err(format!("{explain}; `{keyword}` is a Java keyword, which Android's package can't have"));
    }
    Ok(())
}

const JAVA_KEYWORDS: &[&str] = &[
    "abstract", "assert", "boolean", "break", "byte", "case", "catch", "char", "class", "const", "continue", "default", "do", "double", "else", "enum",
    "extends", "final", "finally", "float", "for", "goto", "if", "implements", "import", "instanceof", "int", "interface", "long", "native", "new",
    "package", "private", "protected", "public", "return", "short", "static", "strictfp", "super", "switch", "synchronized", "this", "throw", "throws",
    "transient", "try", "void", "volatile", "while", "true", "false", "null",
];

/// The commit this CLI was built from: its source's, a checkout or the one `cargo install --git`
/// made (which keeps its .git).
fn own_commit() -> Option<String> {
    let output = Command::new("git").args(["-C", env!("CARGO_MANIFEST_DIR"), "rev-parse", "HEAD"]).output().ok()?;
    let commit = String::from_utf8(output.stdout).ok()?.trim().to_owned();
    (output.status.success() && commit.len() == 40).then_some(commit)
}

/// Writes the app into `dir`, which must be empty or not there yet.
pub fn create(dir: &Path, starter: &Starter) -> Result<(), String> {
    if let Ok(mut entries) = std::fs::read_dir(dir) {
        if entries.next().is_some() {
            return Err(format!("{} isn't empty: twinui new makes an app in a new directory", dir.display()));
        }
    } else if dir.exists() {
        return Err(format!("{} isn't a directory", dir.display()));
    }
    for (path, content) in files(starter) {
        write(&dir.join(path), content)?;
    }
    Ok(())
}

/// Every file of the app, filled in.
pub fn files(starter: &Starter) -> Vec<(String, Vec<u8>)> {
    let mut files: Vec<(String, Vec<u8>)> = texts(starter).into_iter().map(|(path, text)| (path, text.into_bytes())).collect();
    files.push(("assets/icon.png".into(), icon()));
    files
}

/// The template's files, filled in.
fn texts(starter: &Starter) -> Vec<(String, String)> {
    let name_toml = toml::Value::String(starter.name.clone()).to_string();
    let [r, g, b] = ICON_BACKGROUND;
    let fill = |text: &str| {
        text.replace("__TWINUI__", &dependency(&starter.twinui))
            .replace("__UNIFFI__", UNIFFI)
            .replace("__PACKAGE__", &starter.package)
            .replace("__LIB__", &starter.lib())
            .replace("__NAME_TOML__", &name_toml)
            .replace("__NAME__", &starter.name)
            .replace("__ID__", &starter.id)
            .replace("__ICON_BACKGROUND__", &format!("#{r:02X}{g:02X}{b:02X}"))
            .replace("__DOCS__", &docs(&starter.twinui))
    };
    TEMPLATE.iter().map(|(path, text)| (path.to_string(), fill(text))).collect()
}

/// The `twinui = …` lines of the app's Cargo.toml, with what they mean, and a capability from the
/// same place, commented out.
fn dependency(twinui: &Twinui) -> String {
    let why = match twinui {
        Twinui::Rev(rev) => format!(
            "# twinui from its repository, at one commit. Every twinui crate comes from the same one, and so\n\
             # does the twinui CLI (cargo install --locked --git {REPOSITORY} --rev {rev} twinui-cli):\n\
             # `twinui doctor` and every build check that. Moving to another twinui is changing the rev on\n\
             # every twinui line and installing that commit's CLI. The repository is private for now, so\n\
             # cargo needs read access to it (.cargo/config.toml)."
        ),
        Twinui::Tag(tag) => format!(
            "# twinui from its repository, at a release. Every twinui crate comes from the same one, and so\n\
             # does the twinui CLI (cargo install --locked --git {REPOSITORY} --tag {tag} twinui-cli):\n\
             # `twinui doctor` and every build check that. Upgrading: twinui's docs/upgrading.md. The\n\
             # repository is private for now, so cargo needs read access to it (.cargo/config.toml)."
        ),
        Twinui::Path(_) => "# twinui from a checkout, for working on twinui and this app together. The twinui CLI must be\n\
             # that checkout's (`cargo run -p twinui-cli -- …` there): `twinui doctor` and every build check\n\
             # that."
            .to_string(),
    };
    format!(
        "{why}\ntwinui = {}\n# A capability comes from the same place (twinui's docs/getting-started.md, \"Add a capability\"):\n# twinui-links = {}",
        spec(twinui, "twinui"),
        spec(twinui, "twinui-links")
    )
}

/// twinui's docs on GitHub, as of the twinui the app pins (a checkout's: the default branch's).
fn docs(twinui: &Twinui) -> String {
    let at = match twinui {
        Twinui::Rev(rev) => rev.as_str(),
        Twinui::Tag(tag) => tag.as_str(),
        Twinui::Path(_) => "main",
    };
    format!("{REPOSITORY}/blob/{at}/docs")
}

/// Where the twinui crate `name` comes from, as an inline table.
fn spec(twinui: &Twinui, name: &str) -> String {
    match twinui {
        Twinui::Rev(rev) => format!("{{ git = \"{REPOSITORY}\", rev = \"{rev}\" }}"),
        Twinui::Tag(tag) => format!("{{ git = \"{REPOSITORY}\", tag = \"{tag}\" }}"),
        Twinui::Path(checkout) => format!("{{ path = {} }}", toml::Value::String(checkout.join("crates").join(name).display().to_string())),
    }
}

/// The icon: two overlapping circles, the twins, on the theme's dark teal; 1024 px and opaque, as
/// twinui asks, and inside the middle two thirds, which every launcher's mask keeps.
fn icon() -> Vec<u8> {
    const SIZE: u32 = 1024;
    let circles: [((f32, f32), f32, [u8; 3]); 2] = [((416.0, 512.0), 200.0, [0xE7, 0xF5, 0xF1]), ((608.0, 512.0), 200.0, [0x6C, 0xC7, 0xAE])];
    let image = image::RgbImage::from_fn(SIZE, SIZE, |x, y| {
        let mut color = ICON_BACKGROUND.map(f32::from);
        for ((cx, cy), radius, paint) in circles {
            let (dx, dy) = (x as f32 + 0.5 - cx, y as f32 + 0.5 - cy);
            // Anti-aliased edge: coverage over about a pixel; the second circle is see-through
            // where it overlaps the first.
            let coverage = (radius - (dx * dx + dy * dy).sqrt() + 0.5).clamp(0.0, 1.0) * if cx > 512.0 { 0.85 } else { 1.0 };
            for (c, p) in color.iter_mut().zip(paint) {
                *c += (f32::from(p) - *c) * coverage;
            }
        }
        image::Rgb(color.map(|c| c.round() as u8))
    });
    let mut png = Vec::new();
    image::DynamicImage::ImageRgb8(image)
        .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
        .expect("a PNG in memory");
    png
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rev() -> Twinui {
        Twinui::Rev("d3941a89de7d09e257ab6ff99e97ad444c97c930".into())
    }

    fn file(starter: &Starter, path: &str) -> String {
        texts(starter).into_iter().find(|(p, _)| p == path).unwrap().1
    }

    /// The directory names the crate; the name and the id follow from it unless given.
    #[test]
    fn defaults_from_the_directory() {
        let starter = starter(Path::new("/tmp/apps/my-app"), None, None, rev()).unwrap();
        assert_eq!((starter.package.as_str(), starter.lib().as_str()), ("my-app", "my_app"));
        assert_eq!(starter.name, "My App");
        assert_eq!(starter.id, "com.example.myapp");
        let starter = starter_of("Places", Some("Places Near Me"), Some("org.acme.places"));
        assert_eq!((starter.package.as_str(), starter.name.as_str(), starter.id.as_str()), ("places", "Places Near Me", "org.acme.places"));
    }

    fn starter_of(dir: &str, name: Option<&str>, id: Option<&str>) -> Starter {
        starter(Path::new(dir), name.map(str::to_owned), id.map(str::to_owned), rev()).unwrap()
    }

    fn error_of(dir: &str, name: Option<&str>, id: Option<&str>) -> String {
        starter(Path::new(dir), name.map(str::to_owned), id.map(str::to_owned), rev()).unwrap_err()
    }

    /// What one store or the other would refuse is refused here, saying why.
    #[test]
    fn ids_both_stores_take() {
        assert!(error_of("app", None, Some("myapp")).contains("at least two parts"));
        assert!(error_of("app", None, Some("com.example.my_app")).contains("letters or digits"));
        assert!(error_of("app", None, Some("com.example.2app")).contains("each a letter"));
        assert!(error_of("app", None, Some("com.example.my-app")).contains("letters or digits"));
        assert!(error_of("app", None, Some("com..app")).contains("at least two parts"));
        assert!(error_of("app", None, Some("com.example.new")).contains("`new` is a Java keyword"));
        assert_eq!(starter_of("app", None, Some("dev.Example.App2")).id, "dev.Example.App2");
    }

    #[test]
    fn names_on_one_line() {
        assert!(error_of("app", Some(""), None).contains("words on one line"));
        assert!(error_of("app", Some(" App"), None).contains("without spaces around"));
        assert!(error_of("app", Some("Two\nlines"), None).contains("words on one line"));
        assert!(error_of("app", Some(&"x".repeat(51)), None).contains("50 characters at most"));
        // Anything else is words: quotes and all go into twinui.toml escaped.
        let starter = starter_of("app", Some("Jo's \"Café\" & Co"), None);
        let config: crate::project::Config = toml::from_str(&file(&starter, "twinui.toml")).unwrap();
        assert!(matches!(config.app.name, crate::project::Words::Text(name) if name == "Jo's \"Café\" & Co"));
    }

    #[test]
    fn crate_names() {
        assert!(error_of("/tmp/2fast", None, None).contains("name its directory with a letter"));
        assert!(error_of("/tmp/my app", None, None).contains("name its directory with a letter"));
        assert!(error_of("/tmp/test", None, None).contains("it's taken"));
        assert!(error_of("/tmp/twinui-app", None, None).contains("it's taken"));
        assert!(error_of("/tmp/match", None, None).contains("it's taken"));
        assert!(error_of("/", None, None).contains("a directory of its own"));
        assert_eq!(starter_of("/tmp/MyApp", None, None).package, "myapp");
    }

    /// Every placeholder is filled, and what twinui reads parses as twinui reads it.
    #[test]
    fn the_files_are_filled_in() {
        let starter = starter_of("/tmp/my-app", None, None);
        for (path, text) in texts(&starter) {
            assert!(!text.contains("__"), "{path} has a placeholder left:\n{text}");
        }
        let config: crate::project::Config = toml::from_str(&file(&starter, "twinui.toml")).unwrap();
        assert_eq!((config.app.id.as_str(), config.app.root.as_str(), config.app.icon_background.as_str()), ("com.example.myapp", "Home", "#16574A"));
        assert!(config.app.restore_navigation && config.app.start.as_deref() == Some("start"));
        assert!(file(&starter, "flows/places.yaml").contains("appId: com.example.myapp\n"));
        assert!(file(&starter, "tests/model.rs").contains("use my_app::{"));
        assert!(file(&starter, "README.md").starts_with("# My App\n"));
        assert!(file(&starter, "README.md").contains(&format!("({REPOSITORY}/blob/d3941a89de7d09e257ab6ff99e97ad444c97c930/docs/getting-started.md)")));
    }

    /// The pin as an outside app writes it: a git dependency at a commit or a tag, with the same
    /// line for a capability, commented out; or a checkout's crates by path.
    #[test]
    fn twinui_pinned_as_an_outside_app_pins_it() {
        let dependencies = |twinui: Twinui| {
            let starter = Starter { twinui, ..starter_of("/tmp/my-app", None, None) };
            let manifest: toml::Table = toml::from_str(&file(&starter, "Cargo.toml")).unwrap();
            assert_eq!(manifest["package"]["name"].as_str(), Some("my-app"));
            assert_eq!(manifest["lib"]["crate-type"].as_array().unwrap().len(), 3);
            assert!(manifest.contains_key("workspace"));
            let dependencies = manifest["dependencies"].as_table().unwrap().clone();
            assert_eq!(dependencies["uniffi"].as_str(), Some("=0.33.0"));
            (dependencies["twinui"].as_table().unwrap().clone(), file(&starter, "Cargo.toml"))
        };
        let (twinui, text) = dependencies(rev());
        assert_eq!(twinui["git"].as_str(), Some(REPOSITORY));
        assert_eq!(twinui["rev"].as_str(), Some("d3941a89de7d09e257ab6ff99e97ad444c97c930"));
        assert!(text.contains("--rev d3941a89de7d09e257ab6ff99e97ad444c97c930 twinui-cli"));
        assert!(text.contains(&format!("# twinui-links = {{ git = \"{REPOSITORY}\", rev = \"d3941a89de7d09e257ab6ff99e97ad444c97c930\" }}")));
        let (twinui, _) = dependencies(Twinui::Tag("v0.2.0".into()));
        assert_eq!((twinui["git"].as_str(), twinui["tag"].as_str()), (Some(REPOSITORY), Some("v0.2.0")));
        let (twinui, text) = dependencies(Twinui::Path("/src/twinui".into()));
        assert_eq!(twinui["path"].as_str(), Some("/src/twinui/crates/twinui"));
        assert!(text.contains("# twinui-links = { path = \"/src/twinui/crates/twinui-links\" }"));
    }

    /// The app's UniFFI and toolchain are twinui's own, kept in step with the workspace.
    #[test]
    fn pins_match_the_workspace() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let workspace: toml::Table = toml::from_str(&std::fs::read_to_string(root.join("Cargo.toml")).unwrap()).unwrap();
        assert_eq!(workspace["workspace"]["dependencies"]["uniffi"].as_str(), Some(UNIFFI));
        let tools = |text: &str| text.parse::<toml::Table>().unwrap()["tools"].as_table().unwrap().clone();
        let mut app = tools(&file(&starter_of("/tmp/my-app", None, None), "mise.toml"));
        assert_eq!(app.remove("maestro").and_then(|v| v.as_str().map(str::to_owned)).as_deref(), Some("cli-2.11.0"));
        let mut workspace = tools(&std::fs::read_to_string(root.join("mise.toml")).unwrap());
        // CMake builds twinui-whisper's whisper.cpp: an app that uses it adds it (its reference page).
        workspace.remove("cmake");
        assert_eq!(app, workspace);
    }

    #[test]
    fn the_icon_is_what_twinui_asks_for() {
        let png = image::load_from_memory(&icon()).unwrap();
        assert_eq!((png.width(), png.height()), (1024, 1024));
        assert!(!png.color().has_alpha());
        assert_eq!(png.to_rgb8().get_pixel(0, 0).0, ICON_BACKGROUND);
    }

    #[test]
    fn options() {
        let parse = |args: &[&str]| parse(args.iter().map(|a| a.to_string()));
        let (dir, starter) = parse(&["/tmp/x/notes", "--name", "Notes", "--tag", "v0.2.0"]).unwrap();
        assert_eq!((dir, starter.name.as_str(), starter.twinui), (PathBuf::from("/tmp/x/notes"), "Notes", Twinui::Tag("v0.2.0".into())));
        assert!(parse(&["a", "b"]).unwrap_err().starts_with("one directory, not two"));
        assert!(parse(&["a", "--rev", "abc", "--tag", "v1"]).unwrap_err().starts_with("one of --rev, --tag and --path"));
        assert!(parse(&["a", "--name"]).unwrap_err().starts_with("--name needs a value"));
        assert!(parse(&["a", "--colour", "x"]).unwrap_err().starts_with("unknown option --colour"));
        assert!(parse(&["--rev", "abc"]).unwrap_err().starts_with("usage: twinui new"));
        assert!(parse(&["a", "--path", "/"]).unwrap_err().contains("not a twinui checkout"));
        let checkout = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap();
        let (_, starter) = parse(&["a", "--path", checkout.to_str().unwrap()]).unwrap();
        assert_eq!(starter.twinui, Twinui::Path(checkout));
    }

    #[test]
    fn only_into_an_empty_directory() {
        let dir = std::env::temp_dir().join(format!("twinui-new-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("taken")).unwrap();
        std::fs::write(dir.join("taken/notes.txt"), "mine").unwrap();
        std::fs::create_dir_all(dir.join("empty")).unwrap();
        std::fs::write(dir.join("file"), "").unwrap();
        let starter = starter_of("/tmp/my-app", None, None);
        assert!(create(&dir.join("taken"), &starter).unwrap_err().ends_with("isn't empty: twinui new makes an app in a new directory"));
        assert_eq!(std::fs::read_to_string(dir.join("taken/notes.txt")).unwrap(), "mine");
        assert!(create(&dir.join("file"), &starter).unwrap_err().ends_with("isn't a directory"));
        create(&dir.join("empty"), &starter).unwrap();
        create(&dir.join("new/deeper"), &starter).unwrap();
        assert!(dir.join("new/deeper/src/lib.rs").is_file() && dir.join("empty/assets/icon.png").is_file());
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
