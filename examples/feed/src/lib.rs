//! The async spike's app: a feed that takes a while to load, loaded three ways. On the UI
//! thread (the whole app freezes); on a thread of its own that updates the model when it's
//! done; and with twinui::task, into a `Loadable` the view shows loading and failing from. A
//! clock ticks every second and a field takes typing, so a frozen UI shows. Its HTTP button
//! opens Posts (src/posts.rs, the networking spike): a real API through twinui-http. Its Pictures
//! button opens Pictures (src/pictures.rs): Image(url:) from a server the tests start.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use twinui::task::{Loadable, blocking};

uniffi::setup_scaffolding!();

pub mod pictures;
pub mod posts;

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

/// [`fetch`] as a server that refuses every third page.
pub fn fetch_page(page: i32, slow: Duration) -> Result<Vec<String>, String> {
    let items = fetch(page, slow);
    if page % 3 == 0 { Err(format!("The server refused page {page}")) } else { Ok(items) }
}

twinui::screen! {
    /// A feed that takes a while to load.
    pub struct Feed {
        items: Loadable<Vec<String>>,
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
            self.items.value = fetch(self.page, slow());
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
                    feed.items.value = items;
                    feed.status = format!("Loaded page {page} on a thread");
                });
            });
        }

        /// The slow work with twinui::task: off the UI thread, and back on it into `items`. A
        /// load started while one runs replaces it.
        fn load(&mut self) {
            self.page += 1;
            let page = self.page;
            self.status = format!("Page {page} (task)");
            self.items.load(blocking(move || fetch_page(page, slow())), |feed: &mut Feed| &mut feed.items);
        }

        /// Two loads, the first slower: without cancelling, the first would land last.
        fn load_twice(&mut self) {
            self.page += 2;
            let (first, second) = (self.page - 1, self.page);
            self.status = format!("Pages {first} then {second} (task)");
            self.items.load(blocking(move || fetch_page(first, slow())), |feed: &mut Feed| &mut feed.items);
            self.items.load(blocking(move || fetch_page(second, slow() / 4)), |feed: &mut Feed| &mut feed.items);
        }

        fn stop(&mut self) {
            self.items.cancel();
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

        /// The networking spike's screen.
        fn open_posts(&mut self) {
            twinui::navigation::push(posts::Posts::ROUTE);
        }

        /// Pictures from a server of the tests' own (Image(url:)).
        fn open_pictures(&mut self) {
            twinui::navigation::push(pictures::Pictures::ROUTE);
        }

        pub fn bump(&mut self) {
            self.count += 1;
        }

        fn has_items(&self) -> bool {
            !self.items.value.is_empty()
        }
    }

    view(every_second: tick) {
        Column(gap: 12, padding: 16) {
            Text("Feed", style: title)
            Text(seconds, id: "feed-seconds")
            TextField(draft, placeholder: "Type while it loads", id: "feed-draft")
            Row(gap: 8) {
                Button("Block", action: load_blocking, id: "feed-block")
                Button("Thread", action: load_thread, id: "feed-thread")
            }
            Row(gap: 8) {
                Button("Task", action: load, id: "feed-task")
                Button("Twice", action: load_twice, id: "feed-twice")
                Button("Stop", action: stop, id: "feed-stop")
            }
            Row(gap: 8) {
                Button("Race", action: race, id: "feed-race")
                Text(count, id: "feed-count", fill: true)
                Button("HTTP", action: open_posts, style: plain, id: "feed-http")
                Button("Pictures", action: open_pictures, style: plain, id: "feed-pictures")
            }
            Text(status, style: caption, id: "feed-status")
            if items.loading {
                Text("Loading…", id: "feed-loading")
            }
            Text(items.error, id: "feed-error")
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
