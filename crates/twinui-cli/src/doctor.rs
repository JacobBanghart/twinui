//! `twinui doctor`: whether this CLI matches the app's twinui, what the generated projects are
//! pinned to (the versions an upgrade of twinui moves), and whether the tools a build needs are
//! here, per platform. Exits non-zero when the app's twinui would mix emitters, or when a build
//! would fail for a platform in scope: the one `--platform` names, else each that builds on this
//! machine (Android anywhere, iOS on a Mac). Every app is both platforms; `--platform ios` is a
//! Mac set up for iOS alone.

use std::path::Path;
use std::process::Command;

use crate::project::{Project, family_problem, tag_problem, uniffi_problem, version_problem};

pub fn run(app: &Path, platform: Option<Platform>) -> Result<(), String> {
    let mut problems = 0;
    println!("twinui CLI {}", env!("CARGO_PKG_VERSION"));

    // The app's own checks count whatever the platform.
    let mut ios_signing = None;
    match Project::load(app) {
        Ok(project) => {
            println!("app: {} ({}), root screen {}, {} screens", project.package, project.config.app.id, project.config.app.root, project.screens.len());
            // The release the app asks for, the one it gets, and whether this CLI is it.
            let twinui = project.family.iter().find(|r| r.name == "twinui").map_or("?", |r| r.version.as_str());
            let wanted = project.wanted.as_ref().map_or("twinui through another crate", |w| w.describe.as_str());
            println!("  twinui {twinui}: the app asks for {wanted}");
            let mut checks = vec![
                (version_problem(&project.dsl), format!("twinui-dsl {} from {}: the same emitters as this CLI", project.dsl.version, project.dsl.source)),
                (family_problem(&project.family), format!("{} twinui crates, all {twinui} from one source", project.family.len())),
                (uniffi_problem(&project.uniffi), format!("UniFFI {}, the app's and twinui's", project.uniffi.join(", "))),
            ];
            if let Some(wanted) = project.wanted.as_ref().filter(|w| w.tag.is_some()) {
                checks.push((tag_problem(wanted, twinui), format!("tag {} is twinui {twinui}", wanted.tag.as_deref().unwrap_or_default())));
            }
            for (problem, ok) in checks {
                match problem {
                    None => println!("  ok      {ok}"),
                    Some(problem) => {
                        println!("  FAIL    {problem}");
                        problems += 1;
                    }
                }
            }
            println!(
                "  capabilities: {}",
                project.capabilities.iter().map(|c| c.package.as_str()).collect::<Vec<_>>().join(", ")
            );
            println!("  minSdk {} (twinui.toml min-sdk)", project.config.app.min_sdk);
            ios_signing = Some(project);
        }
        Err(e) => {
            println!("  FAIL    the app: {e}");
            problems += 1;
        }
    }

    let gradle = String::from_utf8_lossy(crate::android::WRAPPER_PROPERTIES)
        .lines()
        .find_map(|l| l.strip_prefix("distributionUrl="))
        .and_then(|url| url.rsplit('/').next())
        .map(|file| file.trim_start_matches("gradle-").trim_end_matches("-bin.zip").to_string())
        .unwrap_or_default();
    println!("generated projects are pinned to (an upgrade of twinui moves these, not the app):");
    println!(
        "  Android: AGP {}, Gradle {gradle}, Kotlin {}, Compose BOM {}, activity-compose {}, lifecycle {}, core-ktx {}, core-splashscreen {}, JNA {}, profileinstaller {}, Baseline Profile plugin and Macrobenchmark {}, Coil {} (with Image(url:)); compileSdk {}, targetSdk {}",
        crate::android::AGP,
        crate::android::KOTLIN,
        crate::android::COMPOSE_BOM,
        crate::android::ACTIVITY_COMPOSE,
        crate::android::LIFECYCLE,
        crate::android::CORE_KTX,
        crate::android::CORE_SPLASHSCREEN,
        crate::android::JNA,
        crate::android::PROFILEINSTALLER,
        crate::android::BENCHMARK,
        crate::android::COIL,
        crate::android::COMPILE_SDK,
        crate::android::TARGET_SDK,
    );
    println!("  iOS: deployment target {}, Swift language mode 5", crate::ios::DEPLOYMENT_TARGET);
    if let Some(note) = play_target_sdk(crate::android::TARGET_SDK) {
        println!("  {note}");
    }

    // The tools, per platform: a problem counts for a platform the user asked about
    // (`--platform`), else for each that builds here (iOS on a Mac).
    let host = System;
    let scope = scope(platform, host.macos());
    let mut failing = Vec::new();
    for (name, lines) in [(Platform::Android, android_tools(&host)), (Platform::Ios, ios_tools(&host))] {
        let counted = scope.contains(&name);
        let fails = lines.iter().filter(|l| l.state == State::Fail).count();
        let verdict = match (counted, fails) {
            (false, _) if platform.is_some() => format!("not checked (--platform {})", platform.map_or("", Platform::flag)),
            (false, _) => "not counted: it builds on a Mac".to_string(),
            (true, 0) => "ready".to_string(),
            (true, n) => format!("{n} problem(s)"),
        };
        println!("{} (twinui build {}): {verdict}", name.title(), name.flag());
        if !counted && platform.is_some() {
            continue;
        }
        for line in &lines {
            // Out of scope, what would fail is only missing.
            let state = if line.state == State::Fail && !counted { State::Missing } else { line.state };
            println!("  {:<7} {}", state.word(), line.text);
        }
        if name == Platform::Ios {
            if let Some(project) = &ios_signing {
                println!("iOS signing (twinui build ios --archive):");
                let signing = crate::ios_ship::doctor(project);
                if counted {
                    failing.extend(std::iter::repeat_n(name, signing));
                }
            }
        }
        if counted {
            failing.extend(std::iter::repeat_n(name, fails));
        }
    }
    verdict(problems, &failing, &scope, platform)
}

/// The platforms twinui builds an app for. Every app is both: `--platform` narrows what doctor
/// holds this machine to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Platform {
    Android,
    Ios,
}

impl Platform {
    pub fn parse(name: &str) -> Option<Platform> {
        match name {
            "android" => Some(Platform::Android),
            "ios" => Some(Platform::Ios),
            _ => None,
        }
    }

    fn flag(self) -> &'static str {
        match self {
            Platform::Android => "android",
            Platform::Ios => "ios",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Platform::Android => "Android",
            Platform::Ios => "iOS",
        }
    }
}

/// What doctor holds the machine to: the platform asked about, else each one that builds here
/// (iOS only on a Mac).
fn scope(asked: Option<Platform>, macos: bool) -> Vec<Platform> {
    match asked {
        Some(platform) => vec![platform],
        None if macos => vec![Platform::Android, Platform::Ios],
        None => vec![Platform::Android],
    }
}

/// The exit: the app's problems, and those of the platforms in scope, each named.
fn verdict(app: usize, failing: &[Platform], scope: &[Platform], asked: Option<Platform>) -> Result<(), String> {
    let names = |platforms: &[Platform]| platforms.iter().map(|p| p.title()).collect::<Vec<_>>().join(" and ");
    let mut parts = Vec::new();
    if app > 0 {
        parts.push(format!("{app} with the app"));
    }
    for platform in scope {
        let n = failing.iter().filter(|p| *p == platform).count();
        if n > 0 {
            parts.push(format!("{n} for {}", platform.title()));
        }
    }
    if parts.is_empty() {
        println!("all good for {}", names(scope));
        return Ok(());
    }
    // A machine set up for one platform: say how to check just that one.
    let ready: Vec<Platform> = scope.iter().copied().filter(|p| !failing.contains(p)).collect();
    let hint = match (asked, ready.first()) {
        (None, Some(ready)) if scope.len() > 1 => format!(" ({} is ready: `twinui doctor --platform {}` checks it alone)", ready.title(), ready.flag()),
        _ => String::new(),
    };
    Err(format!("doctor: problems above: {}{hint}", parts.join(", ")))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    Ok,
    Fail,
    /// Not there, and not needed (or not counted).
    Missing,
    Skip,
}

impl State {
    fn word(self) -> &'static str {
        match self {
            State::Ok => "ok",
            State::Fail => "FAIL",
            State::Missing => "missing",
            State::Skip => "skip",
        }
    }
}

#[derive(Debug, PartialEq)]
struct Line {
    state: State,
    text: String,
}

fn line(state: State, text: impl Into<String>) -> Line {
    Line { state, text: text.into() }
}

/// The machine, as doctor asks it: tests give it another.
trait Host {
    fn macos(&self) -> bool;
    /// A command's stdout, if it ran and succeeded.
    fn output(&self, program: &str, args: &[&str]) -> Option<String>;
    fn var(&self, name: &str) -> Option<String>;
    fn is_dir(&self, path: &Path) -> bool;
    /// The entries of a directory, as paths.
    fn entries(&self, dir: &Path) -> Vec<String>;
}

struct System;

impl Host for System {
    fn macos(&self) -> bool {
        cfg!(target_os = "macos")
    }
    fn output(&self, program: &str, args: &[&str]) -> Option<String> {
        output(program, args)
    }
    fn var(&self, name: &str) -> Option<String> {
        std::env::var(name).ok()
    }
    fn is_dir(&self, path: &Path) -> bool {
        path.is_dir()
    }
    fn entries(&self, dir: &Path) -> Vec<String> {
        std::fs::read_dir(dir).map(|d| d.flatten().map(|e| e.path().display().to_string()).collect()).unwrap_or_default()
    }
}

fn rust_target(host: &impl Host, target: &str, needed: bool) -> Line {
    let sysroot = host.output("rustc", &["--print", "sysroot"]).unwrap_or_default();
    if host.is_dir(&Path::new(sysroot.trim()).join("lib/rustlib").join(target)) {
        line(State::Ok, format!("Rust target {target}"))
    } else {
        line(if needed { State::Fail } else { State::Missing }, format!("Rust target {target} (rustup target add {target})"))
    }
}

fn tool(host: &impl Host, what: &str, program: &str, args: &[&str], needed: bool) -> Line {
    match host.output(program, args) {
        Some(_) => line(State::Ok, what),
        None => line(if needed { State::Fail } else { State::Missing }, what),
    }
}

/// What `twinui build android` needs: the Rust targets, cargo-ndk, Java, the SDK and NDK.
fn android_tools(host: &impl Host) -> Vec<Line> {
    let mut lines: Vec<Line> = ["aarch64-linux-android", "x86_64-linux-android"].iter().map(|t| rust_target(host, t, true)).collect();
    lines.push(tool(host, "cargo-ndk (Android libraries)", "cargo", &["ndk", "--version"], true));
    lines.push(tool(host, "java (Gradle)", "java", &["-version"], true));
    match host.var("ANDROID_HOME").or_else(|| host.var("ANDROID_SDK_ROOT")) {
        Some(sdk) if host.is_dir(Path::new(&sdk)) => {
            let ndk = host.var("ANDROID_NDK_HOME").filter(|n| host.is_dir(Path::new(n))).or_else(|| host.entries(&Path::new(&sdk).join("ndk")).into_iter().max());
            lines.push(line(State::Ok, format!("Android SDK {sdk}")));
            lines.push(match ndk {
                Some(ndk) => line(State::Ok, format!("Android NDK {ndk}")),
                None => line(State::Fail, "no Android NDK (ANDROID_NDK_HOME, or $ANDROID_HOME/ndk/<version>)"),
            });
        }
        _ => lines.push(line(State::Fail, "no Android SDK (ANDROID_HOME)")),
    }
    lines
}

/// What `twinui build ios` needs: a Mac, the Rust targets, Xcode and XcodeGen; `twinui run ios` a
/// simulator runtime too. Off a Mac, iOS doesn't build, and that's a problem only when asked.
fn ios_tools(host: &impl Host) -> Vec<Line> {
    let macos = host.macos();
    let mut lines = Vec::new();
    if !macos {
        lines.push(line(State::Fail, "building for iOS needs macOS (twinui generate ios works here)"));
    }
    lines.extend(crate::ios::TARGETS.iter().map(|t| rust_target(host, t, macos)));
    if macos {
        lines.push(match host.output("xcodebuild", &["-version"]) {
            Some(version) => line(State::Ok, format!("{} (twinui build ios)", version.lines().next().unwrap_or_default())),
            None => line(State::Fail, "Xcode (twinui build ios): install it from the App Store, then `sudo xcode-select -s /Applications/Xcode.app`"),
        });
        lines.push(tool(host, "xcodegen (twinui build ios; brew install xcodegen)", "xcodegen", &["--version"], true));
        // `twinui run ios` needs a simulator runtime; building doesn't.
        let runtimes = host.output("xcrun", &["simctl", "list", "runtimes", "available"]).unwrap_or_default();
        lines.push(match runtimes.lines().filter(|l| l.starts_with("iOS ")).last() {
            Some(runtime) => line(State::Ok, format!("simulator runtime {} (twinui run ios)", runtime.split(" (").next().unwrap_or(runtime))),
            None => line(State::Missing, "an iOS simulator runtime (twinui run ios): xcodebuild -downloadPlatform iOS"),
        });
    } else {
        lines.push(line(State::Skip, "xcodebuild, xcodegen: not macOS"));
        lines.push(tool(host, "swiftc (scripts/swift-check-linux; else it uses docker's swift image)", "swiftc", &["--version"], false));
    }
    lines
}

/// Google Play wants updates to target the API level of the Android released the year before,
/// from each August 31 (35 from 2025, 36 from 2026, …): an estimate from that pattern.
fn play_target_sdk(target: u32) -> Option<String> {
    let today = output("date", &["+%Y-%m-%d"])?;
    let (year, rest) = today.trim().split_once('-')?;
    let year: u32 = year.parse().ok()?;
    let after_deadline = rest >= "08-31";
    let required = 35 + (year - 2025) - u32::from(!after_deadline);
    let next = required + 1;
    let next_year = if after_deadline { year + 1 } else { year };
    Some(if target < required {
        format!("FAIL? Google Play likely wants targetSdk {required} now (this twinui generates {target}): upgrade twinui")
    } else if target < next {
        format!("note: Google Play will likely want targetSdk {next} from {next_year}-08-31; this twinui generates {target}")
    } else {
        format!("ok: targetSdk {target} meets Google Play's yearly requirement through {next_year}-08-31")
    })
}

fn output(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A machine: macOS or not, the commands that succeed (by program and first argument), the
    /// environment, and the directories there.
    struct Fake {
        macos: bool,
        commands: Vec<(&'static str, &'static str)>,
        vars: Vec<(&'static str, &'static str)>,
        dirs: Vec<&'static str>,
    }

    impl Host for Fake {
        fn macos(&self) -> bool {
            self.macos
        }
        fn output(&self, program: &str, args: &[&str]) -> Option<String> {
            let found = self.commands.iter().find(|(p, a)| *p == program && args.first() == Some(a))?;
            Some(match *found {
                ("rustc", _) => "/rust\n".into(),
                ("xcodebuild", _) => "Xcode 27.2\nBuild version 27C5\n".into(),
                ("xcrun", _) => "== Runtimes ==\niOS 26.4 (26.4 - 23E244) - com.apple.CoreSimulator.SimRuntime.iOS-26-4\n".into(),
                _ => "ok\n".into(),
            })
        }
        fn var(&self, name: &str) -> Option<String> {
            self.vars.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string())
        }
        fn is_dir(&self, path: &Path) -> bool {
            self.dirs.iter().any(|d| Path::new(d) == path)
        }
        fn entries(&self, dir: &Path) -> Vec<String> {
            self.dirs.iter().filter(|d| Path::new(d).parent() == Some(dir)).map(|d| d.to_string()).collect()
        }
    }

    /// A Mac set up for iOS only: Xcode, XcodeGen, a runtime and the Apple targets; no Android SDK,
    /// cargo-ndk, Java or Android targets.
    fn ios_only_mac() -> Fake {
        Fake {
            macos: true,
            commands: vec![("rustc", "--print"), ("xcodebuild", "-version"), ("xcodegen", "--version"), ("xcrun", "simctl")],
            vars: vec![],
            dirs: vec!["/rust/lib/rustlib/aarch64-apple-ios", "/rust/lib/rustlib/aarch64-apple-ios-sim"],
        }
    }

    fn fails(lines: &[Line]) -> Vec<&str> {
        lines.iter().filter(|l| l.state == State::Fail).map(|l| l.text.as_str()).collect()
    }

    /// The Mac of docs/getting-started.md's iOS-only path: iOS is ready, Android has its
    /// problems, and only a doctor that holds the Mac to Android (or to both) fails.
    #[test]
    fn a_mac_set_up_for_ios_alone_passes_for_ios() {
        let mac = ios_only_mac();
        assert_eq!(fails(&ios_tools(&mac)), Vec::<&str>::new());
        assert!(ios_tools(&mac).iter().any(|l| l.text == "Xcode 27.2 (twinui build ios)" && l.state == State::Ok));
        assert_eq!(
            fails(&android_tools(&mac)),
            [
                "Rust target aarch64-linux-android (rustup target add aarch64-linux-android)",
                "Rust target x86_64-linux-android (rustup target add x86_64-linux-android)",
                "cargo-ndk (Android libraries)",
                "java (Gradle)",
                "no Android SDK (ANDROID_HOME)"
            ]
        );
        let android = vec![Platform::Android; 5];
        // `--platform ios`: only iOS is held to it.
        assert_eq!(scope(Some(Platform::Ios), true), [Platform::Ios]);
        assert_eq!(verdict(0, &[], &[Platform::Ios], Some(Platform::Ios)), Ok(()));
        // Without it, a Mac is held to both, and the error says how to check iOS alone.
        assert_eq!(scope(None, true), [Platform::Android, Platform::Ios]);
        assert_eq!(
            verdict(0, &android, &scope(None, true), None),
            Err("doctor: problems above: 5 for Android (iOS is ready: `twinui doctor --platform ios` checks it alone)".into())
        );
        // `--platform android` there fails, naming Android only.
        assert_eq!(verdict(0, &android, &[Platform::Android], Some(Platform::Android)), Err("doctor: problems above: 5 for Android".into()));
        // The app's own problems (a CLI that isn't the app's twinui) count whatever the platform.
        assert_eq!(verdict(1, &[], &[Platform::Ios], Some(Platform::Ios)), Err("doctor: problems above: 1 with the app".into()));
    }

    /// Off a Mac, iOS doesn't build: not counted unless asked about, and then a problem that says
    /// why. Android is held to it as before.
    #[test]
    fn off_a_mac_ios_counts_only_when_asked() {
        let linux = Fake {
            macos: false,
            commands: vec![("rustc", "--print"), ("cargo", "ndk"), ("java", "-version")],
            vars: vec![("ANDROID_HOME", "/sdk")],
            dirs: vec!["/sdk", "/sdk/ndk", "/sdk/ndk/29.0.1", "/rust/lib/rustlib/aarch64-linux-android", "/rust/lib/rustlib/x86_64-linux-android"],
        };
        assert_eq!(fails(&android_tools(&linux)), Vec::<&str>::new());
        assert!(android_tools(&linux).contains(&line(State::Ok, "Android NDK /sdk/ndk/29.0.1")));
        assert_eq!(fails(&ios_tools(&linux)), ["building for iOS needs macOS (twinui generate ios works here)"]);
        // The Apple targets aren't needed here.
        assert!(ios_tools(&linux).iter().all(|l| !l.text.starts_with("Rust target") || l.state == State::Missing));
        assert_eq!(scope(None, false), [Platform::Android]);
        assert_eq!(verdict(0, &[Platform::Ios], &scope(None, false), None), Ok(()));
        assert_eq!(verdict(0, &[Platform::Ios], &[Platform::Ios], Some(Platform::Ios)), Err("doctor: problems above: 1 for iOS".into()));
        // A Mac with Android set up but no Xcode: the other way round.
        let mac = Fake { macos: true, ..linux };
        assert_eq!(fails(&ios_tools(&mac))[..2], ["Rust target aarch64-apple-ios (rustup target add aarch64-apple-ios)", "Rust target aarch64-apple-ios-sim (rustup target add aarch64-apple-ios-sim)"]);
        assert!(fails(&ios_tools(&mac)).iter().any(|f| f.starts_with("Xcode (twinui build ios)")));
        assert_eq!(
            verdict(0, &[Platform::Ios; 4], &scope(None, true), None),
            Err("doctor: problems above: 4 for iOS (Android is ready: `twinui doctor --platform android` checks it alone)".into())
        );
    }
}
