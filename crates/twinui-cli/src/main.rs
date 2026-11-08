//! twinui: builds an app written in Rust into an Android and an iOS app. The app crate holds
//! only Rust and a twinui.toml; the native projects are generated under
//! target/twinui/<app>/, from its screens and the capability crates it depends on.
//!
//!   twinui generate android|ios   write the native project
//!   twinui build android|ios      …and build it (iOS: on a Mac)
//!   twinui run android            …and install and start it on a device or emulator
//!   twinui doctor                 this CLI vs the app's twinui, pinned versions, tools
//!   twinui --version | --help
//!
//! Options:
//!   --app <dir>           the app crate (default: the current directory)
//!   --abis <a,b>          Android ABIs (default: arm64-v8a,x86_64)
//!   --serial <serial>     the adb device to run on
//!   --release             Android: an R8-shrunk APK and an AAB, signed with the key in
//!                         TWINUI_KEYSTORE / _PASSWORD, TWINUI_KEY_ALIAS / _PASSWORD (debug key
//!                         without them)

mod android;
mod doctor;
mod ios;
mod pins;
mod project;
mod util;

use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: twinui <generate|build|run> <android|ios> [--app <dir>] [--abis <a,b>] [--serial <serial>] [--release]\n       twinui profile android [--app <dir>] [--abis <a,b>] [--serial <serial>]\n       twinui doctor [--app <dir>]\n       twinui --version | --help";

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
        _ => {}
    }
    // `doctor` takes no platform.
    let platform = if command == "doctor" { String::new() } else { args.next().ok_or_else(|| USAGE.to_string())? };
    let mut app = PathBuf::from(".");
    let mut abis = vec!["arm64-v8a".to_string(), "x86_64".to_string()];
    let mut serial = None;
    let mut release = false;
    while let Some(flag) = args.next() {
        if flag == "--release" {
            release = true;
            continue;
        }
        let value = args.next().ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))?;
        match flag.as_str() {
            "--app" => app = PathBuf::from(value),
            "--abis" => abis = value.split(',').map(str::to_owned).collect(),
            "--serial" => serial = Some(value),
            _ => return Err(format!("unknown option {flag}\n{USAGE}")),
        }
    }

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
        ("generate", "ios") => ios::generate(&project).map(drop),
        ("build", "ios") => ios::build(&project).map(drop),
        ("run", "ios") => Err("twinui run ios isn't there yet: twinui build ios, then run from Xcode".into()),
        _ => Err(USAGE.into()),
    }
}
