//! The async spike's app: a feed that takes a while to load, loaded three ways. On the UI
//! thread (the whole app freezes), and on a thread of its own that updates the model when it's
//! done. A clock ticks every second and a field takes typing, so a frozen UI shows.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

uniffi::setup_scaffolding!();

/// How long a load takes, in ms: past Android's 5 s input-dispatch ANR when it blocks the UI
/// thread. Tests shorten it.
pub static SLOW_MS: AtomicU64 = AtomicU64::new(6_000);

fn slow() -> Duration {
    Duration::from_millis(SLOW_MS.load(Ordering::Relaxed))
}

/// The slow work: a server, a big file, a query. Here a sleep, then a page of items.
pub fn fetch(page: i32, slow: Duration) -> Vec<String> {
    std::thread::sleep(slow);
    (1..=5).map(|i| format!("Page {page}, item {i}")).collect()
}

twinui::screen! {
    /// A feed that takes a while to load.
    pub struct Feed {
        items: Vec<String>,
        status: String,
        /// Typed while a load runs: does the field still take keys?
        draft: String,
        /// Seconds the screen has shown: stops when the UI thread is blocked.
        seconds: i32,
        page: i32,
        /// Bumped by two threads at once (`race`); ends at 2 × RACE if no change is lost.
        count: i32,
    }

    impl Feed {
        fn tick(&mut self) {
            self.seconds += 1;
        }

        /// The slow work in the action: the UI thread waits for it, holding the state's lock.
        fn load_blocking(&mut self) {
            self.page += 1;
            self.status = "Loading (UI thread)…".into();
            self.items = fetch(self.page, slow());
            self.status = format!("Loaded page {} on the UI thread", self.page);
        }

        /// The slow work on a thread of its own, which updates the model when it's done.
        fn load_thread(&mut self) {
            self.page += 1;
            let page = self.page;
            self.status = format!("Loading page {page} (thread)…");
            std::thread::spawn(move || {
                let items = fetch(page, slow());
                FeedModel::shared().update(|feed| {
                    feed.items = items;
                    feed.status = format!("Loaded page {page} on a thread");
                });
            });
        }

        /// Two threads each add RACE to `count`, one update at a time.
        fn race(&mut self) {
            self.count = 0;
            for _ in 0..2 {
                std::thread::spawn(|| {
                    for _ in 0..RACE {
                        FeedModel::shared().update(Feed::bump);
                    }
                });
            }
        }

        pub fn bump(&mut self) {
            self.count += 1;
        }

        fn has_items(&self) -> bool {
            !self.items.is_empty()
        }
    }

    view(every_second: tick) {
        Column(spacing: 12, padding: 16) {
            Text("Feed", style: title)
            Text(seconds, id: "feed-seconds")
            TextField(draft, placeholder: "Type while it loads", id: "feed-draft")
            Row(spacing: 8) {
                Button("Block", action: load_blocking, id: "feed-block")
                Button("Thread", action: load_thread, id: "feed-thread")
            }
            Row(spacing: 8) {
                Button("Race", action: race, id: "feed-race")
                Text(count, id: "feed-count")
            }
            Text(status, style: caption, id: "feed-status")
            if has_items {
                for item in items {
                    Text(item)
                }
            }
            Spacer()
        }
    }
}

/// Each racing thread's updates.
pub const RACE: i32 = 2000;
