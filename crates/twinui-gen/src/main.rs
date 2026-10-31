//! twinui-gen: finds every `screen!` in a crate's sources and writes its SwiftUI and Compose,
//! plus the small native runtime they use (TwinCanvas and friends).
//!
//!   twinui-gen --src <crate>/src [--swift <dir>]
//!              [--kotlin <dir> --kotlin-package <pkg> --bindings-package <pkg> --library <name>]
//!
//! The proc macro has already checked the screens when the crate compiled; this runs the same
//! checker, so it fails on the same errors.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use syn::visit::Visit;
use twinui_dsl::KotlinOptions;

const SWIFT_RUNTIME: &str = include_str!("../runtime/TwinRuntime.swift");
const KOTLIN_RUNTIME: &str = include_str!("../runtime/TwinRuntime.kt");

struct Options {
    src: PathBuf,
    swift: Option<PathBuf>,
    kotlin: Option<(PathBuf, KotlinOptions)>,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("twinui-gen: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let options = parse_args(std::env::args().skip(1).collect())?;
    let mut files = Vec::new();
    collect_rust_files(&options.src, &mut files).map_err(|e| format!("{}: {e}", options.src.display()))?;
    files.sort();

    let mut screens = Vec::new();
    for file in &files {
        let source = std::fs::read_to_string(file).map_err(|e| format!("{}: {e}", file.display()))?;
        let syntax = syn::parse_file(&source).map_err(|e| format!("{}: {e}", file.display()))?;
        let mut finder = ScreenFinder::default();
        finder.visit_file(&syntax);
        for tokens in finder.screens {
            let screen = twinui_dsl::parse_screen(tokens, None).map_err(|e| format!("{}: {e}", file.display()))?;
            screens.push(screen);
        }
    }
    if screens.is_empty() {
        return Err(format!("no screen! in {}", options.src.display()));
    }

    if let Some(dir) = &options.swift {
        write(&dir.join("TwinRuntime.swift"), SWIFT_RUNTIME)?;
        for screen in &screens {
            write(&dir.join(format!("{}Screen.swift", screen.name)), &twinui_dsl::swift::emit(screen))?;
        }
    }
    if let Some((dir, kotlin)) = &options.kotlin {
        write(&dir.join("dev/twinui/runtime/TwinRuntime.kt"), KOTLIN_RUNTIME)?;
        let package_dir = dir.join(kotlin.package.replace('.', "/"));
        for screen in &screens {
            write(&package_dir.join(format!("{}Screen.kt", screen.name)), &twinui_dsl::kotlin::emit(screen, kotlin))?;
        }
    }
    let names: Vec<_> = screens.iter().map(|s| s.name.to_string()).collect();
    eprintln!("twinui-gen: {} screen(s): {}", names.len(), names.join(", "));
    Ok(())
}

/// `screen! { … }` at item level, as a bare or path-qualified macro (`twinui::screen!`).
#[derive(Default)]
struct ScreenFinder {
    screens: Vec<proc_macro2::TokenStream>,
}

impl<'ast> Visit<'ast> for ScreenFinder {
    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        if item.mac.path.segments.last().is_some_and(|s| s.ident == "screen") {
            self.screens.push(item.mac.tokens.clone());
        }
    }
}

fn collect_rust_files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_rust_files(&path, out)?;
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
    Ok(())
}

/// Writes only when the content changed, so Gradle and Xcode don't recompile for nothing.
fn write(path: &Path, content: &str) -> Result<(), String> {
    if std::fs::read_to_string(path).is_ok_and(|old| old == content) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, content).map_err(|e| format!("{}: {e}", path.display()))
}

fn parse_args(args: Vec<String>) -> Result<Options, String> {
    let usage = "usage: twinui-gen --src <dir> [--swift <dir>] [--kotlin <dir> --kotlin-package <pkg> --bindings-package <pkg> --library <name>]";
    let mut src = None;
    let mut swift = None;
    let mut kotlin = None;
    let mut package = None;
    let mut bindings_package = None;
    let mut library = None;
    let mut args = args.into_iter();
    while let Some(flag) = args.next() {
        let value = args.next().ok_or_else(|| format!("{flag} needs a value\n{usage}"))?;
        match flag.as_str() {
            "--src" => src = Some(PathBuf::from(value)),
            "--swift" => swift = Some(PathBuf::from(value)),
            "--kotlin" => kotlin = Some(PathBuf::from(value)),
            "--kotlin-package" => package = Some(value),
            "--bindings-package" => bindings_package = Some(value),
            "--library" => library = Some(value),
            _ => return Err(format!("unknown flag {flag}\n{usage}")),
        }
    }
    let src = src.ok_or_else(|| usage.to_string())?;
    let kotlin = match kotlin {
        None => None,
        Some(dir) => {
            let missing = || format!("--kotlin needs --kotlin-package, --bindings-package and --library\n{usage}");
            Some((
                dir,
                KotlinOptions {
                    package: package.ok_or_else(missing)?,
                    bindings_package: bindings_package.ok_or_else(missing)?,
                    library: library.ok_or_else(missing)?,
                },
            ))
        }
    };
    if swift.is_none() && kotlin.is_none() {
        return Err(format!("nothing to write: pass --swift and/or --kotlin\n{usage}"));
    }
    Ok(Options { src, swift, kotlin })
}
