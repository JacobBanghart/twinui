//! The results: one JSON line per iteration and metric, in the shape the Macrobenchmark and
//! XCTest lanes write too, and the table that compares them (median, and a bootstrap 95% CI of
//! the difference between medians).

use serde::{Deserialize, Serialize};

/// One number from one iteration.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Record {
    pub platform: String,
    pub app: String,
    pub variant: String,
    pub metric: String,
    pub iteration: u32,
    pub value: f64,
    pub build: String,
    pub device: String,
}

/// Every record in JSON Lines files (blank lines skipped).
pub fn read(paths: &[std::path::PathBuf]) -> Result<Vec<Record>, String> {
    let mut out = Vec::new();
    for path in paths {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        for (n, line) in text.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            out.push(serde_json::from_str(line).map_err(|e| format!("{}:{}: {e}", path.display(), n + 1))?);
        }
    }
    Ok(out)
}

/// The value below which `p` percent of the sorted `values` lie, interpolating between ranks.
pub fn percentile(sorted: &[f64], p: f64) -> f64 {
    let rank = p / 100.0 * (sorted.len() - 1) as f64;
    let (lo, hi) = (rank.floor() as usize, rank.ceil() as usize);
    sorted[lo] + (sorted[hi] - sorted[lo]) * (rank - lo as f64)
}

pub fn median(values: &[f64]) -> f64 {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    percentile(&sorted, 50.0)
}

/// splitmix64: a fixed seed, so the same results give the same interval every time.
struct Rng(u64);

impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n as u64) as usize
    }
}

/// A bootstrap 95% confidence interval of median(a) − median(b): each side resampled with
/// replacement, 10,000 times.
pub fn diff_ci(a: &[f64], b: &[f64]) -> (f64, f64) {
    const RESAMPLES: usize = 10_000;
    let mut rng = Rng(0x7477_696e_7569);
    let mut resample = |values: &[f64], into: &mut Vec<f64>| {
        into.clear();
        into.extend((0..values.len()).map(|_| values[rng.below(values.len())]));
        median(into)
    };
    let (mut ra, mut rb) = (Vec::new(), Vec::new());
    let mut diffs: Vec<f64> = (0..RESAMPLES).map(|_| {
        let ma = resample(a, &mut ra);
        ma - resample(b, &mut rb)
    }).collect();
    diffs.sort_by(f64::total_cmp);
    (percentile(&diffs, 2.5), percentile(&diffs, 97.5))
}

/// The table, in Markdown, laid out as scripts/bench-stats (lane ios-xctperf) lays it out: per
/// platform, variant and metric, each app's count and median, and the first app's difference
/// from the other with its 95% CI. The first app is `baseline` if given, else the first in the
/// records; with more than two apps, a row for each other one.
pub fn table(records: &[Record], baseline: Option<&str>) -> Result<String, String> {
    let mut apps: Vec<&str> = Vec::new();
    for r in records {
        if !apps.contains(&r.app.as_str()) {
            apps.push(&r.app);
        }
    }
    if let Some(b) = baseline {
        let at = apps.iter().position(|a| *a == b).ok_or_else(|| format!("no app {b} in the results ({})", apps.join(", ")))?;
        let a = apps.remove(at);
        apps.insert(0, a);
    }
    let mut keys: Vec<(&str, &str, &str)> = Vec::new();
    for r in records {
        let key = (r.platform.as_str(), r.variant.as_str(), r.metric.as_str());
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    let first = apps.first().copied().unwrap_or_default();
    let mut out = String::from("| platform | variant | metric | n | first | other | first − other | 95% CI |\n|---|---|---|---|---|---|---|---|\n");
    for (platform, variant, metric) in keys {
        let values = |app: &str| -> Vec<f64> { records.iter().filter(|r| r.platform == platform && r.variant == variant && r.metric == metric && r.app == app).map(|r| r.value).collect() };
        let a = values(first);
        let others: Vec<&str> = apps[1..].iter().copied().filter(|o| !values(o).is_empty()).collect();
        if others.is_empty() {
            out.push_str(&format!("| {platform} | {variant} | {metric} | {} | {first} {:.1} | | | |\n", a.len(), if a.is_empty() { f64::NAN } else { median(&a) }));
        }
        for other in others {
            let b = values(other);
            let (diff, ci) = if a.is_empty() {
                (String::new(), String::new())
            } else {
                let (lo, hi) = diff_ci(&a, &b);
                (format!("{:+.1}", median(&a) - median(&b)), format!("[{lo:+.1}, {hi:+.1}]"))
            };
            let ma = if a.is_empty() { String::new() } else { format!("{first} {:.1}", median(&a)) };
            out.push_str(&format!("| {platform} | {variant} | {metric} | {}/{} | {ma} | {other} {:.1} | {diff} | {ci} |\n", a.len(), b.len(), median(&b)));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(app: &str, metric: &str, iteration: u32, value: f64) -> Record {
        Record { platform: "android".into(), app: app.into(), variant: "none".into(), metric: metric.into(), iteration, value, build: "1.0 (1)".into(), device: "emu".into() }
    }

    #[test]
    fn percentiles_interpolate() {
        assert_eq!(median(&[3.0, 1.0, 2.0]), 2.0);
        assert_eq!(median(&[4.0, 1.0, 2.0, 3.0]), 2.5);
        assert_eq!(percentile(&[0.0, 10.0], 90.0), 9.0);
        assert_eq!(percentile(&[5.0], 99.0), 5.0);
    }

    /// Two clearly different samples: the interval holds the difference and leaves out zero;
    /// two samples from the same values: it straddles zero. Same input, same interval.
    #[test]
    fn the_interval_brackets_the_difference() {
        let a: Vec<f64> = (0..20).map(|i| 600.0 + (i % 7) as f64).collect();
        let b: Vec<f64> = (0..20).map(|i| 640.0 + (i % 5) as f64).collect();
        let (lo, hi) = diff_ci(&b, &a);
        let d = median(&b) - median(&a);
        assert!(lo <= d && d <= hi && lo > 0.0, "{lo} {d} {hi}");
        let (lo, hi) = diff_ci(&a, &a);
        assert!(lo <= 0.0 && hi >= 0.0);
        assert_eq!(diff_ci(&a, &b), diff_ci(&a, &b));
    }

    /// Records round-trip through JSON Lines in the shared shape, and the table puts the
    /// baseline first with the other's difference from it.
    #[test]
    fn records_and_table() {
        let line = r#"{"platform":"android","app":"twinui","variant":"none","metric":"startup_ttid_ms","iteration":0,"value":612.0,"build":"1.0 (1)","device":"emu"}"#;
        let r: Record = serde_json::from_str(line).unwrap();
        assert_eq!(serde_json::to_string(&r).unwrap(), line);

        let mut records: Vec<Record> = (0..5).map(|i| record("kmp", "startup_ttid_ms", i, 700.0 + i as f64)).collect();
        records.extend((0..5).map(|i| record("twinui", "startup_ttid_ms", i, 600.0 + i as f64)));
        let t = table(&records, Some("twinui")).unwrap();
        let lines: Vec<&str> = t.lines().collect();
        assert_eq!(lines[0], "| platform | variant | metric | n | first | other | first − other | 95% CI |", "{t}");
        assert!(lines[2].starts_with("| android | none | startup_ttid_ms | 5/5 | twinui 602.0 | kmp 702.0 | -100.0 | [-"), "{t}");
        // Without a baseline, the first app in the records is first.
        assert!(table(&records, None).unwrap().lines().nth(2).unwrap().contains("| kmp 702.0 | twinui 602.0 | +100.0 |"));
        assert!(table(&records, Some("rn")).unwrap_err().contains("no app rn"));
    }
}
