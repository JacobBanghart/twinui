//! The networking spike (docs/spikes/networking.md), Feed's second screen: fetches JSON from a
//! public API and shows it, through twinui-http's Rust client (ureq + rustls) or the platform's
//! (HttpURLConnection, URLSession), switched by a toggle. "Measure" fetches about 1 MB five times
//! with the chosen client and shows the times.

use std::time::Instant;

/// What an empty address field fetches: 100 posts, about 27 KB.
pub const POSTS: &str = "https://jsonplaceholder.typicode.com/posts";
/// About 1 MB of JSON (5,000 photo records), for Measure.
pub const PHOTOS: &str = "https://jsonplaceholder.typicode.com/photos";
const ROUNDS: usize = 5;

twinui::screen! {
    /// Posts from a JSON API, fetched with the Rust client or the platform's.
    pub struct Posts {
        /// The address to fetch; empty for the posts.
        url: String,
        /// The platform's client (HttpURLConnection, URLSession) instead of the Rust one.
        platform: bool,
        status: String,
        posts: Vec<Post>,
        busy: bool,
    }

    /// One row: a post's title and body, or an object's key and value, and its author's avatar.
    pub struct Post {
        pub title: String,
        pub body: String,
        /// An https: address, or empty (the placeholder).
        pub avatar: String,
    }

    impl Posts {
        /// Fetches the address (or the posts) and shows what came back; nothing while a fetch runs.
        fn load(&mut self) {
            if self.busy {
                return;
            }
            let url = if self.url.trim().is_empty() { POSTS.to_owned() } else { self.url.trim().to_owned() };
            self.busy = true;
            self.status = format!("Loading with {}…", self.client());
            fetch(self.platform, url, Instant::now(), |feed, result, ms| feed.loaded(result, ms));
        }

        /// Fetches about 1 MB five times, one after another, and shows the times.
        fn measure(&mut self) {
            if self.busy {
                return;
            }
            self.busy = true;
            self.status = format!("Measuring {} with {}…", PHOTOS, self.client());
            measure_round(self.platform, Vec::new());
        }

        /// Which client the toggle picks.
        fn client(&self) -> String {
            if self.platform { "the platform's client" } else { "the Rust client" }.into()
        }

        fn back(&mut self) {
            twinui::navigation::back();
        }
    }

    view {
        List(posts, padding: 16) |post, index| {
            header(gap: 12) {
                Button("‹ Feed", action: back, style: plain, id: "posts-back")
                Text("Posts", style: title)
                TextField(url, placeholder: "https://jsonplaceholder.typicode.com/posts", on_submit: load, id: "feed-url")
                Toggle("Platform client", bind: platform)
                Row(gap: 8) {
                    Button("Load", action: load, id: "feed-load")
                    Button("Measure 1 MB", action: measure, style: plain, id: "feed-measure")
                }
                Text(status, style: caption, id: "feed-status")
            }
            Image(url: post.avatar, placeholder: "person.circle", label: "Author", size: 40, shape: circle)
            Column(gap: 4, fill: true) {
                Text(post.title, style: headline)
                Text(post.body, style: caption, lines: 3)
            }
        }
    }
}

/// What a fetch brought back, or why nothing did.
pub type Fetched = Result<Fetch, String>;

/// A response's status and body.
pub struct Fetch {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Fetches `url` with the chosen client; `then` gets the screen's state, the result and how
/// long it took, on the client's thread.
fn fetch(platform: bool, url: String, started: Instant, then: impl FnOnce(&mut Posts, Fetched, u128) + Send + 'static) {
    #[cfg(feature = "http")]
    {
        let backend = if platform { twinui_http::Backend::Platform } else { twinui_http::Backend::Rust };
        let request = twinui_http::Request::get(&url).header("Accept", "application/json");
        twinui_http::send_with(backend, request, move |result| {
            let ms = started.elapsed().as_millis();
            let result = result.map(|r| Fetch { status: r.status, body: r.body }).map_err(|e| e.to_string());
            PostsModel::shared().update(|feed| then(feed, result, ms));
        });
    }
    #[cfg(not(feature = "http"))]
    {
        let _ = (platform, url, started);
        std::thread::spawn(move || PostsModel::shared().update(|feed| then(feed, Err("built without HTTP".into()), 0)));
    }
}

/// One of Measure's fetches; the next starts when it's done.
fn measure_round(platform: bool, mut times: Vec<u128>) {
    fetch(platform, PHOTOS.into(), Instant::now(), move |feed, result, ms| match result {
        Ok(fetch) if fetch.status == 200 => {
            times.push(ms);
            if times.len() < ROUNDS {
                feed.status = format!("Measuring: {} of {ROUNDS}…", times.len());
                measure_round(platform, times);
            } else {
                feed.busy = false;
                feed.status = format!("{} bytes with {}: {}", fetch.body.len(), feed.client(), summary(&times));
            }
        }
        Ok(fetch) => feed.failed(format!("HTTP {}", fetch.status)),
        Err(error) => feed.failed(error),
    });
}

/// "first 412 ms, then median 96 ms (88–130)".
fn summary(times: &[u128]) -> String {
    let mut warm = times[1..].to_vec();
    warm.sort();
    match (warm.first(), warm.last()) {
        (Some(low), Some(high)) => format!("first {} ms, then median {} ms ({low}–{high})", times[0], warm[warm.len() / 2]),
        _ => format!("{} ms", times[0]),
    }
}

impl Posts {
    fn loaded(&mut self, result: Fetched, ms: u128) {
        let fetch = match result {
            Ok(fetch) => fetch,
            Err(error) => return self.failed(error),
        };
        self.busy = false;
        self.posts = rows(&fetch.body);
        self.status = format!("HTTP {}, {} bytes in {ms} ms with {}", fetch.status, fetch.body.len(), self.client());
    }

    fn failed(&mut self, error: String) {
        self.busy = false;
        self.status = format!("Failed with {}: {error}", self.client());
    }
}

/// The avatar of GitHub's user `id`, 80 pixels across.
pub fn avatar(id: u64) -> String {
    format!("https://avatars.githubusercontent.com/u/{id}?s=80")
}

/// A JSON array's objects as rows (title and body, or the first two text fields), or an
/// object's fields as rows; nothing for anything else.
pub fn rows(body: &[u8]) -> Vec<Post> {
    let Ok(json) = serde_json::from_slice::<serde_json::Value>(body) else { return Vec::new() };
    let text = |value: &serde_json::Value| match value {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    };
    match json {
        serde_json::Value::Array(items) => items
            .iter()
            .filter_map(|item| item.as_object())
            .map(|item| {
                let mut strings = item.values().filter(|v| v.is_string()).map(text);
                let title = item.get("title").or(item.get("name")).map(text).or_else(|| strings.next()).unwrap_or_default();
                let body = item.get("body").or(item.get("description")).map(text).or_else(|| strings.next()).unwrap_or_default();
                // jsonplaceholder has authors (userId 1 to 10) but no pictures: GitHub's first users'.
                let avatar = item.get("userId").and_then(|id| id.as_u64()).map_or(String::new(), avatar);
                Post { title, body, avatar }
            })
            .collect(),
        serde_json::Value::Object(fields) => fields.iter().map(|(key, value)| Post { title: key.clone(), body: text(value), avatar: String::new() }).collect(),
        _ => Vec::new(),
    }
}
