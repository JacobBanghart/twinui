//! `twinui doctor`: whether this CLI matches the app's twinui, what the generated projects are
//! pinned to (the versions an upgrade of twinui moves), and whether the tools a build needs are
//! here. Exits non-zero when a build would fail or would mix emitters.

use std::path::Path;
use std::process::Command;

use crate::project::{Project, family_problem, tag_problem, uniffi_problem, version_problem};

pub fn run(app: &Path) -> Result<(), String> {
    let mut problems = 0;
    println!("twinui CLI {}", env!("CARGO_PKG_VERSION"));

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

    println!("tools:");
    let sysroot = output("rustc", &["--print", "sysroot"]).unwrap_or_default();
    for target in ["aarch64-linux-android", "x86_64-linux-android", crate::ios::TARGETS[0], crate::ios::TARGETS[1]] {
        let installed = Path::new(sysroot.trim()).join("lib/rustlib").join(target).is_dir();
        // An Apple target is needed only where iOS builds: on a Mac.
        let optional = target.contains("apple") && !cfg!(target_os = "macos");
        let state = if installed { "ok" } else if optional { "missing" } else { "FAIL" };
        if !installed && !optional {
            problems += 1;
        }
        println!("  {state:<7} Rust target {target}{}", if installed { String::new() } else { format!(" (rustup target add {target})") });
    }
    problems += tool("cargo-ndk (Android libraries)", "cargo", &["ndk", "--version"], true);
    problems += tool("java (Gradle)", "java", &["-version"], true);
    match std::env::var("ANDROID_HOME").or_else(|_| std::env::var("ANDROID_SDK_ROOT")) {
        Ok(sdk) if Path::new(&sdk).is_dir() => {
            let ndk = std::env::var("ANDROID_NDK_HOME").ok().filter(|n| Path::new(n).is_dir()).or_else(|| {
                std::fs::read_dir(Path::new(&sdk).join("ndk")).ok()?.flatten().map(|e| e.path().display().to_string()).max()
            });
            println!("  ok      Android SDK {sdk}");
            match ndk {
                Some(ndk) => println!("  ok      Android NDK {ndk}"),
                None => {
                    println!("  FAIL    no Android NDK (ANDROID_NDK_HOME, or $ANDROID_HOME/ndk/<version>)");
                    problems += 1;
                }
            }
        }
        _ => {
            println!("  FAIL    no Android SDK (ANDROID_HOME)");
            problems += 1;
        }
    }
    if cfg!(target_os = "macos") {
        match output("xcodebuild", &["-version"]) {
            Some(version) => println!("  ok      {} (twinui build ios)", version.lines().next().unwrap_or_default()),
            None => {
                println!("  FAIL    Xcode (twinui build ios): install it from the App Store, then `sudo xcode-select -s /Applications/Xcode.app`");
                problems += 1;
            }
        }
        problems += tool("xcodegen (twinui build ios; brew install xcodegen)", "xcodegen", &["--version"], true);
        // `twinui run ios` needs a simulator runtime; building doesn't.
        let runtimes = output("xcrun", &["simctl", "list", "runtimes", "available"]).unwrap_or_default();
        match runtimes.lines().filter(|l| l.starts_with("iOS ")).last() {
            Some(runtime) => println!("  ok      simulator runtime {} (twinui run ios)", runtime.split(" (").next().unwrap_or(runtime)),
            None => println!("  missing an iOS simulator runtime (twinui run ios): xcodebuild -downloadPlatform iOS"),
        }
    } else {
        println!("  skip    xcodebuild, xcodegen: not macOS (twinui generate ios works here; building needs a Mac)");
        tool("swiftc (scripts/swift-check-linux; else it uses docker's swift image)", "swiftc", &["--version"], false);
    }

    if let Some(project) = &ios_signing {
        println!("iOS signing (twinui build ios --archive):");
        problems += crate::ios_ship::doctor(project);
    }

    if problems == 0 {
        println!("all good");
        Ok(())
    } else {
        Err(format!("doctor: {problems} problem(s) above"))
    }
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

fn tool(what: &str, program: &str, args: &[&str], required: bool) -> usize {
    let ok = Command::new(program).args(args).output().is_ok_and(|o| o.status.success());
    let state = match (ok, required) {
        (true, _) => "ok",
        (false, true) => "FAIL",
        (false, false) => "missing",
    };
    println!("  {state:<7} {what}");
    usize::from(!ok && required)
}

fn output(program: &str, args: &[&str]) -> Option<String> {
    let out = Command::new(program).args(args).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).into_owned())
}
