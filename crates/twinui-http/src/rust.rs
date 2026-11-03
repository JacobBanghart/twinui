//! The Rust client: ureq (blocking HTTP/1.1) with rustls and Mozilla's roots, one thread per
//! request. One agent for the process, so connections to a host are kept and reused.
//!
//! Where twinui::task plugs in: `send` spawns a thread; with a runtime it would run `blocking`
//! on the runtime's blocking pool (or a hyper/reqwest future), and the answer would complete a
//! oneshot instead of calling back.

use std::io::ErrorKind;
use std::sync::LazyLock;
use std::time::Duration;

use ureq::RequestExt;

use crate::{Answer, Header, HttpError, Request, Response};

/// Bigger bodies are refused rather than read into memory.
const MAX_BODY: u64 = 64 << 20;

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    #[cfg(feature = "platform-verifier")]
    let roots = ureq::tls::RootCerts::PlatformVerifier;
    #[cfg(not(feature = "platform-verifier"))]
    let roots = ureq::tls::RootCerts::WebPki;
    ureq::Agent::config_builder()
        .tls_config(ureq::tls::TlsConfig::builder().root_certs(roots).build())
        // A 404 is a Response, as on the platform.
        .http_status_as_error(false)
        .user_agent(concat!("twinui-http/", env!("CARGO_PKG_VERSION")))
        .build()
        .new_agent()
});

/// `dev.twinui.http.TwinHttp.initVerifier(Context)`: the platform verifier's way to the JVM,
/// called by the adapter at startup.
#[cfg(all(target_os = "android", feature = "platform-verifier"))]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_twinui_http_TwinHttp_initVerifier<'local>(
    mut env: jni::EnvUnowned<'local>,
    _class: jni::objects::JClass<'local>,
    context: jni::objects::JObject<'local>,
) {
    env.with_env(|env| rustls_platform_verifier::android::init_with_env(env, context))
        .resolve::<jni::errors::ThrowRuntimeExAndDefault>();
}

pub(crate) fn send(request: Request, answer: Answer) {
    let spawned = std::thread::Builder::new().name("twinui-http".into()).spawn(move || answer(blocking(&request)));
    if let Err(e) = spawned {
        log::error!("twinui-http: no thread for a request: {e}");
    }
}

/// Sends `request` and reads the whole response, on this thread.
pub(crate) fn blocking(request: &Request) -> Result<Response, HttpError> {
    let mut builder = ureq::http::Request::builder().method(request.method.as_str()).uri(request.url.as_str());
    for header in &request.headers {
        builder = builder.header(header.name.as_str(), header.value.as_str());
    }
    let built = builder.body(request.body.clone()).map_err(|e| HttpError::Other { message: e.to_string() })?;
    let timeout = (request.timeout_ms > 0).then(|| Duration::from_millis(request.timeout_ms.into()));
    let mut response = built.with_agent(&*AGENT).configure().timeout_global(timeout).run().map_err(error)?;
    let headers = response
        .headers()
        .iter()
        .map(|(name, value)| Header { name: name.as_str().into(), value: String::from_utf8_lossy(value.as_bytes()).into_owned() })
        .collect();
    let body = response.body_mut().with_config().limit(MAX_BODY).read_to_vec().map_err(error)?;
    Ok(Response { status: response.status().as_u16(), headers, body })
}

fn error(e: ureq::Error) -> HttpError {
    match e {
        ureq::Error::Timeout(_) => HttpError::Timeout,
        ureq::Error::HostNotFound | ureq::Error::ConnectionFailed => HttpError::Unreachable { message: e.to_string() },
        ureq::Error::Tls(_) | ureq::Error::Rustls(_) => HttpError::Tls { message: e.to_string() },
        ureq::Error::Io(io) => match io.kind() {
            ErrorKind::TimedOut => HttpError::Timeout,
            // getaddrinfo failed (offline, or no such name): std has no kind for it.
            _ if io.to_string().starts_with("failed to lookup address") => HttpError::Unreachable { message: io.to_string() },
            // Android without the INTERNET permission: EACCES on socket().
            ErrorKind::PermissionDenied => HttpError::NotPermitted { message: io.to_string() },
            ErrorKind::ConnectionRefused
            | ErrorKind::ConnectionReset
            | ErrorKind::NetworkUnreachable
            | ErrorKind::HostUnreachable
            | ErrorKind::NetworkDown
            | ErrorKind::NotConnected => HttpError::Unreachable { message: io.to_string() },
            // A certificate rustls (or the platform verifier) refused comes as InvalidData.
            ErrorKind::InvalidData if io.get_ref().is_some_and(|inner| inner.is::<rustls::Error>()) => {
                HttpError::Tls { message: io.to_string() }
            }
            _ => HttpError::Other { message: io.to_string() },
        },
        other => HttpError::Other { message: other.to_string() },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    /// A one-request server on localhost: answers `reply` and hands back what it was sent.
    fn serve(reply: &'static [u8]) -> (String, std::thread::JoinHandle<String>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let mut seen = Vec::new();
            let mut buf = [0; 4096];
            while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = stream.read(&mut buf).unwrap();
                seen.extend_from_slice(&buf[..n]);
            }
            stream.write_all(reply).unwrap();
            String::from_utf8_lossy(&seen).into_owned()
        });
        (url, handle)
    }

    #[test]
    fn a_get_and_its_response() {
        let (url, server) = serve(b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n[]");
        let response = blocking(&Request::get(&format!("{url}/posts")).header("Accept", "application/json")).unwrap();
        assert_eq!(response.status, 200);
        assert_eq!(response.header("content-type"), Some("application/json"));
        assert_eq!(response.body, b"[]");
        let sent = server.join().unwrap().to_lowercase();
        assert!(sent.starts_with("get /posts http/1.1"), "{sent}");
        assert!(sent.contains("accept: application/json"), "{sent}");
    }

    #[test]
    fn a_404_is_a_response() {
        let (url, _server) = serve(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
        let response = blocking(&Request::get(&url)).unwrap();
        assert_eq!(response.status, 404);
        assert!(!response.ok());
    }

    #[test]
    fn a_failed_handshake_is_tls() {
        // A plain HTTP server at an https: address, answering the handshake with HTTP.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("https://{}", listener.local_addr().unwrap());
        std::thread::spawn(move || {
            let (mut stream, _) = listener.accept().unwrap();
            let _ = stream.write_all(b"HTTP/1.1 400 Bad Request\r\nContent-Length: 0\r\n\r\n");
        });
        let error = blocking(&Request::get(&url)).unwrap_err();
        assert!(matches!(error, HttpError::Tls { .. }), "{error:?}");
    }

    #[test]
    fn an_unknown_name_is_unreachable() {
        let error = blocking(&Request::get("http://twinui-http.invalid/")).unwrap_err();
        assert!(matches!(error, HttpError::Unreachable { .. }), "{error:?}");
    }

    #[test]
    fn nobody_listening_is_unreachable() {
        // A port that was free a moment ago.
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let error = blocking(&Request::get(&format!("http://127.0.0.1:{port}"))).unwrap_err();
        assert!(matches!(error, HttpError::Unreachable { .. }), "{error:?}");
    }
}
