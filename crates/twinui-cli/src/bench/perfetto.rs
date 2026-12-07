//! Android's numbers, from a Perfetto trace recorded around an iteration: the system's launch
//! events (ActivityTaskManager's `Displayed`, TTID, and `Fully drawn`, TTFD, as logcat has them),
//! the app's main thread's time on a CPU (sched_switch), and SurfaceFlinger's FrameTimeline for
//! the app's frames.

use super::proto::{fields, Value};

/// What `twinui bench` records on Android: the scheduler, the app's frames as SurfaceFlinger saw
/// them, and the system's launch lines from logcat. Piped to `perfetto --txt -c -`.
pub const CONFIG: &str = r#"buffers { size_kb: 65536 fill_policy: DISCARD }
buffers { size_kb: 4096 fill_policy: DISCARD }
data_sources { config { name: "linux.ftrace" target_buffer: 0 ftrace_config { ftrace_events: "sched/sched_switch" compact_sched { enabled: false } } } }
data_sources { config { name: "android.surfaceflinger.frametimeline" target_buffer: 1 } }
data_sources { config { name: "android.log" target_buffer: 1 android_log_config { log_ids: LID_DEFAULT log_ids: LID_SYSTEM filter_tags: "ActivityTaskManager" filter_tags: "ActivityManager" } } }
duration_ms: 120000
"#;

// TracePacket
const PACKET: u32 = 1;
const TIMESTAMP: u32 = 8;
const FTRACE_EVENTS: u32 = 1;
const ANDROID_LOG: u32 = 39;
const FRAME_TIMELINE_EVENT: u32 = 76;
// FtraceEventBundle, FtraceEvent, SchedSwitchFtraceEvent
const BUNDLE_CPU: u32 = 1;
const BUNDLE_EVENT: u32 = 2;
const EVENT_TIMESTAMP: u32 = 1;
const EVENT_SCHED_SWITCH: u32 = 4;
const SWITCH_PREV_PID: u32 = 2;
const SWITCH_NEXT_PID: u32 = 6;
// AndroidLogPacket, LogEvent
const LOG_EVENT: u32 = 1;
const LOG_PID: u32 = 2;
const LOG_TAG: u32 = 6;
const LOG_MESSAGE: u32 = 8;
// FrameTimelineEvent
const ACTUAL_SURFACE_FRAME_START: u32 = 4;
const FRAME_END: u32 = 5;
const FRAME_COOKIE: u32 = 1;
const FRAME_PID: u32 = 4;
const FRAME_JANK_TYPE: u32 = 9;
// FrameTimelineEvent.JankType: the app's own lateness. The others are SurfaceFlinger's (its
// deadlines, its prediction), the display's, stuffing (a consequence of an earlier frame), or
// unknown (what nearly every frame on an emulator is, whatever the app does).
const JANK_APP_DEADLINE_MISSED: u64 = 64;

/// One of the app's frames, as FrameTimeline saw it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub start_ns: u64,
    pub dur_ns: u64,
    pub janky: bool,
}

/// What one iteration's trace says about the app.
#[derive(Debug, Default, PartialEq)]
pub struct Iteration {
    /// The app's process, from ActivityManager's `Start proc` line, or the one given.
    pub pid: Option<u32>,
    /// ActivityTaskManager's `Displayed` for the app: time to initial display.
    pub ttid_ms: Option<f64>,
    /// ActivityTaskManager's `Fully drawn`: time to full display (when the app reports it).
    pub ttfd_ms: Option<f64>,
    /// The main thread's time on a CPU over the trace.
    pub main_cpu_ms: Option<f64>,
    /// The app's frames, in order.
    pub frames: Vec<Frame>,
}

/// Reads an iteration's trace for `package`, whose process is `pid` when it was already running.
pub fn read(trace: &[u8], package: &str, pid: Option<u32>) -> Result<Iteration, String> {
    let mut logs = Vec::new();
    let mut switches = Vec::new();
    let mut frame_starts = std::collections::HashMap::new();
    let mut frame_ends = Vec::new();
    let mut top = fields(trace);
    for (number, packet) in top.by_ref() {
        let Some(packet) = packet.bytes().filter(|_| number == PACKET) else { continue };
        let mut timestamp = None;
        let mut frame = None;
        for (number, value) in fields(packet) {
            match number {
                TIMESTAMP => timestamp = value.int(),
                FTRACE_EVENTS => sched_switches(value, &mut switches),
                ANDROID_LOG => log_events(value, &mut logs),
                FRAME_TIMELINE_EVENT => frame = value.bytes(),
                _ => {}
            }
        }
        if let (Some(ts), Some(frame)) = (timestamp, frame) {
            for (kind, event) in fields(frame) {
                let event = event.bytes().unwrap_or_default();
                let get = |n| fields(event).find(|(k, _)| *k == n).and_then(|(_, v)| v.int());
                let Some(cookie) = get(FRAME_COOKIE) else { continue };
                match kind {
                    ACTUAL_SURFACE_FRAME_START => {
                        let pid = get(FRAME_PID).map(|p| p as u32);
                        frame_starts.insert(cookie, (ts, pid, get(FRAME_JANK_TYPE).unwrap_or(0)));
                    }
                    FRAME_END => frame_ends.push((cookie, ts)),
                    _ => {}
                }
            }
        }
    }
    if top.error {
        return Err("the trace isn't a whole Perfetto trace (cut short?)".into());
    }

    let mut it = Iteration { pid, ..Default::default() };
    let start_proc = format!(":{package}/");
    for (log_pid, tag, message) in &logs {
        let _ = log_pid;
        match tag.as_str() {
            // "Start proc 4242:com.example.app/u0a190 for next-top-activity {…}"
            "ActivityManager" => {
                if let Some(rest) = message.strip_prefix("Start proc ") {
                    if let Some(at) = rest.find(&start_proc) {
                        if let Ok(p) = rest[..at].parse() {
                            it.pid = Some(p);
                        }
                    }
                }
            }
            // "Displayed com.example.app/.MainActivity for user 0: +612ms"
            "ActivityTaskManager" => {
                let component = |prefix: &str| message.strip_prefix(prefix).filter(|rest| rest.starts_with(&format!("{package}/")));
                if let Some(rest) = component("Displayed ") {
                    it.ttid_ms = it.ttid_ms.or_else(|| launch_duration_ms(rest));
                } else if let Some(rest) = component("Fully drawn ") {
                    it.ttfd_ms = it.ttfd_ms.or_else(|| launch_duration_ms(rest));
                }
            }
            _ => {}
        }
    }

    if let Some(pid) = it.pid {
        it.main_cpu_ms = main_thread_cpu_ns(&mut switches, pid).map(|ns| ns as f64 / 1e6);
        for (cookie, end) in frame_ends {
            if let Some(&(start, frame_pid, jank)) = frame_starts.get(&cookie) {
                if frame_pid == Some(pid) && end >= start {
                    it.frames.push(Frame { start_ns: start, dur_ns: end - start, janky: jank & JANK_APP_DEADLINE_MISSED != 0 });
                }
            }
        }
        it.frames.sort_by_key(|f| f.start_ns);
    }
    Ok(it)
}

fn sched_switches(bundle: Value, out: &mut Vec<(u32, u64, u32, u32)>) {
    let Some(bundle) = bundle.bytes() else { return };
    let cpu = fields(bundle).find(|(n, _)| *n == BUNDLE_CPU).and_then(|(_, v)| v.int()).unwrap_or(0) as u32;
    for (number, event) in fields(bundle) {
        let Some(event) = event.bytes().filter(|_| number == BUNDLE_EVENT) else { continue };
        let mut ts = None;
        let mut switch = None;
        for (n, v) in fields(event) {
            match n {
                EVENT_TIMESTAMP => ts = v.int(),
                EVENT_SCHED_SWITCH => switch = v.bytes(),
                _ => {}
            }
        }
        if let (Some(ts), Some(switch)) = (ts, switch) {
            let (mut prev, mut next) = (0, 0);
            for (n, v) in fields(switch) {
                match n {
                    SWITCH_PREV_PID => prev = v.int().unwrap_or(0) as u32,
                    SWITCH_NEXT_PID => next = v.int().unwrap_or(0) as u32,
                    _ => {}
                }
            }
            out.push((cpu, ts, prev, next));
        }
    }
}

fn log_events(packet: Value, out: &mut Vec<(u32, String, String)>) {
    let Some(packet) = packet.bytes() else { return };
    for (number, event) in fields(packet) {
        let Some(event) = event.bytes().filter(|_| number == LOG_EVENT) else { continue };
        let (mut pid, mut tag, mut message) = (0, "", "");
        for (n, v) in fields(event) {
            match n {
                LOG_PID => pid = v.int().unwrap_or(0) as u32,
                LOG_TAG => tag = v.str().unwrap_or(""),
                LOG_MESSAGE => message = v.str().unwrap_or(""),
                _ => {}
            }
        }
        out.push((pid, tag.to_owned(), message.to_owned()));
    }
}

/// The time thread `tid` (the main thread: its tid is the process's pid) spent on a CPU: from
/// each switch to it until the next switch away on that CPU. A slice the trace cut at either end
/// isn't counted. None if it never ran.
fn main_thread_cpu_ns(switches: &mut [(u32, u64, u32, u32)], tid: u32) -> Option<u64> {
    switches.sort_by_key(|&(cpu, ts, _, _)| (cpu, ts));
    let mut total = None;
    let mut running: Option<(u32, u64)> = None;
    for &(cpu, ts, prev, next) in switches.iter() {
        if let Some((on, since)) = running {
            if on != cpu {
                running = None;
            } else if prev == tid {
                *total.get_or_insert(0) += ts - since;
                running = None;
            }
        }
        if next == tid {
            running = Some((cpu, ts));
        }
    }
    total
}

/// `+1s234ms`, as the system writes a launch's duration (TimeUtils.formatDuration), at the start
/// of what follows the component (": +612ms", " for user 0: +1s2ms (total +3s)").
pub fn launch_duration_ms(line: &str) -> Option<f64> {
    let text = &line[line.find(": +")? + 3..];
    let mut ms = 0.0;
    let mut number = String::new();
    let mut chars = text.chars().peekable();
    let mut any = false;
    while let Some(c) = chars.next() {
        if c.is_ascii_digit() {
            number.push(c);
            continue;
        }
        let unit = match (c, chars.peek()) {
            ('m', Some('s')) => {
                chars.next();
                1.0
            }
            ('d', _) => 86_400_000.0,
            ('h', _) => 3_600_000.0,
            ('m', _) => 60_000.0,
            ('s', _) => 1000.0,
            _ => break,
        };
        ms += number.parse::<f64>().ok()? * unit;
        number.clear();
        any = true;
    }
    any.then_some(ms)
}

/// Frame numbers over the frames: median, p90 and p99 of their durations, and the share that
/// FrameTimeline found late because of the app (App Deadline Missed).
pub fn frame_metrics(frames: &[Frame]) -> Vec<(&'static str, f64)> {
    if frames.is_empty() {
        return Vec::new();
    }
    let mut durations: Vec<f64> = frames.iter().map(|f| f.dur_ns as f64 / 1e6).collect();
    durations.sort_by(f64::total_cmp);
    let janky = frames.iter().filter(|f| f.janky).count();
    vec![
        ("frame_duration_p50_ms", super::stats::percentile(&durations, 50.0)),
        ("frame_duration_p90_ms", super::stats::percentile(&durations, 90.0)),
        ("frame_duration_p99_ms", super::stats::percentile(&durations, 99.0)),
        ("jank_pct", 100.0 * janky as f64 / frames.len() as f64),
    ]
}

#[cfg(test)]
mod tests {
    use super::super::proto::{put, Value};
    use super::*;

    fn message(f: impl FnOnce(&mut Vec<u8>)) -> Vec<u8> {
        let mut m = Vec::new();
        f(&mut m);
        m
    }

    fn log_packet(tag: &str, text: &str) -> Vec<u8> {
        let event = message(|m| {
            put(m, LOG_PID, Value::Varint(1000));
            put(m, LOG_TAG, Value::Bytes(tag.as_bytes()));
            put(m, LOG_MESSAGE, Value::Bytes(text.as_bytes()));
        });
        let log = message(|m| put(m, LOG_EVENT, Value::Bytes(&event)));
        message(|m| put(m, ANDROID_LOG, Value::Bytes(&log)))
    }

    fn switch_packet(cpu: u64, events: &[(u64, u32, u32)]) -> Vec<u8> {
        let bundle = message(|m| {
            put(m, BUNDLE_CPU, Value::Varint(cpu));
            for &(ts, prev, next) in events {
                let switch = message(|m| {
                    put(m, SWITCH_PREV_PID, Value::Varint(prev.into()));
                    put(m, SWITCH_NEXT_PID, Value::Varint(next.into()));
                });
                let event = message(|m| {
                    put(m, EVENT_TIMESTAMP, Value::Varint(ts));
                    put(m, EVENT_SCHED_SWITCH, Value::Bytes(&switch));
                });
                put(m, BUNDLE_EVENT, Value::Bytes(&event));
            }
        });
        message(|m| put(m, FTRACE_EVENTS, Value::Bytes(&bundle)))
    }

    fn frame_packet(ts: u64, kind: u32, cookie: u64, pid: u32, jank: u64) -> Vec<u8> {
        let event = message(|m| {
            put(m, FRAME_COOKIE, Value::Varint(cookie));
            if kind == ACTUAL_SURFACE_FRAME_START {
                put(m, FRAME_PID, Value::Varint(pid.into()));
                put(m, FRAME_JANK_TYPE, Value::Varint(jank));
            }
        });
        let frame = message(|m| put(m, kind, Value::Bytes(&event)));
        message(|m| {
            put(m, TIMESTAMP, Value::Varint(ts));
            put(m, FRAME_TIMELINE_EVENT, Value::Bytes(&frame));
        })
    }

    fn trace(packets: &[Vec<u8>]) -> Vec<u8> {
        message(|m| packets.iter().for_each(|p| put(m, PACKET, Value::Bytes(p))))
    }

    /// The system's launch lines give TTID and TTFD, and the app's pid, for that package only.
    #[test]
    fn launch_lines_give_ttid_and_ttfd() {
        let t = trace(&[
            log_packet("ActivityManager", "Start proc 99:com.other/u0a1 for activity"),
            log_packet("ActivityManager", "Start proc 4242:com.example.app/u0a190 for next-top-activity {com.example.app/com.example.app.MainActivity}"),
            log_packet("ActivityTaskManager", "Displayed com.other/.Main for user 0: +5s"),
            log_packet("ActivityTaskManager", "Displayed com.example.app/.MainActivity for user 0: +1s234ms"),
            log_packet("ActivityTaskManager", "Fully drawn com.example.app/.MainActivity: +2s5ms"),
        ]);
        let it = read(&t, "com.example.app", None).unwrap();
        assert_eq!((it.pid, it.ttid_ms, it.ttfd_ms), (Some(4242), Some(1234.0), Some(2005.0)));
        // A package whose name starts the same isn't it.
        assert_eq!(read(&t, "com.example", None).unwrap().ttid_ms, None);
    }

    #[test]
    fn launch_durations_parse() {
        assert_eq!(launch_duration_ms("com.a/.B: +612ms"), Some(612.0));
        assert_eq!(launch_duration_ms("com.a/.B for user 0: +1s2ms (total +3s)"), Some(1002.0));
        assert_eq!(launch_duration_ms("com.a/.B: +1m2s"), Some(62_000.0));
        assert_eq!(launch_duration_ms("com.a/.B: +"), None);
        assert_eq!(launch_duration_ms("com.a/.B"), None);
    }

    /// The main thread's CPU time is each switch to it until the switch away on that CPU; other
    /// threads, and a slice the trace cut off, don't count.
    #[test]
    fn main_thread_time_is_its_slices() {
        let t = trace(&[
            log_packet("ActivityManager", "Start proc 7:com.example.app/u0a1 for x"),
            // CPU 0: runs 100..150, then 300..310; CPU 1: 200..260 and a slice left open at the end.
            switch_packet(0, &[(100, 0, 7), (150, 7, 8), (300, 8, 7), (310, 7, 0)]),
            switch_packet(1, &[(200, 0, 7), (260, 7, 9), (270, 0, 8), (400, 8, 7)]),
            // The process's other thread (tid 8) isn't the main thread.
        ]);
        assert_eq!(read(&t, "com.example.app", None).unwrap().main_cpu_ms, Some(120.0 / 1e6));
    }

    /// The app's frames come from its actual surface frames and their ends; another process's
    /// aren't counted, and only the app's own lateness is jank (not stuffing, not unknown).
    #[test]
    fn frames_are_the_apps_with_their_jank() {
        let ms = 1_000_000;
        let t = trace(&[
            frame_packet(0, ACTUAL_SURFACE_FRAME_START, 1, 7, 256),
            frame_packet(10 * ms, ACTUAL_SURFACE_FRAME_START, 2, 7, 16 | 64),
            frame_packet(12 * ms, FRAME_END, 1, 0, 0),
            frame_packet(20 * ms, ACTUAL_SURFACE_FRAME_START, 3, 8, 64),
            frame_packet(25 * ms, ACTUAL_SURFACE_FRAME_START, 4, 7, 128),
            frame_packet(40 * ms, FRAME_END, 2, 0, 0),
            frame_packet(41 * ms, FRAME_END, 3, 0, 0),
            frame_packet(33 * ms, FRAME_END, 4, 0, 0),
        ]);
        let it = read(&t, "com.example.app", Some(7)).unwrap();
        assert_eq!(it.frames, vec![
            Frame { start_ns: 0, dur_ns: 12 * ms, janky: false },
            Frame { start_ns: 10 * ms, dur_ns: 30 * ms, janky: true },
            Frame { start_ns: 25 * ms, dur_ns: 8 * ms, janky: false },
        ]);
        let m = frame_metrics(&it.frames);
        assert_eq!(m[0], ("frame_duration_p50_ms", 12.0));
        assert!((m[3].1 - 100.0 / 3.0).abs() < 1e-9);
    }

    fn fixture(name: &str) -> Vec<u8> {
        std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/bench").join(name)).unwrap()
    }

    /// A real cold start of a production app on the API 36 emulator (twinui bench --keep-traces, cut down by
    /// `trim`): what Perfetto's trace_processor reads from the whole trace, `Displayed … +174ms`
    /// and 95.265 ms of the main thread on a CPU.
    #[test]
    fn a_real_cold_start() {
        let it = read(&fixture("startup.pftrace"), "com.example.demo.twinui", None).unwrap();
        assert_eq!((it.pid, it.ttid_ms, it.ttfd_ms), (Some(18865), Some(174.0), None));
        assert!((it.main_cpu_ms.unwrap() - 95.265).abs() < 0.001, "{:?}", it.main_cpu_ms);
    }

    /// Real flings of a production app's contacts list: trace_processor's actual_frame_timeline_slice has
    /// 294 frames for the app's pid, one of them App Deadline Missed.
    #[test]
    fn real_scrolling_frames() {
        let it = read(&fixture("scroll.pftrace"), "com.example.demo.twinui", Some(17536)).unwrap();
        assert_eq!((it.frames.len(), it.frames.iter().filter(|f| f.janky).count(), it.ttid_ms), (294, 1, None));
        let m = frame_metrics(&it.frames);
        assert_eq!(m[0].0, "frame_duration_p50_ms");
        assert!((m[0].1 - 16.46).abs() < 0.01 && (m[3].1 - 100.0 / 294.0).abs() < 1e-9, "{m:?}");
    }

    /// A trace that ends mid-packet is an error, not a short iteration.
    #[test]
    fn a_cut_trace_is_an_error() {
        let t = trace(&[log_packet("ActivityTaskManager", "Displayed com.example.app/.A: +1ms")]);
        assert!(read(&t[..t.len() - 3], "com.example.app", None).is_err());
    }
}

/// A real trace cut down to what [`read`] reads for `pid`: the launch lines, the pid's frames,
/// and its main thread's switches. How tests/fixtures/bench/*.pftrace were made.
#[cfg(test)]
pub fn trim(trace: &[u8], pid: u32) -> Vec<u8> {
    use super::proto::put;
    // The cookies of the pid's frames, so that only their ends are kept.
    let mut cookies = std::collections::HashSet::new();
    for (_, packet) in fields(trace) {
        for (n, v) in fields(packet.bytes().unwrap_or_default()) {
            for (kind, e) in fields(v.bytes().filter(|_| n == FRAME_TIMELINE_EVENT).unwrap_or_default()) {
                let get = |k| fields(e.bytes().unwrap_or_default()).find(|(f, _)| *f == k).and_then(|(_, v)| v.int());
                if kind == ACTUAL_SURFACE_FRAME_START && get(FRAME_PID) == Some(pid.into()) {
                    cookies.extend(get(FRAME_COOKIE));
                }
            }
        }
    }
    let mut out = Vec::new();
    for (number, packet) in fields(trace) {
        let Some(packet) = packet.bytes().filter(|_| number == PACKET) else { continue };
        let mut kept = Vec::new();
        let mut keep = false;
        for (n, v) in fields(packet) {
            match n {
                ANDROID_LOG => {
                    let mut log = Vec::new();
                    for (k, e) in fields(v.bytes().unwrap_or_default()) {
                        let mut events = Vec::new();
                        log_events(Value::Bytes(&{
                            let mut m = Vec::new();
                            put(&mut m, LOG_EVENT, e);
                            m
                        }), &mut events);
                        if k == LOG_EVENT && events.iter().any(|(_, tag, _)| tag == "ActivityTaskManager" || tag == "ActivityManager") {
                            put(&mut log, k, e);
                        }
                    }
                    keep |= !log.is_empty();
                    put(&mut kept, n, Value::Bytes(&log));
                }
                FTRACE_EVENTS => {
                    let bundle = v.bytes().unwrap_or_default();
                    let mut b = Vec::new();
                    for (k, e) in fields(bundle) {
                        let mut one = Vec::new();
                        let mut wrapped = Vec::new();
                        put(&mut wrapped, BUNDLE_EVENT, e);
                        sched_switches(Value::Bytes(&wrapped), &mut one);
                        match k {
                            BUNDLE_CPU => put(&mut b, k, e),
                            BUNDLE_EVENT if one.iter().any(|&(_, _, prev, next)| prev == pid || next == pid) => put(&mut b, k, e),
                            _ => {}
                        }
                    }
                    keep |= fields(&b).any(|(k, _)| k == BUNDLE_EVENT);
                    put(&mut kept, n, Value::Bytes(&b));
                }
                FRAME_TIMELINE_EVENT => {
                    let frame = v.bytes().unwrap_or_default();
                    let ours = fields(frame).all(|(kind, e)| {
                        let get = |k| fields(e.bytes().unwrap_or_default()).find(|(f, _)| *f == k).and_then(|(_, v)| v.int());
                        if kind == FRAME_END { get(FRAME_COOKIE).is_some_and(|c| cookies.contains(&c)) } else { kind == ACTUAL_SURFACE_FRAME_START && get(FRAME_PID) == Some(pid.into()) }
                    });
                    keep |= ours;
                    put(&mut kept, n, v);
                }
                _ => put(&mut kept, n, v),
            }
        }
        if keep {
            put(&mut out, PACKET, Value::Bytes(&kept));
        }
    }
    out
}

#[cfg(test)]
mod probe {
    /// Prints what a trace file holds: TWINUI_BENCH_TRACE=<file> TWINUI_BENCH_PACKAGE=<id>.
    #[test]
    fn probe() {
        let (Ok(path), Ok(package)) = (std::env::var("TWINUI_BENCH_TRACE"), std::env::var("TWINUI_BENCH_PACKAGE")) else { return };
        let pid = std::env::var("TWINUI_BENCH_PID").ok().and_then(|p| p.parse().ok());
        let it = super::read(&std::fs::read(path).unwrap(), &package, pid).unwrap();
        if let Ok(out) = std::env::var("TWINUI_BENCH_TRIM").map(std::path::PathBuf::from).and_then(|p| if p.as_os_str().is_empty() { Err(std::env::VarError::NotPresent) } else { Ok(p) }) {
            std::fs::write(out, super::trim(&std::fs::read(std::env::var("TWINUI_BENCH_TRACE").unwrap()).unwrap(), it.pid.unwrap())).unwrap();
        }
        eprintln!("pid {:?} ttid {:?} ttfd {:?} cpu {:?} frames {} {:?}", it.pid, it.ttid_ms, it.ttfd_ms, it.main_cpu_ms, it.frames.len(), super::frame_metrics(&it.frames));
    }
}
