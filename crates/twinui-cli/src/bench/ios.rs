//! iOS, on a simulator: simctl drives it, and one `log stream` of the simulator's signposts for
//! the whole run records what the OS says: SpringBoard's and the app's launch measurement
//! (`ApplicationFirstFramePresentation`, `…Responsive`: what XCTApplicationLaunchMetric reads)
//! and UIKit's update cycle in the app's process, one per frame it draws (what scrolling is
//! measured by: a simulator has no Hitches or graphics instruments, and signposts no scrolling
//! for XCTest's scroll metrics). Times are the signposts' own, in mach ticks.

use super::{Measured, Target};
use serde::Deserialize;
use std::io::{BufRead, Seek};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

/// A ready check gives up after this many polls of 20 ms (10 s).
const POLLS: u32 = 500;
/// The app's frames are idle when it hasn't drawn for this long.
const IDLE_MS: f64 = 300.0;
/// Frames further apart than this belong to separate gestures (the pauses between them aren't
/// scrolling).
const BURST_GAP_MS: f64 = 200.0;

pub struct Ios {
    udid: String,
    log: PathBuf,
    stream: Option<Child>,
    /// The executables of the apps measured (for the stream's predicate), by bundle id.
    executables: std::collections::HashMap<String, String>,
    events: Vec<Event>,
    read: u64,
    ns_per_tick: f64,
    /// The running iteration: the app's pid, and when its measured steps began.
    pid: Option<u32>,
    measured_from: u64,
}

/// One signpost, as `log stream --style ndjson` writes it.
#[derive(Clone, Debug, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Event {
    #[serde(default)]
    pub signpost_name: String,
    #[serde(default)]
    pub signpost_type: String,
    #[serde(default, rename = "signpostID")]
    pub signpost_id: u64,
    #[serde(default, rename = "processID")]
    pub process_id: u32,
    #[serde(default)]
    pub mach_timestamp: u64,
    #[serde(default)]
    pub event_message: String,
    #[serde(default)]
    pub category: String,
}

impl Ios {
    pub fn connect(udid: Option<&str>, traces: PathBuf) -> Result<Ios, String> {
        if !cfg!(target_os = "macos") {
            return Err("twinui bench --platform ios needs a Mac with Xcode".into());
        }
        let booted = output(Command::new("xcrun").args(["simctl", "list", "devices", "booted", "-j"]))?;
        let devices = booted_simulators(&booted);
        let udid = match (udid, &devices[..]) {
            (Some(u), _) if devices.iter().any(|(id, _)| id == u) => u.to_string(),
            (Some(u), _) => return Err(format!("simulator {u} isn't booted (xcrun simctl boot {u})")),
            (None, [(id, _)]) => id.clone(),
            (None, []) => return Err("no booted simulator (xcrun simctl boot <udid>)".into()),
            (None, _) => return Err(format!("several booted simulators ({}): say which with --device", devices.iter().map(|(id, n)| format!("{n} {id}")).collect::<Vec<_>>().join(", "))),
        };
        std::fs::create_dir_all(&traces).map_err(|e| format!("{}: {e}", traces.display()))?;
        Ok(Ios {
            udid,
            log: traces.join("signposts.ndjson"),
            stream: None,
            executables: Default::default(),
            events: Vec::new(),
            read: 0,
            ns_per_tick: ns_per_tick(),
            pid: None,
            measured_from: 0,
        })
    }

    pub fn udid(&self) -> &str {
        &self.udid
    }

    fn simctl(&self, args: &[&str]) -> Result<String, String> {
        let mut c = Command::new("xcrun");
        c.arg("simctl");
        for a in args {
            c.arg(if *a == "@" { self.udid.as_str() } else { a });
        }
        output(&mut c)
    }

    /// The simulator's name and runtime.
    pub fn describe(&self) -> Result<String, String> {
        let booted = output(Command::new("xcrun").args(["simctl", "list", "devices", "booted", "-j"]))?;
        Ok(booted_simulators(&booted).into_iter().find(|(id, _)| *id == self.udid).map_or_else(|| self.udid.clone(), |(_, name)| name))
    }

    /// The installed build: CFBundleShortVersionString (CFBundleVersion).
    pub fn build_of(&self, id: &str) -> Result<String, String> {
        let info = self.simctl(&["appinfo", "@", id]).map_err(|_| format!("{id} isn't installed on simulator {}", self.udid))?;
        let value = |key: &str| plist_value(&info, key);
        let version = value("CFBundleShortVersionString").ok_or_else(|| format!("{id} isn't installed on simulator {}", self.udid))?;
        Ok(format!("{version} ({})", value("CFBundleVersion").unwrap_or_default()))
    }

    /// Installs the Release build `twinui build ios --release` made.
    pub fn install(&self, project: &crate::project::Project) -> Result<(), String> {
        let product = crate::ios::product_name(&project.package);
        let out = project.out_dir("ios");
        let settings = output(Command::new("xcodebuild").current_dir(&out).args([
            "-project", &format!("{product}.xcodeproj"), "-scheme", &product, "-sdk", "iphonesimulator", "-configuration", "Release", "-showBuildSettings",
        ]))?;
        let setting = |key: &str| settings.lines().find_map(|l| l.trim().strip_prefix(&format!("{key} = ")).map(str::to_owned));
        let app = PathBuf::from(setting("TARGET_BUILD_DIR").ok_or("no TARGET_BUILD_DIR")?).join(setting("FULL_PRODUCT_NAME").ok_or("no FULL_PRODUCT_NAME")?);
        self.simctl(&["install", "@", &app.to_string_lossy()]).map(drop)
    }

    /// Once per app: its executable, for the signposts' predicate.
    pub fn prepare(&mut self, target: &Target) -> Result<(), String> {
        let info = self.simctl(&["appinfo", "@", &target.id])?;
        let exe = plist_value(&info, "CFBundleExecutable").ok_or_else(|| format!("{} isn't installed on simulator {}", target.id, self.udid))?;
        self.executables.insert(target.id.clone(), exe);
        Ok(())
    }

    /// The signposts' stream, started once, ready when `log` says it's filtering.
    fn stream(&mut self) -> Result<(), String> {
        if self.stream.is_some() {
            return Ok(());
        }
        let processes: Vec<String> = self.executables.values().map(|e| format!("process == \"{}\"", e.replace('"', "\\\""))).collect();
        let predicate = format!(
            "subsystem == \"com.apple.app_launch_measurement\" OR (subsystem == \"com.apple.UIKit\" AND category == \"UpdateCycle\" AND ({}))",
            processes.join(" OR ")
        );
        let file = std::fs::File::create(&self.log).map_err(|e| format!("{}: {e}", self.log.display()))?;
        let child = Command::new("xcrun")
            .args(["simctl", "spawn", &self.udid, "log", "stream", "--signpost", "--style", "ndjson", "--predicate", &predicate])
            .stdout(file)
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| format!("log stream: {e}"))?;
        self.stream = Some(child);
        self.poll(|_, text| text.contains("Filtering the log data"), "the signpost stream didn't start")
    }

    /// Reads what the stream has written since the last read.
    fn read_events(&mut self) -> String {
        let Ok(mut file) = std::fs::File::open(&self.log) else { return String::new() };
        let _ = file.seek(std::io::SeekFrom::Start(self.read));
        let mut text = String::new();
        let mut reader = std::io::BufReader::new(file);
        let mut line = String::new();
        while reader.read_line(&mut line).unwrap_or(0) > 0 {
            if !line.ends_with('\n') {
                break;
            }
            self.read += line.len() as u64;
            if let Ok(event) = serde_json::from_str::<Event>(&line) {
                self.events.push(event);
            }
            text.push_str(&line);
            line.clear();
        }
        text
    }

    /// Polls the stream every 20 ms until `done` (given the events and what was just read).
    fn poll(&mut self, mut done: impl FnMut(&Ios, &str) -> bool, problem: &str) -> Result<(), String> {
        let mut seen = String::new();
        for _ in 0..POLLS {
            seen.push_str(&self.read_events());
            if done(self, &seen) {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_millis(20));
        }
        Err(format!("{problem} within 10 s"))
    }

    /// The app's pid when it's running (launchd's UIKitApplication job for it).
    fn running_pid(&self, id: &str) -> Result<Option<u32>, String> {
        let list = self.simctl(&["spawn", "@", "launchctl", "list"])?;
        Ok(list.lines().find(|l| l.contains(&format!("UIKitApplication:{id}["))).and_then(|l| l.split('\t').next()?.trim().parse().ok()))
    }

    /// The iteration starts cold: every app measured terminated, until its process is gone.
    pub fn begin(&mut self, targets: &[Target]) -> Result<(), String> {
        self.stream()?;
        self.pid = None;
        for target in targets {
            let Some(pid) = self.running_pid(&target.id)? else { continue };
            let _ = self.simctl(&["terminate", "@", &target.id]);
            // A simulator's app is a process of the Mac's.
            let gone = (0..POLLS).any(|_| {
                let running = Command::new("ps").args(["-p", &pid.to_string()]).stdout(Stdio::null()).status().is_ok_and(|s| s.success());
                if running {
                    std::thread::sleep(std::time::Duration::from_millis(20));
                }
                !running
            });
            if !gone {
                return Err(format!("{} (pid {pid}) was still running 10 s after simctl terminate", target.id));
            }
        }
        Ok(())
    }

    pub fn measure(&mut self, target: &Target) -> Result<(), String> {
        self.read_events();
        self.events.clear();
        self.pid = self.running_pid(&target.id)?;
        self.measured_from = mach_now();
        Ok(())
    }

    /// Launches the app as the home screen does (simctl launch, through SpringBoard).
    pub fn launch(&mut self, target: &Target) -> Result<(), String> {
        let out = self.simctl(&["launch", "@", &target.id])?;
        self.pid = out.rsplit(": ").next().and_then(|p| p.trim().parse().ok());
        self.pid.map(drop).ok_or_else(|| format!("simctl launch {}: {}", target.id, out.trim()))
    }

    /// Ready checks, then the iteration's numbers: for a launch, the launch measurement's end
    /// (first frame, then responsive) from the app; then the app's frames idle.
    pub fn end(&mut self, target: &Target, launches: bool, iteration: u32, _keep: bool) -> Result<Measured, String> {
        let pid = self.pid.ok_or_else(|| format!("{} isn't running", target.id))?;
        if launches {
            self.poll(|ios, _| launch_ms(&ios.events, pid, ios.ns_per_tick).1.is_some(), &format!("{}, iteration {iteration}: no launch measurement", target.id))?;
        }
        let ns_per_tick = self.ns_per_tick;
        self.poll(
            |ios, _| {
                let last = ios.events.iter().filter(|e| e.process_id == pid && e.signpost_name == "UpdateSequence").map(|e| e.mach_timestamp).max().unwrap_or(ios.measured_from);
                (mach_now().saturating_sub(last)) as f64 * ns_per_tick / 1e6 > IDLE_MS
            },
            &format!("{}, iteration {iteration}: frames never idle", target.id),
        )?;
        let mut measured = Vec::new();
        if launches {
            let (first, responsive) = launch_ms(&self.events, pid, ns_per_tick);
            measured.extend(first.map(|v| ("startup_launch_ms", v)));
            measured.extend(responsive.map(|v| ("startup_responsive_ms", v)));
        } else {
            let frames: Vec<u64> = self.events.iter().filter(|e| e.process_id == pid && e.signpost_name == "UpdateSequence" && e.mach_timestamp >= self.measured_from).map(|e| e.mach_timestamp).collect();
            let scroll = scroll_metrics(&frames, ns_per_tick).ok_or_else(|| format!("{}, iteration {iteration}: the app drew no scrolling frames", target.id))?;
            measured.extend(scroll);
        }
        Ok(measured)
    }
}

impl Drop for Ios {
    fn drop(&mut self) {
        if let Some(mut child) = self.stream.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

/// The launch measurement for the app's process `pid`: to its first frame (SpringBoard's begin,
/// whose `begin_time` is when the launch was asked for, to the app's end) and until it was
/// responsive (that end's `end_time`), in ms.
pub fn launch_ms(events: &[Event], pid: u32, ns_per_tick: f64) -> (Option<f64>, Option<f64>) {
    let span = |name: &str, end_time_first: bool| -> Option<f64> {
        let end = events.iter().find(|e| e.signpost_name == name && e.signpost_type == "end" && e.process_id == pid)?;
        let begin = events.iter().find(|e| e.signpost_name == name && e.signpost_type == "begin" && e.signpost_id == end.signpost_id)?;
        // "IsForeground=1 AppVersion=1.0(1) 2153242825093": the begin_time is the last number.
        let begin_time: u64 = begin.event_message.split_whitespace().last()?.parse().ok()?;
        // "2153276124352 LaunchInfo=416 …": the responsive end's end_time is the first.
        let end_time = if end_time_first { end.event_message.split_whitespace().next().and_then(|n| n.parse().ok()).unwrap_or(end.mach_timestamp) } else { end.mach_timestamp };
        Some(end_time.checked_sub(begin_time)? as f64 * ns_per_tick / 1e6)
    };
    (span("ApplicationFirstFramePresentation", false), span("ApplicationFirstFramePresentationResponsive", true))
}

/// Scrolling as the app's main thread drew it (UIKit update cycles, mach ticks): runs of frames
/// closer than [`BURST_GAP_MS`] are gestures. Within them, frames per second, and late time per
/// second: each frame later than the next display refresh (the median gap) by more than half a
/// refresh counts how late it was. Not XCTest's hitch ratio, which needs the render server's
/// frames: a simulator has none (no Hitches instrument, no scroll signposts), so those are
/// named apart and a device's hitches need Instruments or XCTest on the device.
pub fn scroll_metrics(frames: &[u64], ns_per_tick: f64) -> Option<Vec<(&'static str, f64)>> {
    let mut ms: Vec<f64> = frames.iter().map(|&t| t as f64 * ns_per_tick / 1e6).collect();
    ms.sort_by(f64::total_cmp);
    let gaps: Vec<f64> = ms.windows(2).map(|w| w[1] - w[0]).filter(|g| *g < BURST_GAP_MS).collect();
    if gaps.is_empty() {
        return None;
    }
    let refresh = super::stats::median(&gaps);
    let span: f64 = gaps.iter().sum();
    // + 0.0: an empty sum is -0.0.
    let hitch: f64 = gaps.iter().filter(|g| **g > refresh * 1.5).map(|g| g - refresh).sum::<f64>() + 0.0;
    Some(vec![("scroll_main_fps", gaps.len() as f64 / (span / 1000.0)), ("scroll_main_late_ms_per_s", hitch / (span / 1000.0))])
}

/// `xcrun simctl list devices booted -j`: (udid, "name (runtime)").
fn booted_simulators(json: &str) -> Vec<(String, String)> {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(json) else { return Vec::new() };
    let mut out = Vec::new();
    for (runtime, devices) in value["devices"].as_object().into_iter().flatten() {
        // com.apple.CoreSimulator.SimRuntime.iOS-26-4 → iOS 26.4
        let runtime = runtime.rsplit('.').next().unwrap_or(runtime).replacen('-', " ", 1).replace('-', ".");
        for d in devices.as_array().into_iter().flatten() {
            if d["state"] == "Booted" {
                out.push((d["udid"].as_str().unwrap_or_default().to_string(), format!("{} ({runtime})", d["name"].as_str().unwrap_or("simulator"))));
            }
        }
    }
    out
}

/// A key's value in `simctl appinfo`'s old-style plist (`CFBundleVersion = 1;`, or quoted).
fn plist_value(info: &str, key: &str) -> Option<String> {
    info.lines().find_map(|l| l.trim().strip_prefix(&format!("{key} = "))).map(|v| v.trim_end_matches(';').trim_matches('"').to_string())
}

/// Now, on the signposts' clock: mach_continuous_time (mach_absolute_time stops while the Mac
/// sleeps, so it falls behind them).
#[cfg(target_os = "macos")]
fn mach_now() -> u64 {
    unsafe extern "C" {
        fn mach_continuous_time() -> u64;
    }
    // SAFETY: a libSystem function without arguments.
    unsafe { mach_continuous_time() }
}

#[cfg(not(target_os = "macos"))]
fn mach_now() -> u64 {
    0
}

#[cfg(target_os = "macos")]
fn ns_per_tick() -> f64 {
    #[repr(C)]
    struct Timebase {
        numer: u32,
        denom: u32,
    }
    unsafe extern "C" {
        fn mach_timebase_info(info: *mut Timebase) -> i32;
    }
    let mut t = Timebase { numer: 1, denom: 1 };
    // SAFETY: fills the struct it's given.
    unsafe { mach_timebase_info(&mut t) };
    f64::from(t.numer) / f64::from(t.denom)
}

#[cfg(not(target_os = "macos"))]
fn ns_per_tick() -> f64 {
    125.0 / 3.0
}

fn output(command: &mut Command) -> Result<String, String> {
    let out = command.output().map_err(|e| format!("{:?}: {e}", command.get_program()))?;
    if !out.status.success() {
        return Err(format!("{:?} failed: {}{}", command.get_args().collect::<Vec<_>>(), String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f64 = 125.0 / 3.0;

    fn events(ndjson: &str) -> Vec<Event> {
        ndjson.lines().filter_map(|l| serde_json::from_str(l).ok()).collect()
    }

    /// A real launch of Settings on the iPhone 17 Pro simulator (iOS 26.4), from `log stream`:
    /// two begins from SpringBoard, the ends from the app. Instruments' os_signpost table has the
    /// same launch as ApplicationFirstFramePresentation, 1200.50 ms.
    #[test]
    fn a_real_launch() {
        let e = events(include_str!("../../tests/fixtures/bench/launch.ndjson"));
        let (first, responsive) = launch_ms(&e, 19233, TICK);
        assert!((first.unwrap() - 1200.50).abs() < 0.01, "{first:?}");
        assert!((responsive.unwrap() - 1387.47).abs() < 0.01, "{responsive:?}");
        // Another process's launch isn't this one's.
        assert_eq!(launch_ms(&e, 1, TICK), (None, None));
    }

    /// Frames 16.67 ms apart, two of them late by a refresh, in two gestures with a pause between.
    #[test]
    fn scrolling_counts_frames_and_hitches() {
        let refresh = 16.666_666_7;
        let ticks = |ms: f64| (ms * 1e6 / TICK) as u64;
        let mut t = 1000.0;
        let mut frames = Vec::new();
        for gesture in 0..2 {
            for i in 0..30 {
                frames.push(ticks(t));
                t += if i == 10 { 2.0 * refresh } else { refresh };
            }
            t += 800.0 + gesture as f64;
        }
        let m = scroll_metrics(&frames, TICK).unwrap();
        // 58 gaps over 56 + 2 × 2 refreshes; 2 hitches of one refresh each.
        let span_s = 60.0 * refresh / 1000.0;
        assert_eq!((m[0].0, m[1].0), ("scroll_main_fps", "scroll_main_late_ms_per_s"));
        assert!((m[0].1 - 58.0 / span_s).abs() < 0.01, "{m:?}");
        assert!((m[1].1 - 2.0 * refresh / span_s).abs() < 0.01, "{m:?}");
        assert_eq!(scroll_metrics(&frames[..1], TICK), None);
    }

    #[test]
    fn simulators_and_app_info() {
        let json = r#"{"devices":{"com.apple.CoreSimulator.SimRuntime.iOS-26-4":[{"udid":"A00C","name":"iPhone 17 Pro","state":"Booted"},{"udid":"B","name":"x","state":"Shutdown"}]}}"#;
        assert_eq!(booted_simulators(json), vec![("A00C".to_string(), "iPhone 17 Pro (iOS 26.4)".to_string())]);
        let info = "{\n    CFBundleExecutable = \"Back to Safety\";\n    CFBundleShortVersionString = \"1.4.0\";\n    CFBundleVersion = 42;\n}";
        assert_eq!(plist_value(info, "CFBundleExecutable").as_deref(), Some("Back to Safety"));
        assert_eq!(plist_value(info, "CFBundleVersion").as_deref(), Some("42"));
    }
}
