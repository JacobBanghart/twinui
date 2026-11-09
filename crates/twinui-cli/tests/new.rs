//! `twinui new` makes an app this CLI generates, from this checkout (`--path`, so no GitHub): its
//! screens pass the checker, `twinui generate ios` writes the project, and the app's own model
//! tests pass. `scripts/verify android` and `ios` build the same app with Gradle and Xcode.

use std::path::{Path, PathBuf};
use std::process::Command;

fn checkout() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn run(dir: &Path, program: &str, args: &[&str], target: &Path) {
    let output = Command::new(program).args(args).current_dir(dir).env("CARGO_TARGET_DIR", target).output().unwrap();
    assert!(
        output.status.success(),
        "{program} {}:\n{}\n{}",
        args.join(" "),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn a_new_app_generates_and_its_tests_pass() {
    let checkout = checkout();
    // Kept between runs (the app's target is the slow part), under the workspace's own target.
    let scratch = checkout.join("target/twinui-new-test");
    let app = scratch.join("starter-app");
    let target = scratch.join("target");
    let _ = std::fs::remove_dir_all(&app);
    std::fs::create_dir_all(&scratch).unwrap();
    let twinui = env!("CARGO_BIN_EXE_twinui");
    run(&scratch, twinui, &["new", "starter-app", "--name", "Starter", "--id", "dev.twinui.starter", "--path", checkout.to_str().unwrap()], &target);
    // The dependencies at the versions twinui is tested with, and none to fetch.
    std::fs::copy(checkout.join("Cargo.lock"), app.join("Cargo.lock")).unwrap();

    run(&app, twinui, &["doctor"], &target);
    run(&app, twinui, &["generate", "ios"], &target);
    let ios = target.join("twinui/starter-app/ios");
    for file in ["project.yml", "Sources/Screens/HomeScreen.swift", "Sources/Screens/DetailScreen.swift", "Sources/Screens/Tokens.swift"] {
        assert!(ios.join(file).is_file(), "no {file} in {}", ios.display());
    }
    run(&app, "cargo", &["test", "--offline", "-q"], &target);
}
