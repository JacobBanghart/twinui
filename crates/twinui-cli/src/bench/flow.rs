//! The journey, a Maestro flow, and what `twinui bench` wraps around it: one Maestro session runs
//! every iteration of every app, and between the journey's steps calls back to the CLI (a
//! `runScript` posting to its hook server) to stop the app, start the trace and stop it.

use std::path::Path;

/// The line that splits a journey into the steps that get the app there (not measured) and the
/// steps measured. Without it, the whole journey is measured.
pub const MARKER: &str = "# bench: measure";

/// The journey when none is given: a cold launch, measured until the system's launch event and
/// the app's frames going idle (the hooks' ready checks).
pub const COLD_LAUNCH: &str = "appId: ${APP_ID}\n---\n- launchApp\n";

/// The journey for `--scroll`: from the root screen through twinui.toml's `[bench]
/// scroll-through` ids (as the XCTest scroll test goes), then flung to the bottom and back,
/// measured.
pub fn scroll_through(ids: &[String]) -> String {
    let mut out = String::from("appId: ${APP_ID}\n---\n- launchApp\n");
    for id in ids {
        out.push_str(&format!("- tapOn:\n    id: \"{}\"\n", id.replace('\\', "\\\\").replace('"', "\\\"")));
    }
    out.push_str(MARKER);
    out.push('\n');
    for (from, to) in [("80%", "20%"), ("80%", "20%"), ("25%", "85%"), ("25%", "85%")] {
        out.push_str(&format!("- swipe:\n    start: 50%, {from}\n    end: 50%, {to}\n    duration: 150\n"));
    }
    out
}

/// A journey split at [`MARKER`]: its header (the part before `---`) and the commands before and
/// after the marker.
#[derive(Debug, PartialEq)]
pub struct Journey {
    pub header: String,
    pub setup: String,
    pub measured: String,
}

impl Journey {
    pub fn parse(text: &str) -> Result<Journey, String> {
        let mut header = String::new();
        let mut rest = None;
        for (at, line) in line_starts(text) {
            if line.trim_end() == "---" {
                rest = Some(&text[at + line.len()..]);
                break;
            }
            header.push_str(line);
        }
        let rest = rest.ok_or("the journey has no `---` between its config (appId: …) and its steps")?;
        let mut parts = rest.splitn(2, MARKER);
        let first = parts.next().unwrap_or_default();
        let (setup, measured) = match parts.next() {
            Some(after) => (first.to_string(), after.split_once('\n').map_or("", |(_, r)| r).to_string()),
            None => (String::new(), first.to_string()),
        };
        if measured.trim().is_empty() {
            return Err(format!("the journey has nothing to measure after `{MARKER}`"));
        }
        Ok(Journey { header, setup, measured })
    }

    /// Whether the measured steps start the app: then they're a launch, and the iteration waits
    /// for the system's launch event; otherwise only for its frames to go idle.
    pub fn launches(&self) -> bool {
        self.setup.trim().is_empty()
    }

    /// Whether the measured steps begin with a plain `- launchApp`, which the CLI does instead, the
    /// way the home screen launches an app: on Android `am start` with the launcher's intent, as
    /// Macrobenchmark does (Maestro starts it from its own driver app, which the system treats
    /// differently: up to 20 ms faster for an app with an icon on its splash screen), on iOS
    /// `simctl launch`.
    pub fn launches_itself(&self) -> bool {
        self.launches() && self.measured.trim_start().lines().next().is_some_and(|l| l.trim_end() == "- launchApp")
    }

    /// The measured steps, less the `- launchApp` the CLI does.
    fn measured_after_launch(&self) -> &str {
        if !self.launches_itself() {
            return &self.measured;
        }
        let rest = self.measured.trim_start();
        rest.split_once('\n').map_or("", |(_, after)| after)
    }

    /// A flow of `steps` for the app `id`: the journey's header with its `appId` replaced.
    fn flow(&self, id: &str, steps: &str) -> String {
        let mut out = String::new();
        let mut had = false;
        for (_, line) in line_starts(&self.header) {
            if line.starts_with("appId:") {
                out.push_str(&format!("appId: {id}\n"));
                had = true;
            } else {
                out.push_str(line);
            }
        }
        if !had {
            out.insert_str(0, &format!("appId: {id}\n"));
        }
        format!("{out}---\n{steps}")
    }
}

fn line_starts(text: &str) -> impl Iterator<Item = (usize, &str)> {
    text.split_inclusive('\n').scan(0, |at, line| {
        let start = *at;
        *at += line.len();
        Some((start, line))
    })
}

/// The hook each step between parts calls: posts to the CLI and fails the flow on its error.
const HOOK_JS: &str = "var r = http.post(HOOK + '/' + STEP + '?target=' + TARGET + '&iteration=' + ITERATION, { body: '' });\nif (!r.ok) throw new Error('twinui bench: ' + r.body);\n";

/// One iteration of one app, in the order run: (target index, its id, iteration).
pub type Order = [(usize, String, u32)];

/// Writes the flows into `dir` and returns the one to run: for each target, its setup and measured
/// parts; one iteration flow per (target, iteration) in `order`, each running the hooks and the
/// parts; and run.yaml, which runs them all in one session.
pub fn write(dir: &Path, journey: &Journey, order: &Order, hook: &str) -> Result<std::path::PathBuf, String> {
    use crate::util::write;
    write(&dir.join("hook.js"), HOOK_JS)?;
    let hook_step = |step: &str, target: usize, iteration: u32| {
        format!("- runScript:\n    file: hook.js\n    env:\n      HOOK: \"{hook}\"\n      STEP: {step}\n      TARGET: \"{target}\"\n      ITERATION: \"{iteration}\"\n")
    };
    let mut run = format!("appId: {}\n---\n", order.first().map_or("", |o| o.1.as_str()));
    let mut written = std::collections::HashSet::new();
    for (target, id, iteration) in order {
        if written.insert(*target) {
            if journey.launches() {
                let _ = std::fs::remove_file(dir.join(format!("{target}-setup.yaml")));
            } else {
                write(&dir.join(format!("{target}-setup.yaml")), journey.flow(id, &journey.setup))?;
            }
            if !journey.measured_after_launch().trim().is_empty() {
                write(&dir.join(format!("{target}-measured.yaml")), journey.flow(id, journey.measured_after_launch()))?;
            }
        }
        let mut steps = hook_step("begin", *target, *iteration);
        let env = format!("    env:\n      APP_ID: \"{id}\"\n");
        if !journey.launches() {
            steps.push_str(&format!("- runFlow:\n    file: {target}-setup.yaml\n{env}"));
        }
        steps.push_str(&hook_step("measure", *target, *iteration));
        if journey.launches_itself() {
            steps.push_str(&hook_step("launch", *target, *iteration));
        }
        if !journey.measured_after_launch().trim().is_empty() {
            steps.push_str(&format!("- runFlow:\n    file: {target}-measured.yaml\n{env}"));
        }
        steps.push_str(&hook_step("end", *target, *iteration));
        let name = format!("{target}-{iteration:03}.yaml");
        write(&dir.join(&name), format!("appId: {id}\n---\n{steps}"))?;
        run.push_str(&format!("- runFlow: {name}\n"));
    }
    let path = dir.join("run.yaml");
    write(&path, run)?;
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A journey splits at the marker into what gets there and what's measured; without one,
    /// all of it is measured, and it's a launch.
    #[test]
    fn a_journey_splits_at_the_marker() {
        let scroll = "appId: ${APP_ID}\nname: scroll contacts\n---\n- launchApp\n- tapOn:\n    id: home-contacts\n  # bench: measure\n- swipe:\n    direction: UP\n";
        let j = Journey::parse(scroll).unwrap();
        assert_eq!(j.header, "appId: ${APP_ID}\nname: scroll contacts\n");
        assert_eq!(j.setup, "- launchApp\n- tapOn:\n    id: home-contacts\n  ");
        assert_eq!(j.measured, "- swipe:\n    direction: UP\n");
        assert!(!j.launches());
        assert_eq!(j.flow("com.a", &j.measured), "appId: com.a\nname: scroll contacts\n---\n- swipe:\n    direction: UP\n");

        let launch = Journey::parse(COLD_LAUNCH).unwrap();
        assert!(launch.launches() && launch.launches_itself());
        assert_eq!((launch.measured.as_str(), launch.measured_after_launch()), ("- launchApp\n", ""));
        // The CLI launches only for a plain launchApp first; one with options is Maestro's.
        let settled = Journey::parse("appId: a\n---\n- launchApp\n- assertVisible: Home\n").unwrap();
        assert_eq!(settled.measured_after_launch(), "- assertVisible: Home\n");
        let options = Journey::parse("appId: a\n---\n- launchApp:\n    clearState: true\n").unwrap();
        assert!(!options.launches_itself());
        assert!(!j.launches_itself());
        assert!(Journey::parse("- launchApp\n").unwrap_err().contains("no `---`"));
        assert!(Journey::parse("appId: a\n---\n- launchApp\n# bench: measure\n").unwrap_err().contains("nothing to measure"));
    }

    /// `--scroll`'s journey taps through `[bench] scroll-through`, then measures flings.
    #[test]
    fn the_scroll_journey_goes_through_the_ids() {
        let j = Journey::parse(&scroll_through(&["home-contacts".into(), "say \"hi\"".into()])).unwrap();
        assert_eq!(j.setup, "- launchApp\n- tapOn:\n    id: \"home-contacts\"\n- tapOn:\n    id: \"say \\\"hi\\\"\"\n");
        assert_eq!(j.measured.matches("- swipe:").count(), 4);
        assert!(!j.launches());
        // No ids: the root screen, after the launch, is what's scrolled.
        assert_eq!(Journey::parse(&scroll_through(&[])).unwrap().setup, "- launchApp\n");
    }

    /// One session: run.yaml runs each iteration's flow in the order given, and each iteration
    /// calls the hooks around its parts.
    #[test]
    fn the_flows_run_every_iteration_in_order() {
        let dir = std::env::temp_dir().join(format!("twinui-bench-flow-{}", std::process::id()));
        let j = Journey::parse("appId: x\n---\n- launchApp\n# bench: measure\n- scroll\n").unwrap();
        let order = [(0, "com.a".to_string(), 0), (1, "com.b".to_string(), 0), (1, "com.b".to_string(), 1), (0, "com.a".to_string(), 1)];
        let run = write(&dir, &j, &order, "http://127.0.0.1:9").unwrap();
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
        assert_eq!(std::fs::read_to_string(run).unwrap(), "appId: com.a\n---\n- runFlow: 0-000.yaml\n- runFlow: 1-000.yaml\n- runFlow: 1-001.yaml\n- runFlow: 0-001.yaml\n");
        assert_eq!(read("1-setup.yaml"), "appId: com.b\n---\n- launchApp\n");
        let iteration = read("1-001.yaml");
        let at = |s: &str| iteration.find(s).unwrap_or_else(|| panic!("{s} in {iteration}"));
        assert!(iteration.starts_with("appId: com.b\n---\n- runScript:\n    file: hook.js\n    env:\n      HOOK: \"http://127.0.0.1:9\"\n      STEP: begin\n      TARGET: \"1\"\n      ITERATION: \"1\"\n"));
        assert!(!iteration.contains("STEP: launch"));
        assert!(at("STEP: begin") < at("1-setup.yaml") && at("1-setup.yaml") < at("STEP: measure") && at("STEP: measure") < at("1-measured.yaml") && at("1-measured.yaml") < at("STEP: end"));
        std::fs::remove_dir_all(&dir).unwrap();

        // A cold launch: the CLI launches, and nothing's left for Maestro to measure.
        let launch = Journey::parse(COLD_LAUNCH).unwrap();
        write(&dir, &launch, &order[..1], "http://127.0.0.1:9").unwrap();
        let iteration = read("0-000.yaml");
        assert!(iteration.contains("STEP: measure") && iteration.find("STEP: measure") < iteration.find("STEP: launch") && iteration.find("STEP: launch") < iteration.find("STEP: end"), "{iteration}");
        assert!(!iteration.contains("measured.yaml") && !dir.join("0-measured.yaml").exists());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
