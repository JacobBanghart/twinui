//! HTTP from Rust, through one of two clients behind the same calls:
//!
//! - [`Backend::Platform`], the default on the phone: its own client (HttpURLConnection on
//!   Android, URLSession on iOS) through the adapter, with the system's proxy, trust and
//!   cleartext rules. Every body crosses UniFFI as bytes (about 10 ms a megabyte).
//! - [`Backend::Rust`] (the `rust` feature), the default where no adapter is installed: ureq
//!   with rustls, in the app's library. The same code on both phones and on the host; Mozilla's
//!   roots, or with `platform-verifier` the phone's.
//!
//! ```ignore
//! twinui_http::get("https://jsonplaceholder.typicode.com/posts", |result| match result {
//!     Ok(response) if response.ok() => FeedModel::shared().update(|feed| feed.show(&response.body)),
//!     Ok(response) => …, // a 404 is a response, not an error
//!     Err(error) => …,
//! });
//! ```
//!
//! The answer comes on a background thread (the Rust client's, the adapter's pool or URLSession's),
//! never the UI thread: update a screen with `…Model::shared().update`. When twinui::task lands,
//! an `async fn fetch(request) -> Result<Response, HttpError>` wraps [`send`] with a oneshot.
//!
//! Certificate pins are platform config (twinui.toml `[[http.pins]]`; see [`pins`]), and both
//! clients enforce them: a chain without a pinned key fails with [`HttpError::Pinning`], and so
//! does the Rust client's http: to a pinned host, which never leaves the phone.

use std::cell::Cell;
use std::sync::{Arc, Mutex, PoisonError, RwLock};

pub mod pins;
#[cfg(feature = "rust")]
mod rust;

pub use pins::{PinScope, PinSet, install_http_pins};

uniffi::setup_scaffolding!();

/// A header, as sent or received. Names are compared without case.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Header {
    pub name: String,
    pub value: String,
}

/// What to ask a server.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Request {
    /// "GET", "POST", …
    pub method: String,
    pub url: String,
    pub headers: Vec<Header>,
    /// Empty for none.
    pub body: Vec<u8>,
    /// For the whole exchange, connect to last byte; 0 for the client's default.
    pub timeout_ms: u32,
}

impl Request {
    /// A GET of `url`, with a 30 s timeout.
    pub fn get(url: &str) -> Request {
        Request { method: "GET".into(), url: url.into(), headers: Vec::new(), body: Vec::new(), timeout_ms: 30_000 }
    }

    /// A POST of `body` to `url`, as `content_type`.
    pub fn post(url: &str, content_type: &str, body: Vec<u8>) -> Request {
        Request { method: "POST".into(), body, ..Request::get(url) }.header("Content-Type", content_type)
    }

    pub fn header(mut self, name: &str, value: &str) -> Request {
        self.headers.push(Header { name: name.into(), value: value.into() });
        self
    }
}

/// What the server answered, whatever the status: a 404 is a response, not an error.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct Response {
    pub status: u16,
    pub headers: Vec<Header>,
    /// Decompressed (both clients undo gzip).
    pub body: Vec<u8>,
}

impl Response {
    /// A 2xx status.
    pub fn ok(&self) -> bool {
        (200..300).contains(&self.status)
    }

    /// The first header called `name`, ignoring case.
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|h| h.name.eq_ignore_ascii_case(name)).map(|h| h.value.as_str())
    }

    /// The body as text (UTF-8, invalid bytes replaced).
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.body).into_owned()
    }
}

/// Why there's no response. Both clients' errors map onto these.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum HttpError {
    /// No network, the name didn't resolve, or the server refused the connection.
    Unreachable { message: String },
    /// The request's `timeout_ms` passed.
    Timeout,
    /// The server's certificate wasn't trusted, or the handshake failed.
    Tls { message: String },
    /// The certificate was trusted, but none of the keys in its chain is one the host is pinned
    /// to (twinui.toml `[[http.pins]]`): a server that changed its keys, or someone in between.
    /// Or the request was http: to a pinned host, and wasn't sent.
    Pinning { message: String },
    /// The platform refused the request: cleartext http: to a host it isn't allowed for (Android's
    /// network security config, iOS's App Transport Security). The Rust client's answer to a
    /// redirect from https: to http:.
    NotPermitted { message: String },
    /// A URL that isn't one, or anything else.
    Other { message: String },
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            HttpError::Unreachable { message } => write!(f, "unreachable: {message}"),
            HttpError::Timeout => write!(f, "timed out"),
            HttpError::Tls { message } => write!(f, "TLS: {message}"),
            HttpError::Pinning { message } => write!(f, "certificate pinning: {message}"),
            HttpError::NotPermitted { message } => write!(f, "not permitted: {message}"),
            HttpError::Other { message } => write!(f, "{message}"),
        }
    }
}

/// Which client sends requests.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum Backend {
    /// ureq + rustls in the app's library (the `rust` feature).
    Rust,
    /// The adapter: HttpURLConnection on Android, URLSession on iOS (and a fake in tests).
    Platform,
}

/// The native side: twinui-http's Kotlin and Swift implement it, and install it at startup.
#[uniffi::export(with_foreign)]
pub trait HttpPlatform: Send + Sync {
    /// Starts `request` and returns; answers exactly once through `answer`, from any thread.
    fn send(&self, request: Request, answer: Arc<HttpAnswer>);
}

type Answer = Box<dyn FnOnce(Result<Response, HttpError>) + Send>;

/// Where a platform request's answer goes: the adapter calls [`HttpAnswer::respond`] or
/// [`HttpAnswer::fail`] once; later calls do nothing.
#[derive(uniffi::Object)]
pub struct HttpAnswer(Mutex<Option<Answer>>);

#[uniffi::export]
impl HttpAnswer {
    pub fn respond(&self, response: Response) {
        self.finish(Ok(response));
    }

    pub fn fail(&self, error: HttpError) {
        self.finish(Err(error));
    }
}

impl HttpAnswer {
    fn new(answer: Answer) -> Arc<HttpAnswer> {
        Arc::new(HttpAnswer(Mutex::new(Some(answer))))
    }

    fn finish(&self, result: Result<Response, HttpError>) {
        let answer = self.0.lock().unwrap_or_else(PoisonError::into_inner).take();
        if let Some(answer) = answer {
            later(answer, result);
        }
    }
}

impl Drop for HttpAnswer {
    /// An adapter that dropped the request without answering: the caller still hears.
    fn drop(&mut self) {
        if let Some(answer) = self.0.get_mut().unwrap_or_else(PoisonError::into_inner).take() {
            later(answer, Err(HttpError::Other { message: "the platform dropped the request".into() }));
        }
    }
}

thread_local! {
    /// Set while this thread is inside [`send_with`].
    static SENDING: Cell<bool> = const { Cell::new(false) };
}

/// Runs `answer` now, or on a thread of its own if this thread is still inside [`send_with`]: a
/// screen's action that sends holds its state, and the answer usually updates that screen.
fn later(answer: Answer, result: Result<Response, HttpError>) {
    if !SENDING.get() {
        return answer(result);
    }
    if let Err(e) = std::thread::Builder::new().name("twinui-http".into()).spawn(move || answer(result)) {
        log::error!("twinui-http: no thread for an answer: {e}");
    }
}

static PLATFORM: RwLock<Option<Arc<dyn HttpPlatform>>> = RwLock::new(None);
/// The app's choice, if it made one.
static BACKEND: RwLock<Option<Backend>> = RwLock::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_http_platform(platform: Arc<dyn HttpPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Which client [`send`] and [`get`] use from now on, instead of the default (see [`backend`]).
pub fn set_backend(backend: Backend) {
    *BACKEND.write().unwrap_or_else(PoisonError::into_inner) = Some(backend);
}

/// The client [`send`] and [`get`] use: the app's choice; otherwise the platform's where one is
/// installed (on the phone), and the Rust client where none is (tests, tools on the host).
pub fn backend() -> Backend {
    if let Some(chosen) = *BACKEND.read().unwrap_or_else(PoisonError::into_inner) {
        return chosen;
    }
    let installed = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).is_some();
    if installed || cfg!(not(feature = "rust")) { Backend::Platform } else { Backend::Rust }
}

/// GETs `url`; `answer` gets the response or why there's none, on a background thread.
pub fn get(url: &str, answer: impl FnOnce(Result<Response, HttpError>) + Send + 'static) {
    send(Request::get(url), answer);
}

/// Sends `request` with the current [`backend`]; `answer` gets the response or why there's
/// none, on a background thread.
pub fn send(request: Request, answer: impl FnOnce(Result<Response, HttpError>) + Send + 'static) {
    send_with(backend(), request, answer);
}

/// Sends `request` with `backend`, whatever the current one is. `answer` never runs before this
/// returns, so an action can send and its answer update the same screen.
pub fn send_with(backend: Backend, request: Request, answer: impl FnOnce(Result<Response, HttpError>) + Send + 'static) {
    let url = request.url.clone();
    let answer: Answer = Box::new(move |result| {
        // Worth a line in the log whichever client saw it: it's either a server whose keys
        // changed under a shipped app, or an attack.
        if let Err(HttpError::Pinning { message }) = &result {
            log::error!("twinui-http: {url}: certificate pinning failed with the {backend:?} client: {message}");
        }
        answer(result)
    });
    let outer = SENDING.replace(true);
    match backend {
        #[cfg(feature = "rust")]
        Backend::Rust => rust::send(request, answer),
        #[cfg(not(feature = "rust"))]
        Backend::Rust => later(answer, Err(HttpError::Other { message: "twinui-http was built without the `rust` feature".into() })),
        Backend::Platform => {
            let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
            match platform {
                Some(platform) => platform.send(request, HttpAnswer::new(answer)),
                None => {
                    log::warn!("twinui-http: no platform installed; not sending {}", request.url);
                    later(answer, Err(HttpError::Other { message: "no HTTP platform installed".into() }))
                }
            }
        }
    }
    SENDING.set(outer);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// A platform that answers every request with its URL, from another thread.
    struct Echo;

    impl HttpPlatform for Echo {
        fn send(&self, request: Request, answer: Arc<HttpAnswer>) {
            std::thread::spawn(move || {
                answer.respond(Response { status: 200, headers: vec![], body: request.url.into_bytes() });
                // A second answer is ignored.
                answer.fail(HttpError::Timeout);
            });
        }
    }

    /// A platform that answers before `send` returns.
    struct Eager;

    impl HttpPlatform for Eager {
        fn send(&self, _request: Request, answer: Arc<HttpAnswer>) {
            answer.fail(HttpError::Other { message: "not a URL".into() });
        }
    }

    /// A platform that loses every request.
    struct Forgetful;

    impl HttpPlatform for Forgetful {
        fn send(&self, _request: Request, _answer: Arc<HttpAnswer>) {}
    }

    /// The platform and the pins are the process's: one test at a time.
    pub(crate) static SERIAL: Mutex<()> = Mutex::new(());

    #[test]
    fn the_platform_answers_once() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_http_platform(Arc::new(Echo));
        let (tx, rx) = mpsc::channel();
        send_with(Backend::Platform, Request::get("https://example.com/a"), move |r| tx.send(r).unwrap());
        let response = rx.recv().unwrap().unwrap();
        assert_eq!(response.text(), "https://example.com/a");
        assert!(rx.recv().is_err(), "answered once");
    }

    #[test]
    fn a_dropped_request_still_answers() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_http_platform(Arc::new(Forgetful));
        let (tx, rx) = mpsc::channel();
        send_with(Backend::Platform, Request::get("https://example.com"), move |r| tx.send(r).unwrap());
        assert!(matches!(rx.recv().unwrap(), Err(HttpError::Other { .. })));
    }

    #[test]
    fn an_eager_answer_waits_for_send_to_return() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_http_platform(Arc::new(Eager));
        let state = Arc::new(Mutex::new(0));
        let (tx, rx) = mpsc::channel();
        {
            // An action holding its screen's state while it sends.
            let mut held = state.lock().unwrap();
            let state = state.clone();
            send_with(Backend::Platform, Request::get("nope"), move |r| {
                *state.lock().unwrap() += 1;
                tx.send(r).unwrap();
            });
            *held += 10;
        }
        assert!(rx.recv().unwrap().is_err());
        assert_eq!(*state.lock().unwrap(), 11);
    }

    #[test]
    fn headers_ignore_case() {
        let request = Request::post("https://example.com", "application/json", b"{}".to_vec());
        assert_eq!(request.method, "POST");
        let response = Response { status: 201, headers: request.headers, body: vec![] };
        assert!(response.ok());
        assert_eq!(response.header("content-type"), Some("application/json"));
    }
}
