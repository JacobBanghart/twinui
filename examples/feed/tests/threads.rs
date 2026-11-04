//! What happens today when an action does slow work, on the host: the model driven the way the
//! generated SwiftUI and Compose drive it, with observers standing in for their stores.

use std::sync::atomic::Ordering;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use feed::{Feed, FeedModel, FeedObserver, RACE, SLOW_MS};

fn quick() {
    SLOW_MS.store(300, Ordering::Relaxed);
}

/// A slow action holds the screen's lock, so the UI thread can't even read the state while it
/// runs: moving the call off the UI thread wouldn't help a store that reads back.
#[test]
fn a_slow_action_blocks_every_read_of_the_screen() {
    quick();
    let model = FeedModel::new();
    let ui = {
        let model = model.clone();
        thread::spawn(move || model.load_blocking())
    };
    thread::sleep(Duration::from_millis(50));
    let start = Instant::now();
    let _ = model.expr_seconds(); // what a recomposition, or a tick's read-back, does (Rust writes the number: D10c)
    let waited = start.elapsed();
    ui.join().unwrap();
    assert!(waited >= Duration::from_millis(200), "the read waited {waited:?}");
}

/// update() from another thread works: it changes the state and tells the observers, on that
/// thread (not the UI thread).
#[test]
fn update_from_a_thread_notifies_on_that_thread() {
    quick();
    struct Threads(Mutex<Vec<(thread::ThreadId, Vec<String>)>>);
    impl FeedObserver for Threads {
        fn changed(&self, names: Vec<String>) {
            self.0.lock().unwrap().push((thread::current().id(), names));
        }
    }
    let model = FeedModel::shared();
    let seen = Arc::new(Threads(Mutex::new(Vec::new())));
    model.observe(seen.clone());
    model.load_thread();
    let deadline = Instant::now() + Duration::from_secs(5);
    while !model.status().starts_with("Loaded") {
        assert!(Instant::now() < deadline, "the thread never finished");
        thread::sleep(Duration::from_millis(10));
    }
    let seen = seen.0.lock().unwrap();
    let ui = thread::current().id();
    let from_thread = seen.iter().find(|(_, names)| names.contains(&"items".to_string())).unwrap();
    assert_ne!(from_thread.0, ui, "the change came on the loading thread");
}

/// update() from another thread while the UI thread runs one of the screen's actions waits
/// for it to finish. (Its guard used to be a try_lock, which couldn't tell another thread's
/// action from its own, and panicked.)
#[test]
fn update_from_a_thread_waits_for_a_running_action() {
    quick();
    let model = FeedModel::new();
    let ui = {
        let model = model.clone();
        thread::spawn(move || model.load_blocking())
    };
    thread::sleep(Duration::from_millis(50));
    let start = Instant::now();
    {
        let model = model.clone();
        thread::spawn(move || model.update(Feed::bump)).join().expect("update waited, without a panic");
    }
    assert!(start.elapsed() >= Duration::from_millis(200), "it waited for the action");
    ui.join().unwrap();
    assert_eq!(model.expr_count(), "1");
}

/// Two threads updating at once take turns, and lose nothing. (The try_lock guard panicked
/// here too: each found the lock taken by the other's update.)
#[test]
fn two_threads_updating_at_once_take_turns() {
    let model = FeedModel::new();
    let threads: Vec<_> = (0..2)
        .map(|_| {
            let model = model.clone();
            thread::spawn(move || {
                for _ in 0..RACE {
                    model.update(Feed::bump);
                }
            })
        })
        .collect();
    threads.into_iter().for_each(|t| t.join().expect("no update panicked"));
    assert_eq!(model.expr_count(), (2 * RACE).to_string());
}

/// update() from inside one of the screen's own actions still panics, loudly, rather than
/// deadlocking on the lock the action holds.
#[test]
fn update_from_the_screens_own_action_panics() {
    let model = FeedModel::new();
    let inner = model.clone();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        model.update(|_| inner.update(Feed::bump));
    }));
    let panic = result.expect_err("update panicked");
    let message = panic.downcast_ref::<&str>().copied().unwrap_or_default();
    assert!(message.contains("called while one of Feed's own actions runs"), "{message}");
}

/// What the generated Compose store did before it posted to the main thread: on the notifying thread, read the value back
/// over FFI and then write it to the snapshot state. Two threads notifying at once can write
/// their reads in the other order, and the screen keeps a stale value. (Typing's setter, which
/// has no guard, stands in for update() here.)
struct ReadsBackHere {
    model: Mutex<Option<Arc<FeedModel>>>,
    shown: Mutex<String>,
}

impl FeedObserver for ReadsBackHere {
    fn changed(&self, names: Vec<String>) {
        if names.iter().any(|n| n == "draft") {
            let model = self.model.lock().unwrap().clone().unwrap();
            let draft = model.draft();
            // The FFI return and the snapshot write take a moment, longer on one thread than
            // another (preemption, the snapshot's own lock).
            thread::sleep(Duration::from_micros(jitter() % 1000));
            *self.shown.lock().unwrap() = draft;
        }
    }
}

fn jitter() -> u64 {
    use std::hash::{BuildHasher, RandomState};
    RandomState::new().hash_one(Instant::now())
}

/// The Swift store: every change re-read on one thread (the main actor), in order.
struct ReadsBackOnMain {
    main: Mutex<mpsc::Sender<Box<dyn FnOnce() + Send>>>,
    model: Mutex<Option<Arc<FeedModel>>>,
    shown: Arc<Mutex<String>>,
}

impl FeedObserver for ReadsBackOnMain {
    fn changed(&self, names: Vec<String>) {
        if names.iter().any(|n| n == "draft") {
            let model = self.model.lock().unwrap().clone().unwrap();
            let shown = self.shown.clone();
            let refresh = Box::new(move || *shown.lock().unwrap() = model.draft());
            self.main.lock().unwrap().send(refresh).unwrap();
        }
    }
}

/// Two threads change the field 50 times each, in step (as a load finishing while the user
/// types).
fn race(model: &Arc<FeedModel>) {
    let start = Arc::new(std::sync::Barrier::new(2));
    let threads: Vec<_> = (0..2)
        .map(|t| {
            let (model, start) = (model.clone(), start.clone());
            thread::spawn(move || {
                for i in 0..50 {
                    start.wait();
                    model.set_draft(format!("{t}:{i}"));
                }
            })
        })
        .collect();
    threads.into_iter().for_each(|t| t.join().unwrap());
}

#[test]
fn a_store_that_reads_back_off_main_can_keep_a_stale_value() {
    let mut stale = 0;
    for _ in 0..20 {
        let model = FeedModel::new();
        let store = Arc::new(ReadsBackHere { model: Mutex::new(Some(model.clone())), shown: Mutex::new(String::new()) });
        model.observe(store.clone());
        race(&model);
        if *store.shown.lock().unwrap() != model.draft() {
            stale += 1;
        }
        store.model.lock().unwrap().take();
    }
    eprintln!("store stale after {stale} of 20 races");
    assert!(stale > 0, "no run left the store stale (a race: rerun)");
}

#[test]
fn a_store_that_reads_back_on_main_never_does() {
    for _ in 0..20 {
        let (send, receive) = mpsc::channel::<Box<dyn FnOnce() + Send>>();
        let main = thread::spawn(move || receive.into_iter().for_each(|f| f()));
        let model = FeedModel::new();
        let shown = Arc::new(Mutex::new(String::new()));
        let store = Arc::new(ReadsBackOnMain { main: Mutex::new(send), model: Mutex::new(Some(model.clone())), shown: shown.clone() });
        model.observe(store.clone());
        race(&model);
        // Close the queue and let main finish what's on it.
        *store.main.lock().unwrap() = mpsc::channel().0;
        store.model.lock().unwrap().take();
        main.join().unwrap();
        assert_eq!(*shown.lock().unwrap(), model.draft());
    }
}
