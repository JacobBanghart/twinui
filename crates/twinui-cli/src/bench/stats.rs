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

/// A bootstrap 95% confidence interval of median(b) − median(a): each side resampled with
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
        resample(b, &mut rb) - ma
    }).collect();
    diffs.sort_by(f64::total_cmp);
    (percentile(&diffs, 2.5), percentile(&diffs, 97.5))
}

/// The table: per platform and metric, each app/variant's median (and count), and each one's
/// difference from the baseline's with its 95% CI. The baseline is `baseline` (an app, or
/// app/variant), else the first app/variant in the records.
pub fn table(records: &[Record], baseline: Option<&str>) -> Result<String, String> {
    let label = |r: &Record| format!("{}/{}", r.app, r.variant);
    let mut groups: Vec<String> = Vec::new();
    for r in records {
        if !groups.contains(&label(r)) {
            groups.push(label(r));
        }
    }
    if let Some(b) = baseline {
        let at = groups.iter().position(|g| g == b || g.split('/').next() == Some(b)).ok_or_else(|| format!("no app or app/variant {b} in the results ({})", groups.join(", ")))?;
        let g = groups.remove(at);
        groups.insert(0, g);
    }
    let mut keys: Vec<(String, String)> = Vec::new();
    for r in records {
        let key = (r.platform.clone(), r.metric.clone());
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    let mut rows = vec![vec!["platform".to_string(), "metric".into(), "app/variant".into(), "n".into(), "median".into(), "diff".into(), "95% CI".into()]];
    for (platform, metric) in &keys {
        let values = |g: &str| -> Vec<f64> { records.iter().filter(|r| &r.platform == platform && &r.metric == metric && label(r) == g).map(|r| r.value).collect() };
        let base: Option<Vec<f64>> = groups.first().map(|g| values(g)).filter(|v| !v.is_empty());
        for g in &groups {
            let v = values(g);
            if v.is_empty() {
                continue;
            }
            let (diff, ci) = match &base {
                Some(base) if Some(g) != groups.first() => {
                    let (lo, hi) = diff_ci(base, &v);
                    (format!("{:+.1}", median(&v) - median(base)), format!("[{lo:+.1}, {hi:+.1}]"))
                }
                _ => (String::new(), String::new()),
            };
            rows.push(vec![platform.clone(), metric.clone(), g.clone(), v.len().to_string(), format!("{:.1}", median(&v)), diff, ci]);
        }
    }
    let widths: Vec<usize> = (0..rows[0].len()).map(|c| rows.iter().map(|r| r[c].chars().count()).max().unwrap_or(0)).collect();
    let mut out = String::new();
    for row in rows {
        let line: Vec<String> = row.iter().zip(&widths).enumerate().map(|(c, (cell, w))| if c >= 3 { format!("{cell:>w$}") } else { format!("{cell:<w$}") }).collect();
        out.push_str(line.join("  ").trim_end());
        out.push('\n');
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
        let (lo, hi) = diff_ci(&a, &b);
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
        let line = r#"{"platform":"android","app":"nijii","variant":"none","metric":"startup_ttid_ms","iteration":0,"value":612.0,"build":"1.0 (1)","device":"emu"}"#;
        let r: Record = serde_json::from_str(line).unwrap();
        assert_eq!(serde_json::to_string(&r).unwrap(), line);

        let mut records: Vec<Record> = (0..5).map(|i| record("kmp", "startup_ttid_ms", i, 700.0 + i as f64)).collect();
        records.extend((0..5).map(|i| record("nijii", "startup_ttid_ms", i, 600.0 + i as f64)));
        let t = table(&records, Some("nijii")).unwrap();
        let lines: Vec<&str> = t.lines().collect();
        assert!(lines[0].starts_with("platform  metric"), "{t}");
        assert!(lines[1].contains("nijii/none") && lines[1].trim_end().ends_with("602.0"), "{t}");
        assert!(lines[2].contains("kmp/none") && lines[2].contains("+100.0") && lines[2].contains("[+"), "{t}");
        assert!(table(&records, Some("rn")).unwrap_err().contains("no app or app/variant rn"));
    }
}
