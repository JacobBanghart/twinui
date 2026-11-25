//! `twinui bench`: an app's startup and scrolling, measured the same way on Android and iOS.
//!
//! A journey is a Maestro flow (one YAML for both platforms; Maestro's own waits). One Maestro
//! session runs every iteration; between the journey's parts it calls back here (flow.rs,
//! server.rs) and the CLI stops the app until its process is gone, starts the OS's recording,
//! and after the measured steps waits for ready checks (the launch event, frames idle) and
//! stops it. The numbers are the OS's, from underneath: Perfetto on Android (perfetto.rs),
//! xctrace on iOS (ios.rs). Each iteration's numbers go to target/bench/<run>/results.jsonl,
//! and a table compares the apps (stats.rs).

mod android;
mod flow;
mod ios;
mod perfetto;
mod proto;
mod server;
mod stats;

use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Instant;

pub const USAGE: &str = "usage: twinui bench [--platform android|ios] [--app <dir> | --id [name=]<package-or-bundle>] [--compare [name=]<package-or-bundle>]…\n                    [--flow <yaml> | --scroll] [--iterations N] [--device <serial-or-udid>] [--compilation none|baseline] [--no-build] [--keep-traces] [--out <dir>]\n       twinui bench stats [--baseline <app>] <results.jsonl>...";

/// One iteration's numbers: metric names and values.
pub type Measured = Vec<(&'static str, f64)>;

/// An app measured: its name in the results and its package or bundle id.
#[derive(Clone, Debug, PartialEq)]
pub struct Target {
    pub name: String,
    pub id: String,
}

impl Target {
    /// `name=id`, or an id (named by its last part).
    fn parse(value: &str) -> Target {
        match value.split_once('=') {
            Some((name, id)) => Target { name: name.into(), id: id.into() },
            None => Target { name: value.rsplit('.').next().unwrap_or(value).into(), id: value.into() },
        }
    }
}

/// Android's compiled state for the iterations (Macrobenchmark's CompilationMode).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Compilation {
    None,
    Baseline,
}

#[derive(Debug, PartialEq)]
struct Options {
    platform: String,
    app: Option<PathBuf>,
    id: Option<Target>,
    /// The apps compared with it (`--compare`, once or more), interleaved with it.
    compare: Vec<Target>,
    flow: Option<PathBuf>,
    /// The scroll journey from twinui.toml's `[bench] scroll-through`.
    scroll: bool,
    iterations: u32,
    device: Option<String>,
    compilation: Compilation,
    build: bool,
    keep_traces: bool,
    out: Option<PathBuf>,
}

fn options(mut args: impl Iterator<Item = String>) -> Result<Options, String> {
    let mut o = Options {
        platform: "android".into(),
        app: None,
        id: None,
        compare: Vec::new(),
        flow: None,
        scroll: false,
        iterations: 10,
        device: None,
        compilation: Compilation::None,
        build: true,
        keep_traces: false,
        out: None,
    };
    while let Some(flag) = args.next() {
        match flag.as_str() {
            "--no-build" => o.build = false,
            "--keep-traces" => o.keep_traces = true,
            "--scroll" => o.scroll = true,
            _ => {
                let value = args.next().ok_or_else(|| format!("{flag} needs a value\n{USAGE}"))?;
                match flag.as_str() {
                    "--platform" if value == "android" || value == "ios" => o.platform = value,
                    "--platform" => return Err(format!("--platform is android or ios, not {value}")),
                    "--app" => o.app = Some(value.into()),
                    "--id" => o.id = Some(Target::parse(&value)),
                    "--compare" => o.compare.push(Target::parse(&value)),
                    "--flow" => o.flow = Some(value.into()),
                    "--iterations" => o.iterations = value.parse().ok().filter(|n| *n > 0).ok_or_else(|| format!("--iterations takes a number above 0, not {value}"))?,
                    "--device" => o.device = Some(value),
                    "--compilation" => {
                        o.compilation = match value.as_str() {
                            "none" => Compilation::None,
                            "baseline" => Compilation::Baseline,
                            _ => return Err(format!("--compilation is none or baseline, not {value}")),
                        }
                    }
                    "--out" => o.out = Some(value.into()),
                    _ => return Err(format!("unknown option {flag}\n{USAGE}")),
                }
            }
        }
    }
    if o.app.is_some() && o.id.is_some() {
        return Err("--app and --id both name the app: give one".into());
    }
    if o.scroll && (o.flow.is_some() || o.id.is_some()) {
        return Err("--scroll is the app's own journey (twinui.toml's [bench] scroll-through): not with --flow or --id".into());
    }
    if o.compilation == Compilation::Baseline && o.platform == "ios" {
        return Err("--compilation is Android's".into());
    }
    Ok(o)
}

pub fn run(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    let mut args = args.by_ref().peekable();
    if matches!(args.peek().map(String::as_str), Some("--help" | "-h")) {
        println!("{USAGE}\n\nUsing it: docs/using-twinui.md, \"Measuring startup and scrolling\".");
        return Ok(());
    }
    if args.peek().map(String::as_str) == Some("stats") {
        args.next();
        return stats_command(args);
    }
    let o = options(args)?;

    // The apps: the twinui app (built and installed unless --no-build) or an installed one, and
    // the one compared with it.
    let project = match (&o.app, &o.id) {
        (_, Some(_)) => None,
        (app, None) => {
            let project = crate::project::Project::load(app.as_deref().unwrap_or(std::path::Path::new(".")))?;
            project.check_versions()?;
            Some(project)
        }
    };
    let mut targets = vec![match (&project, &o.id) {
        (Some(p), _) => Target { name: p.package.clone(), id: p.config.app.id.clone() },
        (None, Some(t)) => t.clone(),
        (None, None) => unreachable!(),
    }];
    targets.extend(o.compare.clone());
    if let Some(twice) = targets.iter().enumerate().find(|(i, t)| targets[..*i].iter().any(|u| u.name == t.name)) {
        return Err(format!("two apps are named {}: name them (--compare name=id)", twice.1.name));
    }

    let journey_text = match (&o.flow, &project) {
        (Some(path), _) => std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?,
        (None, Some(project)) if o.scroll => flow::scroll_through(&crate::ios::Bench::load(&project.config.sections)?.scroll_through),
        _ => flow::COLD_LAUNCH.to_string(),
    };
    let journey = flow::Journey::parse(&journey_text).map_err(|e| format!("{}: {e}", o.flow.as_ref().map_or("the cold launch".into(), |p| p.display().to_string())))?;
    let journey_name = match &o.flow {
        Some(path) => path.file_stem().map_or("flow".into(), |s| s.to_string_lossy().into_owned()),
        None if o.scroll => "scroll".into(),
        None => "cold-launch".into(),
    };

    let run_name = format!("{}-{}-{}", o.platform, journey_name, timestamp());
    let out = match &o.out {
        Some(dir) => dir.clone(),
        None => std::env::current_dir().map_err(|e| e.to_string())?.join("target/bench").join(&run_name),
    };
    std::fs::create_dir_all(&out).map_err(|e| format!("{}: {e}", out.display()))?;

    let mut device = match o.platform.as_str() {
        "android" => Device::Android(android::Android::connect(o.device.as_deref(), out.join("traces"))?),
        _ => Device::Ios(ios::Ios::connect(o.device.as_deref(), out.join("traces"))?),
    };
    if let (Some(project), true) = (&project, o.build) {
        std::env::set_current_dir(&project.dir).map_err(|e| format!("{}: {e}", project.dir.display()))?;
        match &device {
            Device::Android(a) => {
                let apk = crate::android::build(project, &crate::android::Options { abis: vec![a.abi()?], release: true })?;
                a.install(&apk)?;
            }
            Device::Ios(i) => {
                crate::ios::build(project, true, false)?;
                i.install(project)?;
            }
        }
    }
    let described = device.describe()?;
    let mut builds = Vec::new();
    for t in &targets {
        builds.push(device.build_of(&t.id)?);
        device.prepare(t, o.compilation)?;
    }
    let variant = match (o.platform.as_str(), o.compilation) {
        ("ios", _) => "release",
        (_, Compilation::None) => "none",
        (_, Compilation::Baseline) => "baseline",
    };

    // Interleaved, A B B A, so drift on the device falls on both apps alike.
    let mut order = Vec::new();
    for i in 0..o.iterations {
        let mut round: Vec<usize> = (0..targets.len()).collect();
        if i % 2 == 1 {
            round.reverse();
        }
        order.extend(round.into_iter().map(|t| (t, targets[t].id.clone(), i)));
    }
    let listener = TcpListener::bind("127.0.0.1:0").map_err(|e| format!("hook server: {e}"))?;
    let port = listener.local_addr().map_err(|e| e.to_string())?.port();
    let flows = out.join("flows");
    let run_flow = flow::write(&flows, &journey, &order, &format!("http://127.0.0.1:{port}"))?;

    let results_path = out.join("results.jsonl");
    let mut results = std::fs::File::create(&results_path).map_err(|e| format!("{}: {e}", results_path.display()))?;
    let mut records = Vec::new();
    let mut walls = Vec::new();
    let mut began = Instant::now();
    eprintln!("twinui: {} iterations of {journey_name} on {described}, {}", order.len(), targets.iter().map(|t| t.id.as_str()).collect::<Vec<_>>().join(" vs "));

    let log_path = out.join("maestro.log");
    let log = std::fs::File::create(&log_path).map_err(|e| format!("{}: {e}", log_path.display()))?;
    let mut maestro = Command::new("maestro");
    if let Some(serial) = device.maestro_device() {
        maestro.arg("--device").arg(serial);
    }
    maestro
        .arg("test")
        .arg(&run_flow)
        .env("MAESTRO_CLI_NO_ANALYTICS", "1")
        .env("MAESTRO_CLI_ANALYSIS_NOTIFICATION_DISABLED", "true")
        .stdin(Stdio::null())
        .stdout(log.try_clone().map_err(|e| e.to_string())?)
        .stderr(log);
    let mut child = maestro.spawn().map_err(|e| format!("maestro: {e} (is Maestro installed? https://maestro.dev)"))?;
    let waiter = std::thread::spawn(move || {
        let status = child.wait();
        server::stop(port);
        status
    });
    let launches = journey.launches();
    let start = Instant::now();
    let served = server::serve(&listener, |hook| {
        let target = targets.get(hook.target).ok_or("no such target")?;
        match hook.step.as_str() {
            "begin" => {
                began = Instant::now();
                device.begin(target, &targets)
            }
            "measure" => device.measure(target),
            "launch" => device.launch(target),
            "end" => {
                let measured = device.end(target, launches, hook.iteration, o.keep_traces)?;
                walls.push(began.elapsed().as_secs_f64());
                for (metric, value) in measured {
                    let record = stats::Record {
                        platform: o.platform.clone(),
                        app: target.name.clone(),
                        variant: variant.into(),
                        metric: metric.into(),
                        iteration: hook.iteration,
                        value,
                        build: builds[hook.target].clone(),
                        device: described.clone(),
                    };
                    let line = serde_json::to_string(&record).map_err(|e| e.to_string())?;
                    std::io::Write::write_all(&mut results, format!("{line}\n").as_bytes()).map_err(|e| e.to_string())?;
                    records.push(record);
                }
                eprintln!("twinui: {} {}/{}: {}", target.name, hook.iteration + 1, o.iterations, records.iter().rev().take_while(|r| r.iteration == hook.iteration && r.app == target.name).map(|r| format!("{} {:.1}", r.metric, r.value)).collect::<Vec<_>>().join(", "));
                Ok(())
            }
            other => Err(format!("no hook step {other}")),
        }
    });
    let status = waiter.join().map_err(|_| "maestro's waiter panicked")?.map_err(|e| format!("maestro: {e}"))?;
    served?;
    let total = start.elapsed().as_secs_f64();
    if !status.success() || walls.len() != order.len() {
        let log = std::fs::read_to_string(&log_path).unwrap_or_default();
        let tail: Vec<&str> = log.lines().rev().take(25).collect();
        return Err(format!(
            "maestro {status}, after {} of {} iterations; its log ({}) ends:\n{}",
            walls.len(),
            order.len(),
            log_path.display(),
            tail.into_iter().rev().collect::<Vec<_>>().join("\n")
        ));
    }
    print!("{}", stats::table(&records, Some(&targets[0].name))?);
    println!(
        "{} iterations in {total:.0} s: {:.1} s each from stopping the app to the numbers (median), {:.1} s each with Maestro's steps between",
        order.len(),
        stats::median(&walls),
        total / order.len() as f64
    );
    eprintln!("twinui: {}", results_path.display());
    Ok(())
}

/// `twinui bench stats`: the table for results already written, by this or another harness that
/// writes the same shape.
fn stats_command(mut args: impl Iterator<Item = String>) -> Result<(), String> {
    let mut baseline = None;
    let mut paths = Vec::new();
    while let Some(arg) = args.next() {
        if arg == "--baseline" {
            baseline = Some(args.next().ok_or("--baseline needs an app")?);
        } else {
            paths.push(PathBuf::from(arg));
        }
    }
    if paths.is_empty() {
        return Err(USAGE.into());
    }
    print!("{}", stats::table(&stats::read(&paths)?, baseline.as_deref())?);
    Ok(())
}

enum Device {
    Android(android::Android),
    Ios(ios::Ios),
}

impl Device {
    fn maestro_device(&self) -> Option<&str> {
        match self {
            Device::Android(a) => Some(a.serial()),
            Device::Ios(i) => Some(i.udid()),
        }
    }

    fn describe(&self) -> Result<String, String> {
        match self {
            Device::Android(a) => a.describe(),
            Device::Ios(i) => i.describe(),
        }
    }

    fn build_of(&self, id: &str) -> Result<String, String> {
        match self {
            Device::Android(a) => a.build_of(id),
            Device::Ios(i) => i.build_of(id),
        }
    }

    fn prepare(&mut self, target: &Target, compilation: Compilation) -> Result<(), String> {
        match self {
            Device::Android(a) => a.prepare(target, compilation),
            Device::Ios(i) => i.prepare(target),
        }
    }

    fn begin(&mut self, target: &Target, targets: &[Target]) -> Result<(), String> {
        match self {
            Device::Android(a) => a.begin(target, targets),
            Device::Ios(i) => i.begin(targets),
        }
    }

    fn measure(&mut self, target: &Target) -> Result<(), String> {
        match self {
            Device::Android(a) => a.measure(target),
            Device::Ios(i) => i.measure(target),
        }
    }

    fn launch(&mut self, target: &Target) -> Result<(), String> {
        match self {
            Device::Android(a) => a.launch(target),
            Device::Ios(i) => i.launch(target),
        }
    }

    fn end(&mut self, target: &Target, launches: bool, iteration: u32, keep: bool) -> Result<Measured, String> {
        match self {
            Device::Android(a) => a.end(target, launches, iteration, keep),
            Device::Ios(i) => i.end(target, launches, iteration, keep),
        }
    }
}

/// UTC, as yyyymmdd-hhmmss, for the run's directory.
fn timestamp() -> String {
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
    let (days, rem) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Days to a civil date (Howard Hinnant's algorithm).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}{month:02}{day:02}-{:02}{:02}{:02}", rem / 3600, rem % 3600 / 60, rem % 60)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Options, String> {
        options(args.iter().map(|a| a.to_string()))
    }

    #[test]
    fn options_parse() {
        let o = parse(&["--platform", "ios", "--id", "notes=dev.twinui.notes", "--compare", "com.example.app", "--iterations", "20", "--no-build"]).unwrap();
        assert_eq!(o.platform, "ios");
        assert_eq!(o.id, Some(Target { name: "notes".into(), id: "dev.twinui.notes".into() }));
        assert_eq!(o.compare, vec![Target { name: "app".into(), id: "com.example.app".into() }]);
        assert_eq!((o.iterations, o.build), (20, false));
        assert_eq!(parse(&[]).unwrap().compilation, Compilation::None);
        assert_eq!(parse(&["--compilation", "baseline"]).unwrap().compilation, Compilation::Baseline);
        assert!(parse(&["--platform", "web"]).unwrap_err().contains("android or ios"));
        assert!(parse(&["--iterations", "0"]).unwrap_err().contains("above 0"));
        assert!(parse(&["--app", "x", "--id", "y"]).unwrap_err().contains("give one"));
        assert!(parse(&["--platform", "ios", "--compilation", "baseline"]).unwrap_err().contains("Android's"));
        assert!(parse(&["--flow"]).unwrap_err().starts_with("--flow needs a value"));
        assert!(parse(&["--scroll"]).unwrap().scroll);
        assert!(parse(&["--scroll", "--flow", "x.yaml"]).unwrap_err().contains("not with --flow"));
    }

    #[test]
    fn the_timestamp_is_a_date() {
        let t = timestamp();
        assert_eq!(t.len(), 15, "{t}");
        assert!(t.starts_with("20") && t.as_bytes()[8] == b'-', "{t}");
    }
}
