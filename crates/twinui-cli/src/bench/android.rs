//! Android: adb drives the device, Perfetto records each iteration's measured steps.

use super::{perfetto, Compilation, Measured, Target};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const CONFIG_ON_DEVICE: &str = "/data/local/tmp/twinui-bench.pbtxt";
const TRACE_ON_DEVICE: &str = "/data/misc/perfetto-traces/twinui-bench.pftrace";
/// A ready check gives up after this many polls of 20 ms (10 s).
const POLLS: u32 = 500;

pub struct Android {
    adb: String,
    serial: String,
    traces: PathBuf,
    /// The running iteration: its trace's perfetto pid, the app's pid when it was already running,
    /// and the device's clock when it began (for the launch line).
    perfetto: Option<u32>,
    app_pid: Option<u32>,
    began: String,
    /// Each app's launcher activity.
    activities: std::collections::HashMap<String, String>,
}

impl Android {
    pub fn connect(serial: Option<&str>, traces: PathBuf) -> Result<Android, String> {
        let adb = std::env::var("ANDROID_HOME").map(|home| format!("{home}/platform-tools/adb")).unwrap_or_else(|_| "adb".into());
        let serial = match serial {
            Some(s) => s.to_string(),
            None => {
                let out = output(Command::new(&adb).arg("devices"))?;
                let devices: Vec<&str> = out.lines().skip(1).filter_map(|l| l.strip_suffix("\tdevice")).collect();
                match devices[..] {
                    [one] => one.to_string(),
                    [] => return Err("no Android device or emulator (adb devices)".into()),
                    _ => return Err(format!("several Android devices ({}): say which with --device", devices.join(", "))),
                }
            }
        };
        std::fs::create_dir_all(&traces).map_err(|e| format!("{}: {e}", traces.display()))?;
        Ok(Android { adb, serial, traces, perfetto: None, app_pid: None, began: String::new(), activities: Default::default() })
    }

    pub fn serial(&self) -> &str {
        &self.serial
    }

    fn shell(&self, script: &str) -> Result<String, String> {
        output(Command::new(&self.adb).args(["-s", &self.serial, "shell", script]))
    }

    /// The ABI to build for (arm64-v8a on an Apple silicon emulator, x86_64 on a PC's).
    pub fn abi(&self) -> Result<String, String> {
        Ok(self.shell("getprop ro.product.cpu.abi")?.trim().to_string())
    }

    pub fn install(&self, apk: &Path) -> Result<(), String> {
        output(Command::new(&self.adb).args(["-s", &self.serial, "install", "-r"]).arg(apk)).map(drop)
    }

    /// The emulator's AVD (or the phone's model) and its API level.
    pub fn describe(&self) -> Result<String, String> {
        let out = self.shell("echo \"$(getprop ro.boot.qemu.avd_name)|$(getprop ro.kernel.qemu.avd_name)|$(getprop ro.product.model)|$(getprop ro.build.version.sdk)\"")?;
        let parts: Vec<&str> = out.trim().split('|').collect();
        let name = parts[..3].iter().find(|p| !p.is_empty()).copied().unwrap_or("android");
        Ok(format!("{name} (API {})", parts.get(3).unwrap_or(&"?")))
    }

    /// The installed build: versionName (versionCode).
    pub fn build_of(&self, id: &str) -> Result<String, String> {
        let out = self.shell(&format!("dumpsys package {id} | grep -m2 -E 'versionCode=|versionName='"))?;
        let field = |key: &str| out.split_whitespace().find_map(|w| w.strip_prefix(key)).map(str::to_owned);
        let name = field("versionName=").ok_or_else(|| format!("{id} isn't installed on {}", self.serial))?;
        Ok(format!("{name} ({})", field("versionCode=").unwrap_or_default()))
    }

    /// Once per app, before its iterations: the compiled state (`none`: as an adb install runs,
    /// `baseline`: its Baseline Profile compiled, as a store install runs), the config on the
    /// device, and the screen on.
    pub fn prepare(&mut self, target: &Target, compilation: Compilation) -> Result<(), String> {
        let id = &target.id;
        let resolved = self.shell(&format!("cmd package resolve-activity --brief -a android.intent.action.MAIN -c android.intent.category.LAUNCHER {id}"))?;
        let activity = resolved.lines().last().map(str::trim).filter(|l| l.starts_with(&format!("{id}/"))).ok_or_else(|| format!("{id} has no launcher activity on {}: is it installed?", self.serial))?;
        self.activities.insert(id.clone(), activity.to_string());
        let mut script = format!("input keyevent KEYCODE_WAKEUP; wm dismiss-keyguard; cmd package compile --reset {id} >/dev/null");
        if compilation == Compilation::Baseline {
            // As Macrobenchmark's CompilationMode.Partial(Require): the profile installed by
            // profileinstaller, then compiled.
            script.push_str(&format!(
                "; r=$(am broadcast -a androidx.profileinstaller.action.INSTALL_PROFILE {id}/androidx.profileinstaller.ProfileInstallReceiver | grep -o 'result=[0-9]*'); \
                 case $r in result=1|result=10) cmd package compile -f -m speed-profile {id} >/dev/null;; *) echo \"no-profile $r\";; esac"
            ));
        }
        // An app without a Baseline Profile (or profileinstaller) is measured without one, beside
        // the apps that have theirs: what a store install gives each.
        if let Some(line) = self.shell(&script)?.lines().find(|l| l.starts_with("no-profile")) {
            eprintln!("twinui: {id} installed no Baseline Profile ({}): measured without one", line.trim_start_matches("no-profile ").trim());
        }
        let mut push = Command::new(&self.adb);
        push.args(["-s", &self.serial, "shell", &format!("cat > {CONFIG_ON_DEVICE}")]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        let mut child = push.spawn().map_err(|e| format!("{}: {e}", self.adb))?;
        std::io::Write::write_all(child.stdin.as_mut().unwrap(), perfetto::CONFIG.as_bytes()).map_err(|e| e.to_string())?;
        drop(child.stdin.take());
        let out = child.wait_with_output().map_err(|e| e.to_string())?;
        if !out.status.success() {
            return Err(format!("writing the trace config: {}", String::from_utf8_lossy(&out.stderr)));
        }
        Ok(())
    }

    /// The iteration starts cold: every app measured stopped, until its process is gone, and
    /// this one's shader cache
    /// and the kernel's page cache dropped (as Macrobenchmark's cold start): the shader cache by
    /// profileinstaller when the app has it (result 14: dropped), else as root, where profileinstaller
    /// would (the app's code_cache).
    pub fn begin(&mut self, target: &Target, targets: &[Target]) -> Result<(), String> {
        let id = &target.id;
        let ids = targets.iter().map(|t| t.id.as_str()).collect::<Vec<_>>().join(" ");
        let others: String = targets.iter().filter(|t| t.id != *id).map(|t| format!("am force-stop {}; ", t.id)).collect();
        // The broadcast starts the app's process to deliver it, so the app is stopped after it.
        let out = self.shell(&format!(
            "am broadcast -a androidx.profileinstaller.action.BENCHMARK_OPERATION -e EXTRA_BENCHMARK_OPERATION DROP_SHADER_CACHE {id}/androidx.profileinstaller.ProfileInstallReceiver 2>/dev/null | grep -q 'result=14' \\
             || su 0 sh -c 'rm -rf /data/user/0/{id}/code_cache/*' >/dev/null 2>&1; \\
             {others}am force-stop {id}; i=0; while pidof {ids} >/dev/null; do i=$((i+1)); [ $i -gt {POLLS} ] && {{ echo 'still running'; exit 3; }}; sleep 0.02; done; \\
             su 0 sh -c 'echo 3 > /proc/sys/vm/drop_caches' >/dev/null 2>&1; true"
        ))?;
        if out.contains("still running") {
            return Err(format!("{ids} still running 10 s after am force-stop"));
        }
        Ok(())
    }

    /// Starts the trace, once its data sources are recording (`--background-wait`).
    pub fn measure(&mut self, target: &Target) -> Result<(), String> {
        let out = self.shell(&format!(
            "rm -f {TRACE_ON_DEVICE}; echo \"app=$(pidof {id})\"; echo \"now=$(date +%s.%N | cut -c1-14)\"; \
             cat {CONFIG_ON_DEVICE} | perfetto --txt -c - -o {TRACE_ON_DEVICE} --background-wait 2>&1",
            id = target.id
        ))?;
        self.app_pid = out.lines().find_map(|l| l.strip_prefix("app=")).and_then(|p| p.trim().parse().ok());
        self.began = out.lines().find_map(|l| l.strip_prefix("now=")).unwrap_or_default().trim().to_string();
        self.perfetto = out.lines().rev().find_map(|l| l.trim().parse().ok());
        if self.perfetto.is_none() {
            return Err(format!("perfetto didn't start: {}", out.trim()));
        }
        Ok(())
    }

    /// Launches the app as the home screen does, and as Macrobenchmark's startActivityAndWait: the
    /// launcher's intent in a new, cleared task, until the system says it's launched (`-W`).
    pub fn launch(&mut self, target: &Target) -> Result<(), String> {
        let activity = &self.activities[&target.id];
        let out = self.shell(&format!("am start -W -a android.intent.action.MAIN -c android.intent.category.LAUNCHER -f 0x10008000 -n {activity}"))?;
        if !out.contains("Status: ok") {
            return Err(format!("am start {activity}: {}", out.trim()));
        }
        Ok(())
    }

    /// Ready checks, then the trace stopped and read: for a launch, the system's launch line for
    /// the app (`Displayed`); then the app's frames idle (its frame count the same over two polls
    /// 100 ms apart).
    pub fn end(&mut self, target: &Target, launches: bool, iteration: u32, keep: bool) -> Result<Measured, String> {
        let id = &target.id;
        if launches && self.app_pid.is_some() {
            let perfetto = self.perfetto.take().unwrap_or(0);
            let _ = self.shell(&format!("kill -TERM {perfetto}"));
            return Err(format!("{id}, iteration {iteration}: its process was running before the launch, so it wasn't a cold start (did something start it?)"));
        }
        let mut script = String::new();
        if launches {
            script.push_str(&format!(
                "i=0; until logcat -d -b system,main -v epoch -T '{began}' -s ActivityTaskManager:I | grep -q 'Displayed {id}/'; do \
                 i=$((i+1)); [ $i -gt {POLLS} ] && {{ echo 'no launch event'; break; }}; sleep 0.02; done; ",
                began = self.began
            ));
        }
        script.push_str(&format!(
            "last=x; i=0; while true; do n=$(dumpsys gfxinfo {id} | grep -m1 'Total frames rendered'); [ \"$n\" = \"$last\" ] && break; last=$n; \
             i=$((i+1)); [ $i -gt 100 ] && {{ echo 'frames never idle'; break; }}; sleep 0.1; done; \
             kill -TERM {p}; i=0; while [ -d /proc/{p} ]; do i=$((i+1)); [ $i -gt {POLLS} ] && {{ echo 'perfetto never stopped'; break; }}; sleep 0.02; done",
            p = self.perfetto.take().unwrap_or(0)
        ));
        let out = self.shell(&script)?;
        for problem in ["no launch event", "frames never idle", "perfetto never stopped"] {
            if out.contains(problem) {
                return Err(format!("{id}, iteration {iteration}: {problem} within 10 s"));
            }
        }
        let local = self.traces.join(format!("{}-{iteration:03}.pftrace", target.name));
        output(Command::new(&self.adb).args(["-s", &self.serial, "pull", TRACE_ON_DEVICE]).arg(&local))?;
        let trace = std::fs::read(&local).map_err(|e| format!("{}: {e}", local.display()))?;
        if !keep {
            let _ = std::fs::remove_file(&local);
        }
        let it = perfetto::read(&trace, id, self.app_pid).map_err(|e| format!("{}: {e}", local.display()))?;
        let mut measured = Vec::new();
        if launches {
            let ttid = it.ttid_ms.ok_or_else(|| format!("{}: no Displayed line for {id}", local.display()))?;
            measured.push(("startup_ttid_ms", ttid));
            measured.extend(it.ttfd_ms.map(|v| ("startup_ttfd_ms", v)));
            measured.extend(it.main_cpu_ms.map(|v| ("startup_main_cpu_ms", v)));
        } else {
            if it.frames.is_empty() {
                return Err(format!("{}: no frames from {id} (pid {:?})", local.display(), it.pid));
            }
            measured.extend(perfetto::frame_metrics(&it.frames));
            // The main thread's time on a CPU over the measured steps.
            measured.extend(it.main_cpu_ms.map(|v| ("main_cpu_ms", v)));
        }
        Ok(measured)
    }
}

fn output(command: &mut Command) -> Result<String, String> {
    let out = command.output().map_err(|e| format!("{:?}: {e}", command.get_program()))?;
    if !out.status.success() {
        return Err(format!("{:?} failed: {}{}", command.get_args().collect::<Vec<_>>(), String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr)));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
