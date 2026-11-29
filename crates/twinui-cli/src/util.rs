//! Files and commands.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Writes only when the content changed, so Gradle and Xcode don't redo work for nothing.
pub fn write(path: &Path, content: impl AsRef<[u8]>) -> Result<(), String> {
    let content = content.as_ref();
    if std::fs::read(path).is_ok_and(|old| old == content) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{}: {e}", parent.display()))?;
    }
    std::fs::write(path, content).map_err(|e| format!("{}: {e}", path.display()))
}

/// Makes `dst` hold exactly the files of `src` (missing `src`: nothing).
pub fn mirror(src: &Path, dst: &Path) -> Result<(), String> {
    let mut wanted = Vec::new();
    if src.is_dir() {
        files(src, &mut wanted).map_err(|e| format!("{}: {e}", src.display()))?;
    }
    for file in &wanted {
        let relative = file.strip_prefix(src).unwrap();
        let content = std::fs::read(file).map_err(|e| format!("{}: {e}", file.display()))?;
        write(&dst.join(relative), content)?;
    }
    let mut existing = Vec::new();
    if dst.is_dir() {
        files(dst, &mut existing).map_err(|e| format!("{}: {e}", dst.display()))?;
    }
    for file in existing {
        if !wanted.iter().any(|w| w.strip_prefix(src).unwrap() == file.strip_prefix(dst).unwrap()) {
            std::fs::remove_file(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        }
    }
    Ok(())
}

pub fn files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        if path.is_dir() {
            files(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

pub fn rust_files(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
    let mut all = Vec::new();
    files(dir, &mut all)?;
    out.extend(all.into_iter().filter(|p| p.extension().is_some_and(|e| e == "rs")));
    Ok(())
}

/// Runs a command at low priority (builds share the machine), failing with its output.
pub fn run(dir: &Path, program: &str, args: &[&str]) -> Result<(), String> {
    run_with(dir, program, args, &[])
}

/// [run], with these environment variables set.
pub fn run_with(dir: &Path, program: &str, args: &[&str], env: &[(&str, &std::ffi::OsStr)]) -> Result<(), String> {
    eprintln!("twinui: {program} {}", args.join(" "));
    let status = Command::new("nice")
        .args(["-n", "10", program])
        .args(args)
        .envs(env.iter().copied())
        .current_dir(dir)
        .status()
        .map_err(|e| format!("{program}: {e}"))?;
    if status.success() { Ok(()) } else { Err(format!("{program} {} failed ({status})", args.join(" "))) }
}

/// A Kotlin string literal.
pub fn kotlin_str(value: &str) -> String {
    let mut out = String::from("\"");
    for c in value.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '$' => out.push_str("\\$"),
            '\n' => out.push_str("\\n"),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Text for an XML attribute or element.
pub fn xml(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\'', "&apos;")
}
