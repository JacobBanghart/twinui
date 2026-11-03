//! The measurements. `suite` times the Rust side alone (a model nobody observes); the probes time
//! each change the app's own buttons make, around the native store's re-read:
//!
//! ```text
//! action ── mutated() ─ snapshot + diff ─ Probe A ─ native store re-reads ─ Probe B
//!                       └──── diff_us ────┘         └──────── native_us ────────┘
//! ```
//!
//! Probe A observes before the native store does (installed at launch), Probe B after it
//! (installed at the first change), and observers are told in order on the caller's thread.

use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use crate::{BigListModel, BigListObserver, Row};

/// The `n`th row ever made.
pub fn row(n: u32) -> Row {
    Row {
        id: format!("row-{n:06}"),
        title: format!("Item {n}: a headline from the feed, long enough to wrap"),
        subtitle: format!("{} comments · {} points · posted in /r/rust", n % 300, n % 9_000),
        author: format!("author_{:04}", n % 5_000),
        stamp: stamp(n),
        done: false,
    }
}

/// `n` new rows, numbered from `from`.
pub fn rows(from: u32, n: u32) -> Vec<Row> {
    (from..from + n).map(row).collect()
}

pub fn stamp(seconds: u32) -> String {
    format!("{:02}:{:02}:{:02}", seconds / 3600 % 24, seconds / 60 % 60, seconds % 60)
}

struct Pending {
    action: &'static str,
    n: u32,
    mutated: Option<Instant>,
    told: Option<Instant>,
}

static PENDING: Mutex<Option<Pending>> = Mutex::new(None);
static INSTALLED: OnceLock<()> = OnceLock::new();
static AFTER: OnceLock<()> = OnceLock::new();

/// The first probe, on the app's shared model (at launch, before the native store observes).
pub fn install() {
    INSTALLED.get_or_init(|| BigListModel::shared().observe(Arc::new(Probe::Before)));
}

/// An action starts: called inside it, with the state locked.
pub fn begin(action: &'static str, n: u32) {
    if INSTALLED.get().is_none() {
        return;
    }
    // By now the native store observes (a button was tapped): Probe B goes after it.
    AFTER.get_or_init(|| BigListModel::shared().observe(Arc::new(Probe::After)));
    *PENDING.lock().unwrap() = Some(Pending { action, n, mutated: None, told: None });
}

/// The action has changed the state; the model's snapshot and diff come next.
pub fn mutated() {
    if let Some(p) = PENDING.lock().unwrap().as_mut() {
        p.mutated = Some(Instant::now());
    }
}

enum Probe {
    Before,
    After,
}

impl BigListObserver for Probe {
    fn changed(&self, names: Vec<String>) {
        let now = Instant::now();
        let mut pending = PENDING.lock().unwrap();
        match self {
            Probe::Before => {
                if let Some(p) = pending.as_mut() {
                    p.told = Some(now);
                }
            }
            Probe::After => {
                let Some(p) = pending.take() else { return };
                let (Some(mutated), Some(told)) = (p.mutated, p.told) else { return };
                log::info!(
                    "bench probe action={} n={} diff_us={} native_us={} changed={}",
                    p.action,
                    p.n,
                    (told - mutated).as_micros(),
                    (now - told).as_micros(),
                    names.join(",")
                );
            }
        }
    }
}

/// Each row's hash (std's SipHash): what a diff could compare instead of a clone.
fn fingerprint(rows: &[Row]) -> Vec<u64> {
    use std::hash::{Hash, Hasher};
    rows.iter()
        .map(|r| {
            let mut h = std::hash::DefaultHasher::new();
            (&r.id, &r.title, &r.subtitle, &r.author, &r.stamp, r.done).hash(&mut h);
            h.finish()
        })
        .collect()
}

fn us(d: Duration) -> f64 {
    d.as_secs_f64() * 1e6
}

/// Median and 90th percentile, in µs.
fn stats(mut samples: Vec<Duration>) -> (f64, f64) {
    samples.sort();
    let at = |q: f64| us(samples[((samples.len() - 1) as f64 * q).round() as usize]);
    (at(0.5), at(0.9))
}

fn time(reps: usize, mut f: impl FnMut()) -> (f64, f64) {
    f(); // warm
    stats(
        (0..reps)
            .map(|_| {
                let t = Instant::now();
                f();
                t.elapsed()
            })
            .collect(),
    )
}

/// The Rust side of each change at each size, on a model nobody observes: the action, the
/// before and after snapshots and their comparison. Then the pieces: cloning, comparing and
/// UniFFI-lowering the whole list (what `model.rows()` does before Kotlin or Swift lifts it).
pub fn suite() -> String {
    let mut out = String::from("bench suite (µs, median / p90)\n");
    let mut line = |s: String| {
        log::info!("{s}");
        out.push_str(&s);
        out.push('\n');
    };
    line("n action median p90".into());
    for n in [100u32, 1_000, 10_000] {
        let model = BigListModel::new();
        let mut made = 0;
        let (m, p) = time(5, || {
            let fresh = rows(made, n);
            made += n;
            model.update(move |s| s.rows = fresh);
        });
        // The rows are made outside the change; dropping the old ones is in it.
        line(format!("bench suite n={n} action=replace median_us={m:.0} p90_us={p:.0}"));
        let mut i = 0;
        let (m, p) = time(21, || {
            i += 1;
            model.update(|s| s.rows[(n / 2) as usize].done ^= true)
        });
        line(format!("bench suite n={n} action=toggle median_us={m:.0} p90_us={p:.0}"));
        let (m, p) = time(21, || {
            made += 1;
            let r = row(made);
            model.update(move |s| s.rows.push(r))
        });
        line(format!("bench suite n={n} action=append median_us={m:.0} p90_us={p:.0}"));
        let (m, p) = time(21, || {
            i += 1;
            model.update(|s| s.rows[0].stamp = stamp(i))
        });
        line(format!("bench suite n={n} action=tick median_us={m:.0} p90_us={p:.0}"));
        let (m, p) = time(21, || {
            i += 1;
            model.update(|s| s.status = format!("other {i}"))
        });
        line(format!("bench suite n={n} action=other median_us={m:.0} p90_us={p:.0}"));

        // The pieces.
        let list = model.rows();
        let (m, _) = time(11, || drop(std::hint::black_box(list.clone())));
        line(format!("bench piece n={n} what=clone median_us={m:.0}"));
        let other = list.clone();
        let (m, _) = time(11, || assert!(std::hint::black_box(&list) == std::hint::black_box(&other)));
        line(format!("bench piece n={n} what=eq median_us={m:.0}"));
        let (m, _) = time(11, || drop(std::hint::black_box(fingerprint(&list))));
        line(format!("bench piece n={n} what=fingerprint median_us={m:.0}"));
        let mut bytes = 0;
        let (m, _) = time(11, || {
            let buffer = <Vec<Row> as uniffi::Lower<crate::UniFfiTag>>::lower(list.clone());
            bytes = buffer.len();
            buffer.destroy();
        });
        line(format!("bench piece n={n} what=clone+lower median_us={m:.0} bytes={bytes}"));
        // What a store at the version before a toggle gets.
        model.update(|s| s.rows[1].done ^= true);
        let version = model.rows_patch(0).version;
        let (m, _) = time(11, || {
            let buffer = <crate::BigListRowsPatch as uniffi::Lower<crate::UniFfiTag>>::lower(model.rows_patch(version - 1));
            bytes = buffer.len();
            buffer.destroy();
        });
        line(format!("bench piece n={n} what=toggle_patch+lower median_us={m:.0} bytes={bytes}"));
    }
    out
}
