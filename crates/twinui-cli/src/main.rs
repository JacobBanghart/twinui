//! twinui: builds an app written in Rust into an Android and an iOS app. The app crate holds
//! only Rust and a twinui.toml; the native projects are generated under
//! target/twinui/<app>/, from its screens and the capability crates it depends on.
//!
//!   twinui generate android|ios   write the native project
//!   twinui build android|ios      …and build it (iOS: on a Mac)
//!   twinui run android            …and install and start it on a device or emulator
//!   twinui profile android        record the Baseline Profile on a device, into the app's android/
//!   twinui doctor                 this CLI vs the app's twinui, pinned versions, tools
//!   twinui bench                  startup and scrolling, measured by the OS (bench/mod.rs)
//!   twinui --version | --help
//!
//! Options:
//!   --app <dir>           the app crate (default: the current directory)
//!   --abis <a,b>          Android ABIs (default: arm64-v8a,x86_64)
//!   --serial <serial>     the adb device to run on
//!   --release             Android: an R8-shrunk APK and an AAB, signed with the key in
//!                         TWINUI_KEYSTORE / _PASSWORD, TWINUI_KEY_ALIAS / _PASSWORD (debug key
//!                         without them). iOS: the Release configuration (for the simulator)
//!   --perf                iOS: with XCTest's performance tests (cold launch, scrolling), a
//!                         UI-test target in the app's scheme; `build` builds them for testing

mod android;
mod bench;
mod doctor;
mod ios;
mod pins;
mod project;
mod util;

use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: twinui <generate|build|run> <android|ios> [--app <dir>] [--abis <a,b>] [--serial <serial>] [--release] [--perf]\n       twinui profile android [--app <dir>] [--abis <a,b>] [--serial <serial>]\n       twinui doctor [--app <dir>]\n       twinui bench [--platform android|ios] [--app <dir>] [--compare <id>] [--flow <yaml>] [--iterations N] (twinui bench --help)\n       twinui --version | --help";

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("twinui: {message}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), String> {
    let mut args = std::env::args().skip(1);
    let Some(command) = args.next() else { return Err(USAGE.into()) };
    match command.as_str() {
        "--version" | "-V" | "version" => {
            println!("twinui {}", env!("CARGO_PKG_VERSION"));
            return Ok(());
        }
        "--help" | "-h" | "help" => {
            println!("{USAGE}\n\nThe app is a Rust crate with a twinui.toml; the native projects go under target/twinui/<app>/.\nUsing twinui: docs/using-twinui.md in twinui's repository.");
            return Ok(());
        }
        "bench" => return bench::run(args),
        _ => {}
    }
    // `doctor` takes no platform.
    let platform = if command == "doctor" { String::new() } else { args.next().ok_or_else(|| USAGE.to_string())? };
    let Options { app, abis, serial, release, perf } = options(args)?;

    if command == "doctor" {
        return doctor::run(&app);
    }
    let project = project::Project::load(&app)?;
    project.check_versions()?;
    // UniFFI's bindings generator reads crate configuration through cargo metadata, from here.
    std::env::set_current_dir(&project.dir).map_err(|e| format!("{}: {e}", project.dir.display()))?;
    let android = android::Options { abis, release };
    match (command.as_str(), platform.as_str()) {
        ("generate", "android") => android::generate(&project, &android).map(drop),
        ("build", "android") => android::build(&project, &android).map(|apk| eprintln!("twinui: {}", apk.display())),
        ("run", "android") => android::run_app(&project, &android, serial.as_deref()),
        ("profile", "android") => android::profile(&project, &android, serial.as_deref()),
        ("generate", "ios") => ios::generate(&project, perf).map(drop),
        ("build", "ios") => ios::build(&project, release, perf).map(drop),
        ("run", "ios") => Err("twinui run ios isn't there yet: twinui build ios, then run from Xcode".into()),
        _ => Err(USAGE.into()),
    }
}

/// What follows the command and platform.
#[derive(Debug)]
struct Options {
    app: PathBuf,
    abis: Vec<String>,
    serial: Option<String>,
    release: bool,
    perf: bool,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options {
        app: PathBuf::from("."),
        abis: vec!["arm64-v8a".to_string(), "x86_64".to_string()],
        serial: None,
        release: false,
        perf: false,
    };
    while let Some(flag) = args.next() {
        if flag == "--release" {
            options.release = true;
            continue;
        }
        if flag == "--perf" {
            options.perf = true;
            continue;
        }
        let value = args.next().ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))?;
        match flag.as_str() {
            "--app" => options.app = PathBuf::from(value),
            "--abis" => options.abis = value.split(',').map(str::to_owned).collect(),
            "--serial" => options.serial = Some(value),
            _ => return Err(format!("unknown option {flag}\n{USAGE}")),
        }
    }
    Ok(options)
}

#[cfg(test)]
mod tests {
    use super::options;

    fn parse(args: &[&str]) -> Result<super::Options, String> {
        options(args.iter().map(|a| a.to_string()))
    }

    /// `--release` is a switch wherever it is, for either platform: it once reached only
    /// Android, and `twinui build ios --release` built Debug.
    #[test]
    fn release_is_a_switch_anywhere() {
        assert!(!parse(&["--app", "examples/notes"]).unwrap().release);
        let options = parse(&["--release", "--app", "examples/notes"]).unwrap();
        assert!(options.release && options.app.ends_with("examples/notes"));
        assert!(parse(&["--app", "examples/notes", "--release"]).unwrap().release);
        assert!(parse(&["--app"]).unwrap_err().starts_with("--app needs a value"));
        assert!(parse(&["--debug", "x"]).unwrap_err().starts_with("unknown option --debug"));
        assert!(!parse(&[]).unwrap().perf);
        let options = parse(&["--perf", "--app", "examples/notes", "--release"]).unwrap();
        assert!(options.perf && options.release && options.app.ends_with("examples/notes"));
    }
}
