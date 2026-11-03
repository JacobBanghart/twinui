//! twinui::task in the Feed: loads off the UI thread land in its `Loadable`, the newest wins,
//! and a cancelled one never lands. No UI thread here: `settle()` runs its queue on this one.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use feed::{FeedModel, FeedObserver, SLOW_MS};
use twinui::task::settle;

/// The tests share the one Feed model that tasks update: one at a time.
fn serial() -> MutexGuard<'static, ()> {
    static LOCK: Mutex<()> = Mutex::new(());
    let guard = LOCK.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    SLOW_MS.store(200, Ordering::Relaxed);
    let model = FeedModel::shared();
    model.stop();
    settle();
    guard
}

struct Changes(Mutex<Vec<Vec<String>>>);

impl FeedObserver for Changes {
    fn changed(&self, names: Vec<String>) {
        self.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(names);
    }
}

/// The first page number in the status ("Page 4 (task)", "Pages 5 then 6 (task)").
fn page_of(status: &str) -> i32 {
    status.split(' ').nth(1).unwrap().parse().unwrap()
}

/// The page shows, or (every third) its error does.
fn assert_landed(model: &FeedModel, page: i32) {
    match model.items_error() {
        Some(error) => assert_eq!(error, format!("The server refused page {page}")),
        None => assert_eq!(model.items()[0], format!("Page {page}, item 1")),
    }
}

#[test]
fn a_load_returns_at_once_and_lands_later() {
    let _serial = serial();
    let model = FeedModel::shared();
    let changes = Arc::new(Changes(Mutex::new(Vec::new())));
    model.observe(changes.clone());

    let start = Instant::now();
    model.load();
    assert!(start.elapsed() < Duration::from_millis(50), "the action returned at once");
    assert!(model.items_loading());
    settle();
    assert!(!model.items_loading());
    assert_landed(&model, page_of(&model.status()));
    // The view was told: loading, then not (with the items or the error).
    let changes = changes.0.lock().unwrap().clone();
    let told: Vec<_> = changes.iter().filter(|names| names.contains(&"items_loading".to_string())).collect();
    assert_eq!(told.len(), 2, "{changes:?}");
    assert!(told[1].contains(&"items".to_string()) || told[1].contains(&"items_error".to_string()), "{changes:?}");
}

#[test]
fn the_newest_load_wins() {
    let _serial = serial();
    let model = FeedModel::shared();
    // Pages n (slow) then n + 1 (fast): n is cancelled, so n + 1 stays even though n ends last.
    model.load_twice();
    let second = page_of(&model.status()) + 1;
    std::thread::sleep(Duration::from_millis(300)); // past the slow one's end
    settle();
    assert_landed(&model, second);
}

#[test]
fn a_failed_load_keeps_what_was_shown() {
    let _serial = serial();
    let model = FeedModel::shared();
    // Loads until one fails (every third page does).
    loop {
        let before = model.items();
        model.load();
        settle();
        if let Some(error) = model.items_error() {
            assert!(error.starts_with("The server refused page"), "{error}");
            assert_eq!(model.items(), before, "the old page stays");
            break;
        }
    }
    // The next one clears the error.
    model.load();
    settle();
    assert_eq!(model.items_error(), None);
}

#[test]
fn a_stopped_load_never_lands() {
    let _serial = serial();
    let model = FeedModel::shared();
    let before = model.items();
    model.load();
    model.stop();
    assert!(!model.items_loading());
    std::thread::sleep(Duration::from_millis(300));
    settle();
    assert_eq!(model.items(), before);
}
