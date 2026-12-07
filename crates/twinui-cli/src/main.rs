//! twinui: builds an app written in Rust into an Android and an iOS app. The app crate holds
//! only Rust and a twinui.toml; the native projects are generated under
//! target/twinui/<app>/, from its screens and the capability crates it depends on.
//!
//!   twinui generate android|ios   write the native project
//!   twinui build android|ios      …and build it (iOS: on a Mac)
//!   twinui run android|ios        …and install and start it on a device or emulator, or on an
//!                                 iOS simulator (booted if need be), following its output
//!   twinui profile android        record the Baseline Profile on a device, into the app's android/
//!   twinui doctor                 this CLI vs the app's twinui, pinned versions, tools per
//!                                 platform (`--platform android|ios`: just that one's)
//!   twinui bench                  startup and scrolling, measured by the OS (bench/mod.rs)
//!   twinui --version | --help
//!
//!   twinui new <dir>              a starter app (new.rs): two screens, a theme, a catalog, a flow
//!
//! Options:
//!   --app <dir>           the app crate (default: the current directory)
//!   --abis <a,b>          Android ABIs (default: arm64-v8a,x86_64)
//!   --serial <serial>     the adb device to run on
//!   --device <udid|name>  the iOS simulator to run on (default: the booted one, else the newest
//!                         iPhone)
//!   --release             Android: an R8-shrunk APK and an AAB, signed with the key in
//!                         TWINUI_KEYSTORE / _PASSWORD, TWINUI_KEY_ALIAS / _PASSWORD (debug key
//!                         without them). iOS: the Release configuration (for the simulator)
//!   --perf                iOS: with XCTest's performance tests (cold launch, scrolling), a
//!                         UI-test target in the app's scheme; `build` builds them for testing
//!   --archive             iOS: an .xcarchive and an .ipa for devices, signed as twinui.toml's
//!                         [ios] says (team, export, profile)

mod android;
mod bench;
mod doctor;
mod ios;
mod ios_ship;
mod jni;
mod new;
mod pins;
mod project;
mod util;

use std::path::PathBuf;
use std::process::ExitCode;

const USAGE: &str = "usage: twinui <generate|build|run> <android|ios> [--app <dir>] [--abis <a,b>] [--serial <serial>] [--release] [--perf]\n       twinui run ios [--app <dir>] [--device <udid|name>] [--release]\n       twinui build ios --archive [--app <dir>]\n       twinui profile android [--app <dir>] [--abis <a,b>] [--serial <serial>]\n       twinui new <dir> [--name \"My App\"] [--id com.example.myapp] [--rev <commit> | --tag <tag> | --path <twinui checkout>]\n       twinui doctor [--platform android|ios] [--app <dir>]\n       twinui bench [--platform android|ios] [--app <dir>] [--compare <id>] [--flow <yaml>] [--iterations N] (twinui bench --help)\n       twinui --version | --help";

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
            println!("{USAGE}\n\nThe app is a Rust crate with a twinui.toml; the native projects go under target/twinui/<app>/.\nStarting an app: twinui new <dir>, then docs/getting-started.md in twinui's repository.");
            return Ok(());
        }
        "bench" => return bench::run(args),
        "new" => return new::run(args),
        _ => {}
    }
    // `doctor` takes no platform.
    let platform = if command == "doctor" { String::new() } else { args.next().ok_or_else(|| USAGE.to_string())? };
    let Options { app, abis, serial, device, release, perf, archive, only } = options(args)?;
    allowed(&command, &platform, device.is_some(), archive, perf)?;

    if command == "doctor" {
        return doctor::run(&app, only);
    }
    if only.is_some() {
        return Err(format!("--platform is for twinui doctor (the others take the platform after the command)\n{USAGE}"));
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
        ("build", "ios") if archive => ios_ship::archive(&project).map(|ipa| eprintln!("twinui: {}", ipa.display())),
        ("build", "ios") => ios::build(&project, release, perf).map(drop),
        ("run", "ios") => ios_ship::run_app(&project, release, device.as_deref()),
        _ => Err(USAGE.into()),
    }
}

/// What follows the command and platform.
#[derive(Debug)]
struct Options {
    app: PathBuf,
    abis: Vec<String>,
    serial: Option<String>,
    device: Option<String>,
    release: bool,
    perf: bool,
    archive: bool,
    /// `--platform`: the one platform doctor checks.
    only: Option<doctor::Platform>,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut options = Options {
        app: PathBuf::from("."),
        abis: vec!["arm64-v8a".to_string(), "x86_64".to_string()],
        serial: None,
        device: None,
        release: false,
        perf: false,
        archive: false,
        only: None,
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
        if flag == "--archive" {
            options.archive = true;
            continue;
        }
        let value = args.next().ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))?;
        match flag.as_str() {
            "--app" => options.app = PathBuf::from(value),
            "--abis" => options.abis = value.split(',').map(str::to_owned).collect(),
            "--serial" => options.serial = Some(value),
            "--device" => options.device = Some(value),
            "--platform" => options.only = Some(doctor::Platform::parse(&value).ok_or_else(|| format!("--platform {value}: android or ios\n{USAGE}"))?),
            _ => return Err(format!("unknown option {flag}\n{USAGE}")),
        }
    }
    Ok(options)
}

/// The iOS options where they mean something, rather than ignored: `--device` picks the
/// simulator `run ios` runs on, `--archive` is a device build (`build ios`), not for testing.
fn allowed(command: &str, platform: &str, device: bool, archive: bool, perf: bool) -> Result<(), String> {
    if device && (command, platform) != ("run", "ios") {
        return Err(format!("--device is for twinui run ios (Android takes --serial)\n{USAGE}"));
    }
    if archive && (command, platform) != ("build", "ios") {
        return Err(format!("--archive is for twinui build ios (twinui build android --release makes Android's AAB)\n{USAGE}"));
    }
    if archive && perf {
        return Err("--archive and --perf: the performance tests run on a simulator, from twinui build ios --perf".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{allowed, options};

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

    /// `run ios --device` takes a udid or a name (with spaces, one argument); `--archive` is a
    /// switch; each only where it means something.
    #[test]
    fn device_and_archive_for_ios() {
        let options = parse(&["--device", "iPhone 17 Pro", "--release"]).unwrap();
        assert_eq!(options.device.as_deref(), Some("iPhone 17 Pro"));
        assert!(options.release && !options.archive);
        assert!(parse(&["--device"]).unwrap_err().starts_with("--device needs a value"));
        let options = parse(&["--archive", "--app", "examples/notes"]).unwrap();
        assert!(options.archive && options.device.is_none() && options.app.ends_with("examples/notes"));

        assert_eq!(allowed("run", "ios", true, false, false), Ok(()));
        assert_eq!(allowed("build", "ios", false, true, false), Ok(()));
        assert_eq!(allowed("build", "android", false, false, true), Ok(()));
        assert!(allowed("run", "android", true, false, false).unwrap_err().starts_with("--device is for twinui run ios (Android takes --serial)"));
        assert!(allowed("build", "ios", true, false, false).unwrap_err().starts_with("--device is for twinui run ios"));
        assert!(allowed("run", "ios", false, true, false).unwrap_err().starts_with("--archive is for twinui build ios"));
        assert!(allowed("build", "android", false, true, false).unwrap_err().starts_with("--archive is for twinui build ios"));
        assert!(allowed("build", "ios", false, true, true).unwrap_err().starts_with("--archive and --perf"));

        // `--platform` is doctor's (bench parses its own).
        assert_eq!(parse(&["--platform", "ios"]).unwrap().only, Some(crate::doctor::Platform::Ios));
        assert_eq!(parse(&["--app", "x", "--platform", "android"]).unwrap().only, Some(crate::doctor::Platform::Android));
        assert!(parse(&["--platform", "web"]).unwrap_err().starts_with("--platform web: android or ios"));
        assert!(parse(&[]).unwrap().only.is_none());
    }
}
