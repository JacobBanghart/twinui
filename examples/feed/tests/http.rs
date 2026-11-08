//! Feed's Posts screen driven as the native screens drive it, with each client: the platform's
//! through a fake adapter, the Rust one for real against a server on localhost. No test reaches
//! the internet.

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use feed::posts::{self, PostsModel};
use twinui_http::{Header, HttpAnswer, HttpPlatform, Request, Response};

/// The model is the process's one: one test at a time.
static SERIAL: Mutex<()> = Mutex::new(());

/// Answers every request with `body`, from another thread, as OkHttp or URLSession would;
/// remembers what it was asked.
struct FakePlatform {
    body: &'static str,
    asked: Mutex<Vec<Request>>,
}

impl HttpPlatform for FakePlatform {
    fn send(&self, request: Request, answer: Arc<HttpAnswer>) {
        self.asked.lock().unwrap().push(request);
        let body = self.body.as_bytes().to_vec();
        std::thread::spawn(move || {
            let headers = vec![Header { name: "Content-Type".into(), value: "application/json".into() }];
            answer.respond(Response { status: 200, headers, body });
        });
    }
}

/// Waits for the fetch the last action started to finish.
fn settle(model: &PostsModel) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while model.status().ends_with('…') {
        assert!(Instant::now() < deadline, "still {}", model.status());
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn the_platform_client_fills_the_list() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let platform = Arc::new(FakePlatform {
        body: r#"[{"id": 1, "title": "sunt aut facere", "body": "quia et suscipit"}, {"id": 2, "title": "qui est esse", "body": "est rerum"}]"#,
        asked: Mutex::new(Vec::new()),
    });
    twinui_http::install_http_platform(platform.clone());
    let model = PostsModel::shared();
    model.set_url(String::new());
    model.set_platform(true);
    model.load();
    settle(&model);

    let asked = platform.asked.lock().unwrap();
    assert_eq!(asked.len(), 1);
    assert_eq!(asked[0].url, posts::POSTS, "an empty field fetches the posts");
    assert_eq!(asked[0].headers[0].name, "Accept");
    let posts = model.posts();
    assert_eq!(posts.iter().map(|p| p.title.as_str()).collect::<Vec<_>>(), ["sunt aut facere", "qui est esse"]);
    assert_eq!(posts[1].body, "est rerum");
    assert!(model.status().starts_with("HTTP 200, "), "{}", model.status());
    assert!(model.status().ends_with("with the platform's client"), "{}", model.status());
}

#[test]
fn the_rust_client_fetches_for_real() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/repos/rust-lang/rust", listener.local_addr().unwrap());
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut seen = Vec::new();
        let mut buf = [0; 4096];
        while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
            let n = stream.read(&mut buf).unwrap();
            seen.extend_from_slice(&buf[..n]);
        }
        let body = r#"{"full_name": "rust-lang/rust", "stargazers_count": 100000}"#;
        write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\n\r\n{body}", body.len()).unwrap();
        String::from_utf8(seen).unwrap()
    });

    let model = PostsModel::shared();
    model.set_url(url);
    model.set_platform(false);
    model.load();
    settle(&model);

    assert!(server.join().unwrap().starts_with("GET /repos/rust-lang/rust HTTP/1.1"));
    let posts = model.posts();
    assert_eq!(posts.len(), 2, "an object's fields are the rows");
    assert_eq!((posts[0].title.as_str(), posts[0].body.as_str()), ("full_name", "rust-lang/rust"));
    assert!(model.status().ends_with("with the Rust client"), "{}", model.status());
}

#[test]
fn a_failure_says_why() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    let model = PostsModel::shared();
    model.set_url(format!("http://127.0.0.1:{port}"));
    model.set_platform(false);
    model.load();
    settle(&model);
    assert!(model.status().starts_with("Failed with the Rust client: unreachable"), "{}", model.status());
}

#[test]
fn rows_from_any_json() {
    assert!(posts::rows(b"not json").is_empty());
    assert!(posts::rows(b"42").is_empty());
    let rows = posts::rows(br#"[{"id": 1, "name": "ureq", "description": "Simple HTTP"}, {"login": "octocat"}]"#);
    assert_eq!((rows[0].title.as_str(), rows[0].body.as_str()), ("ureq", "Simple HTTP"));
    assert_eq!(rows[1].title, "octocat", "no title: the first text");
    assert_eq!(rows[1].avatar, "", "no author: no avatar (the placeholder)");
    let rows = posts::rows(br#"[{"userId": 3, "title": "t", "body": "b"}]"#);
    assert_eq!(rows[0].avatar, "https://avatars.githubusercontent.com/u/3?s=80");
}

/// The real API through the Rust client: `cargo test -p feed -- --ignored`.
#[test]
#[ignore = "reaches jsonplaceholder.typicode.com"]
fn live_posts() {
    let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
    let model = PostsModel::shared();
    model.set_url(String::new());
    model.set_platform(false);
    model.load();
    settle(&model);
    assert_eq!(model.posts().len(), 100, "{}", model.status());
    model.measure();
    while !model.status().contains(" bytes with ") {
        assert!(!model.status().starts_with("Failed"), "{}", model.status());
        std::thread::sleep(Duration::from_millis(20));
    }
    eprintln!("{}", model.status());
}
