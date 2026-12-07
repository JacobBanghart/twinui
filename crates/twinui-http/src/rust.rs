//! The Rust client: ureq (blocking HTTP/1.1) with rustls and Mozilla's roots, one thread per
//! request. One agent for the process, so connections to a host are kept and reused.
//!
//! TLS is this module's own connector rather than ureq's, so that a verifier of ours can stand
//! around the usual one (Mozilla's roots, or with `platform-verifier` the phone's) and hold the
//! certificate chain to the app's pins (see [`crate::pins`]), as the platform's client does. A
//! pinned host, by name or address, is reached over TLS or not at all, and a request that starts
//! on https: never follows a redirect to http:.
//!
//! Where twinui::task plugs in: `send` spawns a thread; with a runtime it would run `blocking`
//! on the runtime's blocking pool (or a hyper/reqwest future), and the answer would complete a
//! oneshot instead of calling back.

use std::fmt;
use std::io::{ErrorKind, Read, Write};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Duration;

use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
use rustls::pki_types::{CertificateDer, ServerName, UnixTime};
use rustls::{CertificateError, ClientConfig, ClientConnection, DigitallySignedStruct, SignatureScheme, StreamOwned};
use ureq::RequestExt;
use ureq::unversioned::resolver::DefaultResolver;
use ureq::unversioned::transport::{
    Buffers, ConnectProxyConnector, ConnectionDetails, Connector, Either, LazyBuffers, NextTimeout, TcpConnector, Transport,
    TransportAdapter,
};

use crate::pins::{self, PinSet, Position};
use crate::{Answer, Header, HttpError, Request, Response};

/// Bigger bodies are refused rather than read into memory.
const MAX_BODY: u64 = 64 << 20;

static AGENT: LazyLock<ureq::Agent> = LazyLock::new(|| {
    let config = ureq::Agent::config_builder()
        // A 404 is a Response, as on the platform.
        .http_status_as_error(false)
        .user_agent(concat!("twinui-http/", env!("CARGO_PKG_VERSION")))
        .build();
    // ureq's own chain (an HTTP proxy's CONNECT, then TCP), between our two: nothing reaches a
    // socket for a request the pins refuse, and our TLS comes last.
    let connector = ().chain(NoCleartext).chain(ConnectProxyConnector::default()).chain(TcpConnector::default()).chain(Tls::default());
    ureq::Agent::with_parts(config, connector, DefaultResolver::default())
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
    // What starts on https: stays on it, wherever a redirect points: Android's client doesn't
    // follow one to http:, and iOS's App Transport Security refuses it.
    let secure = request.url.get(..6).is_some_and(|scheme| scheme.eq_ignore_ascii_case("https:"));
    let mut response = built.with_agent(&*AGENT).configure().timeout_global(timeout).https_only(secure).run().map_err(error)?;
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
        ureq::Error::Rustls(ref tls) if let Some(mismatch) = pin_mismatch(tls) => HttpError::Pinning { message: mismatch.to_string() },
        ureq::Error::Other(ref other) if other.is::<PinnedCleartext>() => HttpError::Pinning { message: other.to_string() },
        ureq::Error::RequireHttpsOnly(ref url) => HttpError::NotPermitted { message: format!("a redirect from https: to {url}") },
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
            // A certificate rustls (or the platform verifier, or the pins) refused comes as InvalidData.
            ErrorKind::InvalidData if let Some(mismatch) = io.get_ref().and_then(|inner| inner.downcast_ref::<rustls::Error>()).and_then(pin_mismatch) => {
                HttpError::Pinning { message: mismatch.to_string() }
            }
            ErrorKind::InvalidData if io.get_ref().is_some_and(|inner| inner.is::<rustls::Error>()) => {
                HttpError::Tls { message: io.to_string() }
            }
            _ => HttpError::Other { message: io.to_string() },
        },
        other => HttpError::Other { message: other.to_string() },
    }
}

// ── TLS, with the pins ──────────────────────────────────────────────────────────────────────

/// Refuses cleartext to a pinned host, a redirect's included: pins mean nothing without TLS, and
/// the platform's client wouldn't send it either. Pins go in at startup, before any request, so no
/// such connection is waiting in the agent's pool.
#[derive(Debug)]
struct NoCleartext;

/// Why a request to a pinned host never left.
#[derive(Debug)]
struct PinnedCleartext {
    host: String,
}

impl fmt::Display for PinnedCleartext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} is pinned, so http: to it is refused", self.host)
    }
}

impl std::error::Error for PinnedCleartext {}

impl<In: Transport> Connector<In> for NoCleartext {
    type Out = In;

    fn connect(&self, details: &ConnectionDetails, chained: Option<In>) -> Result<Option<In>, ureq::Error> {
        if !details.needs_tls()
            && let Some(host) = details.uri.host()
            && pins::for_host(host).is_some()
        {
            return Err(ureq::Error::Other(Box::new(PinnedCleartext { host: host.to_owned() })));
        }
        Ok(chained)
    }
}

/// Wraps the connection in TLS for https: URLs: rustls, with [`Pinning`] as its verifier.
#[derive(Default)]
struct Tls {
    /// Built on the first https: request (the platform verifier needs the adapter's setup), and
    /// again when the pins change: with them goes the session cache, as rustls doesn't verify a
    /// resumed session's certificate again.
    config: Mutex<Option<(u64, Arc<ClientConfig>)>>,
}

impl fmt::Debug for Tls {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("twinui_http::Tls").finish()
    }
}

impl Tls {
    fn config(&self) -> Result<Arc<ClientConfig>, ureq::Error> {
        let mut config = self.config.lock().unwrap_or_else(PoisonError::into_inner);
        let generation = pins::generation();
        if let Some((built_for, config)) = &*config
            && *built_for == generation
        {
            return Ok(config.clone());
        }
        let provider = Arc::new(rustls::crypto::ring::default_provider());
        #[cfg(all(feature = "platform-verifier", not(test)))]
        let inner: Arc<dyn ServerCertVerifier> = Arc::new(rustls_platform_verifier::Verifier::new(provider.clone())?);
        #[cfg(any(not(feature = "platform-verifier"), test))]
        let inner: Arc<dyn ServerCertVerifier> = {
            let roots = rustls::RootCertStore { roots: webpki_roots::TLS_SERVER_ROOTS.to_vec() };
            // The tests' local TLS server.
            #[cfg(test)]
            let roots = {
                let mut roots = roots;
                roots.add(CertificateDer::from(&include_bytes!("testdata/rogue-ca.der")[..]))?;
                roots
            };
            rustls::client::WebPkiServerVerifier::builder_with_provider(Arc::new(roots), provider.clone())
                .build()
                .map_err(|e| ureq::Error::Rustls(rustls::Error::General(e.to_string())))?
        };
        let verifier = Pinning { inner, algorithms: provider.signature_verification_algorithms };
        let built = ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(rustls::ALL_VERSIONS)?
            .dangerous()
            // Not dangerous: Pinning only adds a check to the usual verifier's.
            .with_custom_certificate_verifier(Arc::new(verifier))
            .with_no_client_auth();
        let built = Arc::new(built);
        *config = Some((generation, built.clone()));
        Ok(built)
    }
}

impl<In: Transport> Connector<In> for Tls {
    type Out = Either<In, TlsTransport>;

    fn connect(&self, details: &ConnectionDetails, chained: Option<In>) -> Result<Option<Self::Out>, ureq::Error> {
        let Some(transport) = chained else { return Ok(None) };
        if !details.needs_tls() || transport.is_tls() {
            return Ok(Some(Either::A(transport)));
        }
        let host = details.uri.host().ok_or(ureq::Error::Tls("an https: URL without a host"))?;
        let name = ServerName::try_from(host.trim_start_matches('[').trim_end_matches(']').to_owned())
            .map_err(|_| ureq::Error::Tls("not a host name or address"))?;
        let mut connection = ClientConnection::new(self.config()?, name)?;
        let mut socket = TransportAdapter::new(transport.boxed(), details.current_time.clone());
        socket.set_timeout(details.timeout);
        connection.complete_io(&mut socket)?;
        let buffers = LazyBuffers::new(details.config.input_buffer_size(), details.config.output_buffer_size());
        Ok(Some(Either::B(TlsTransport { buffers, stream: StreamOwned { conn: connection, sock: socket } })))
    }
}

/// A TLS connection, as ureq's own RustlsTransport.
struct TlsTransport {
    buffers: LazyBuffers,
    stream: StreamOwned<ClientConnection, TransportAdapter>,
}

impl fmt::Debug for TlsTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("twinui_http::TlsTransport").finish()
    }
}

impl Transport for TlsTransport {
    fn buffers(&mut self) -> &mut dyn Buffers {
        &mut self.buffers
    }

    fn transmit_output(&mut self, amount: usize, timeout: NextTimeout) -> Result<(), ureq::Error> {
        self.stream.get_mut().set_timeout(timeout);
        let output = &self.buffers.output()[..amount];
        self.stream.write_all(output)?;
        Ok(())
    }

    fn await_input(&mut self, timeout: NextTimeout) -> Result<bool, ureq::Error> {
        self.stream.get_mut().set_timeout(timeout);
        let input = self.buffers.input_append_buf();
        let amount = self.stream.read(input)?;
        self.buffers.input_appended(amount);
        Ok(amount > 0)
    }

    fn is_open(&mut self) -> bool {
        self.stream.get_mut().get_mut().is_open()
    }

    fn is_tls(&self) -> bool {
        true
    }
}

/// The usual verifier, then the pins: a chain it trusts must also hold a key the host is pinned
/// to (as Android's network security config checks a trusted chain's keys, leaf to anchor).
#[derive(Debug)]
struct Pinning {
    inner: Arc<dyn ServerCertVerifier>,
    algorithms: rustls::crypto::WebPkiSupportedAlgorithms,
}

/// Why a handshake failed the pins (inside rustls's error, so it can be told apart).
#[derive(Debug)]
struct PinMismatch {
    host: String,
}

impl fmt::Display for PinMismatch {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no key in {}'s certificate chain is one it's pinned to", self.host)
    }
}

impl std::error::Error for PinMismatch {}

fn pin_mismatch(error: &rustls::Error) -> Option<&PinMismatch> {
    match error {
        rustls::Error::InvalidCertificate(CertificateError::Other(other)) => other.0.downcast_ref::<PinMismatch>(),
        _ => None,
    }
}

impl Pinning {
    fn refuse(host: &str) -> rustls::Error {
        let mismatch = PinMismatch { host: host.into() };
        rustls::Error::InvalidCertificate(CertificateError::Other(rustls::OtherError(Arc::new(mismatch))))
    }

    /// The chain to the trust anchor, as a path to one of Mozilla's roots: each certificate's
    /// place and its key's SHA-256. None if there's no such path (a private or user-installed CA,
    /// which only the platform verifier trusts).
    fn path(&self, end_entity: &CertificateDer<'_>, intermediates: &[CertificateDer<'_>], now: UnixTime) -> Option<Vec<(Position, [u8; 32])>> {
        let leaf = webpki::EndEntityCert::try_from(end_entity).ok()?;
        let path = leaf
            .verify_for_usage(self.algorithms.all, webpki_roots::TLS_SERVER_ROOTS, intermediates, now, webpki::KeyUsage::server_auth(), None, None)
            .ok()?;
        let mut chain = vec![(Position::Leaf, sha256(path.end_entity().subject_public_key_info().as_ref()))];
        chain.extend(path.intermediate_certificates().map(|cert| (Position::Ca, sha256(cert.subject_public_key_info().as_ref()))));
        // A trust anchor keeps only the SEQUENCE's contents.
        chain.push((Position::Ca, sha256(&der_sequence(path.anchor().subject_public_key_info.as_ref()))));
        Some(chain)
    }

    /// The chain when there's no path to a Mozilla root (the platform verifier trusted a private
    /// or user-installed CA, and doesn't say how): the leaf, and each certificate the server sent
    /// that a signed path from the leaf reaches. A certificate merely stapled beside the chain
    /// proves nothing, as anyone can send a public CA's. A trust anchor the server didn't send
    /// can't be seen here, so a pin on one fails, closed.
    fn presented(&self, end_entity: &CertificateDer<'_>, intermediates: &[CertificateDer<'_>], now: UnixTime) -> Vec<(Position, [u8; 32])> {
        let Ok(leaf) = webpki::EndEntityCert::try_from(end_entity) else { return Vec::new() };
        let mut chain = vec![(Position::Leaf, sha256(leaf.subject_public_key_info().as_ref()))];
        for (at, cert) in intermediates.iter().enumerate() {
            let Ok(top) = webpki::anchor_from_trusted_cert(cert) else { continue };
            let below: Vec<CertificateDer<'_>> = intermediates.iter().enumerate().filter(|(i, _)| *i != at).map(|(_, c)| c.clone()).collect();
            let anchors = [top];
            if leaf.verify_for_usage(self.algorithms.all, &anchors, &below, now, webpki::KeyUsage::server_auth(), None, None).is_ok() {
                chain.push((Position::Ca, sha256(&der_sequence(anchors[0].subject_public_key_info.as_ref()))));
            }
        }
        chain
    }

    fn check(&self, set: &PinSet, host: &str, end_entity: &CertificateDer<'_>, intermediates: &[CertificateDer<'_>], now: UnixTime, trusted: bool) -> Result<(), ()> {
        let path = self.path(end_entity, intermediates, now);
        match (trusted, path) {
            (true, Some(chain)) => set.matches(&chain).then_some(()).ok_or(()),
            (true, None) => set.matches(&self.presented(end_entity, intermediates, now)).then_some(()).ok_or(()),
            // The usual verifier refused a chain Mozilla's roots trust. With the platform verifier
            // on Android that's the network security config's own pin check (it says only "not
            // trusted"): if the chain has no pinned key, that's why.
            (false, Some(chain)) if !set.matches(&chain) => {
                log::debug!("twinui-http: {host}: a publicly trusted chain refused, without a pinned key");
                Err(())
            }
            (false, _) => Ok(()),
        }
    }
}

impl ServerCertVerifier for Pinning {
    fn verify_server_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        server_name: &ServerName<'_>,
        ocsp_response: &[u8],
        now: UnixTime,
    ) -> Result<ServerCertVerified, rustls::Error> {
        let verdict = self.inner.verify_server_cert(end_entity, intermediates, server_name, ocsp_response, now);
        let host = server_name.to_str();
        let Some(set) = pins::for_host(&host) else { return verdict };
        match self.check(&set, &host, end_entity, intermediates, now, verdict.is_ok()) {
            Ok(()) => verdict,
            Err(()) => Err(Self::refuse(&host)),
        }
    }

    fn verify_tls12_signature(&self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }

    fn verify_tls13_signature(&self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }

    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    let digest = ring::digest::digest(&ring::digest::SHA256, bytes);
    digest.as_ref().try_into().expect("SHA-256 is 32 bytes")
}

/// `contents` as a DER SEQUENCE.
fn der_sequence(contents: &[u8]) -> Vec<u8> {
    let length = contents.len();
    let mut out = vec![0x30];
    match length {
        0..0x80 => out.push(length as u8),
        0x80..0x100 => out.extend([0x81, length as u8]),
        _ => out.extend([0x82, (length >> 8) as u8, length as u8]),
    }
    out.extend_from_slice(contents);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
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
        // Pins are global, and another test pins 127.0.0.1.
        let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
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
        let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let (url, _server) = serve(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\n\r\n");
        let response = blocking(&Request::get(&url)).unwrap();
        assert_eq!(response.status, 404);
        assert!(!response.ok());
    }

    #[test]
    fn a_failed_handshake_is_tls() {
        let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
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
        let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let error = blocking(&Request::get("http://twinui-http.invalid/")).unwrap_err();
        assert!(matches!(error, HttpError::Unreachable { .. }), "{error:?}");
    }

    #[test]
    fn nobody_listening_is_unreachable() {
        let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        // A port that was free a moment ago.
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        let error = blocking(&Request::get(&format!("http://127.0.0.1:{port}"))).unwrap_err();
        assert!(matches!(error, HttpError::Unreachable { .. }), "{error:?}");
    }

    mod pins {
        //! The pins as the Rust client holds a handshake to them: the usual verifier stands in
        //! (trusting or not), and the chain is a test CA and its leaf, with their keys' pins as
        //! `openssl … | openssl dgst -sha256 -binary | base64` prints them.

        use super::super::*;
        use crate::pins::{PinScope, PinSet, install_http_pins};
        use std::net::TcpListener;
        use std::sync::PoisonError;

        const CA: &[u8] = include_bytes!("testdata/ca.der");
        const LEAF: &[u8] = include_bytes!("testdata/leaf.der");
        /// Another CA and a leaf it issued for pinned.test, localhost and 127.0.0.1, with its key.
        const ROGUE_CA: &[u8] = include_bytes!("testdata/rogue-ca.der");
        const ROGUE_LEAF: &[u8] = include_bytes!("testdata/rogue-leaf.der");
        const ROGUE_LEAF_KEY: &[u8] = include_bytes!("testdata/rogue-leaf-key.der");
        const ROGUE_CA_PIN: &str = "GKKDpToTcQLryzaGJvPaTFoPp02b7rllvSHOM/ypU6w=";
        const ROGUE_LEAF_PIN: &str = "fl3g66puXqyuyJw6Xq9HJUQ0T8o7MNrAXcIQ/fVFaCE=";
        const CA_PIN: &str = "c8N+ZBjA1mwrJ8ZcuLxCQV/sSZYVu1L8XXM5n1E3CRc=";
        const LEAF_PIN: &str = "LLbTY5gQYpqSoYxrGzNkQB0a7HSTRhv40KJ2M/V+yXg=";
        const WRONG: [&str; 2] = ["A6vO/4y6Y6wKGeErpdSN6BWxiTqFrQOkLHv9NfklLDM=", "HVCDlMydl6PTGjP/TAjUIgmVqPODZBjPLiVkI4M85pc="];

        /// The usual verifier, with a fixed verdict.
        #[derive(Debug)]
        struct Says(bool);

        impl ServerCertVerifier for Says {
            fn verify_server_cert(&self, _: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: &ServerName<'_>, _: &[u8], _: UnixTime) -> Result<ServerCertVerified, rustls::Error> {
                if self.0 { Ok(ServerCertVerified::assertion()) } else { Err(rustls::Error::InvalidCertificate(CertificateError::UnknownIssuer)) }
            }
            fn verify_tls12_signature(&self, _: &[u8], _: &CertificateDer<'_>, _: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
                unreachable!()
            }
            fn verify_tls13_signature(&self, _: &[u8], _: &CertificateDer<'_>, _: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, rustls::Error> {
                unreachable!()
            }
            fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
                Vec::new()
            }
        }

        fn pin(pins: &[&str], scope: PinScope, expires: &str) {
            let pins = pins.iter().map(|p| p.to_string()).collect();
            install_http_pins(vec![PinSet { domain: "pinned.test".into(), include_subdomains: false, pins, scope, expires: expires.into() }]);
        }

        fn handshake(trusted: bool, host: &str) -> Result<ServerCertVerified, rustls::Error> {
            let verifier = Pinning { inner: Arc::new(Says(trusted)), algorithms: rustls::crypto::ring::default_provider().signature_verification_algorithms };
            let name = ServerName::try_from(host.to_owned()).unwrap();
            verifier.verify_server_cert(&CertificateDer::from(LEAF), &[CertificateDer::from(CA)], &name, &[], UnixTime::now())
        }

        #[test]
        fn a_pinned_key_anywhere_in_the_chain_passes() {
            let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
            pin(&[WRONG[0], CA_PIN], PinScope::Chain, "");
            assert!(handshake(true, "pinned.test").is_ok());
            pin(&[LEAF_PIN, WRONG[0]], PinScope::Chain, "");
            assert!(handshake(true, "pinned.test").is_ok());
            pin(&[CA_PIN, WRONG[0]], PinScope::Ca, "");
            assert!(handshake(true, "pinned.test").is_ok());
            install_http_pins(Vec::new());
        }

        #[test]
        fn a_chain_without_a_pinned_key_is_a_pinning_error() {
            let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
            pin(&WRONG, PinScope::Chain, "");
            let refused = handshake(true, "pinned.test").unwrap_err();
            assert!(pin_mismatch(&refused).is_some(), "{refused:?}");
            // As it reaches the request: rustls's error inside the handshake's io::Error.
            let error = error(ureq::Error::Io(std::io::Error::new(ErrorKind::InvalidData, refused)));
            assert_eq!(error, HttpError::Pinning { message: "no key in pinned.test's certificate chain is one it's pinned to".into() });
            // A CA's key pinned as the leaf's doesn't count.
            pin(&[CA_PIN, WRONG[0]], PinScope::Leaf, "");
            assert!(handshake(true, "pinned.test").is_err());
            install_http_pins(Vec::new());
        }

        #[test]
        fn other_hosts_and_expired_pins_are_not_held_to_them() {
            let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
            pin(&WRONG, PinScope::Chain, "");
            assert!(handshake(true, "other.test").is_ok());
            pin(&WRONG, PinScope::Chain, "2020-01-01");
            assert!(handshake(true, "pinned.test").is_ok());
            install_http_pins(Vec::new());
        }

        #[test]
        fn an_untrusted_chain_stays_a_tls_error() {
            let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
            // Pinned or not: the test CA isn't one of Mozilla's, so this isn't the platform's pin check.
            for pins in [[CA_PIN, WRONG[0]], WRONG] {
                pin(&pins, PinScope::Chain, "");
                let refused = handshake(false, "pinned.test").unwrap_err();
                assert_eq!(refused, rustls::Error::InvalidCertificate(CertificateError::UnknownIssuer));
                let error = error(ureq::Error::Io(std::io::Error::new(ErrorKind::InvalidData, refused)));
                assert!(matches!(error, HttpError::Tls { .. }), "{error:?}");
            }
            install_http_pins(Vec::new());
        }

        /// A CA the phone trusts (installed by MDM, say; the usual verifier stands for the
        /// platform's) issues a certificate for the pinned host, and the server staples the real
        /// pinned CA beside it. That CA signed nothing in the chain, so it isn't in it.
        #[test]
        fn a_pinned_ca_stapled_beside_the_chain_doesnt_count() {
            let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
            let verifier = Pinning { inner: Arc::new(Says(true)), algorithms: rustls::crypto::ring::default_provider().signature_verification_algorithms };
            let name = ServerName::try_from("pinned.test").unwrap();
            let shake = |intermediates: &[CertificateDer<'_>]| verifier.verify_server_cert(&CertificateDer::from(ROGUE_LEAF), intermediates, &name, &[], UnixTime::now());

            pin(&[CA_PIN, WRONG[0]], PinScope::Chain, "");
            let stapled = shake(&[CertificateDer::from(CA), CertificateDer::from(ROGUE_CA)]).unwrap_err();
            assert!(pin_mismatch(&stapled).is_some(), "{stapled:?}");
            // Alone, too, and whichever way round.
            assert!(shake(&[CertificateDer::from(CA)]).is_err());
            assert!(shake(&[CertificateDer::from(ROGUE_CA), CertificateDer::from(CA)]).is_err());

            // The rogue CA's own key is in the chain, the leaf's too.
            pin(&[ROGUE_CA_PIN, WRONG[0]], PinScope::Ca, "");
            assert!(shake(&[CertificateDer::from(CA), CertificateDer::from(ROGUE_CA)]).is_ok());
            pin(&[ROGUE_LEAF_PIN, WRONG[0]], PinScope::Leaf, "");
            assert!(shake(&[CertificateDer::from(CA)]).is_ok());
            install_http_pins(Vec::new());
        }

        #[test]
        fn a_pinned_address_is_held_to_its_pins() {
            let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
            let set = |pins: &[&str]| PinSet { domain: "10.1.2.3".into(), include_subdomains: false, pins: pins.iter().map(|p| p.to_string()).collect(), scope: PinScope::Chain, expires: String::new() };
            install_http_pins(vec![set(&WRONG)]);
            let refused = handshake(true, "10.1.2.3").unwrap_err();
            assert!(pin_mismatch(&refused).is_some(), "{refused:?}");
            assert!(handshake(true, "10.1.2.4").is_ok(), "another address isn't pinned");
            install_http_pins(vec![set(&[CA_PIN, WRONG[0]])]);
            assert!(handshake(true, "10.1.2.3").is_ok());
            install_http_pins(Vec::new());
        }

        /// A bearer token in cleartext is what pinning was there to prevent.
        #[test]
        fn http_to_a_pinned_host_never_leaves() {
            let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let port = listener.local_addr().unwrap().port();
            listener.set_nonblocking(true).unwrap();
            install_http_pins(vec![PinSet { domain: "127.0.0.1".into(), include_subdomains: false, pins: WRONG.map(String::from).to_vec(), scope: PinScope::Chain, expires: String::new() }]);
            let mut request = Request::get(&format!("http://127.0.0.1:{port}/")).header("Authorization", "Bearer secret");
            request.timeout_ms = 3000;
            let result = blocking(&request);
            install_http_pins(Vec::new());
            assert!(listener.accept().is_err(), "nothing connected");
            assert!(matches!(&result, Err(HttpError::Pinning { message }) if message.contains("127.0.0.1")), "{result:?}");
        }

        /// A server the test's own CA vouches for, on localhost: answers one request with `reply`.
        fn serve_tls(reply: String) -> String {
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let url = format!("https://127.0.0.1:{}", listener.local_addr().unwrap().port());
            let chain = vec![CertificateDer::from(ROGUE_LEAF), CertificateDer::from(ROGUE_CA)];
            let key = rustls::pki_types::PrivateKeyDer::Pkcs8(ROGUE_LEAF_KEY.into());
            let config = rustls::ServerConfig::builder_with_provider(Arc::new(rustls::crypto::ring::default_provider()))
                .with_safe_default_protocol_versions()
                .unwrap()
                .with_no_client_auth()
                .with_single_cert(chain, key)
                .unwrap();
            std::thread::spawn(move || {
                let (socket, _) = listener.accept().unwrap();
                let connection = rustls::ServerConnection::new(Arc::new(config)).unwrap();
                let mut stream = StreamOwned::new(connection, socket);
                let mut seen = Vec::new();
                let mut buf = [0; 4096];
                while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
                    let Ok(n) = stream.read(&mut buf) else { return };
                    seen.extend_from_slice(&buf[..n]);
                }
                let _ = stream.write_all(reply.as_bytes());
                let _ = stream.flush();
            });
            url
        }

        /// Android's client doesn't follow https: to http: and iOS's App Transport Security
        /// refuses it, whatever the host, so the Rust client doesn't either.
        #[test]
        fn a_redirect_never_goes_from_https_to_http() {
            let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
            let listener = TcpListener::bind("127.0.0.1:0").unwrap();
            let cleartext = format!("http://127.0.0.1:{}/stolen", listener.local_addr().unwrap().port());
            listener.set_nonblocking(true).unwrap();
            let url = serve_tls(format!("HTTP/1.1 302 Found\r\nLocation: {cleartext}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"));
            let mut request = Request::get(&url);
            request.timeout_ms = 3000;
            let result = blocking(&request);
            assert!(listener.accept().is_err(), "nothing connected");
            assert!(matches!(&result, Err(HttpError::NotPermitted { .. })), "{result:?}");
        }

        /// The test's server really does shake hands: what the test above refused was the redirect.
        #[test]
        fn the_test_server_answers() {
            let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
            let url = serve_tls("HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok".into());
            assert_eq!(blocking(&Request::get(&url)).unwrap().body, b"ok");
        }

        #[test]
        fn a_trust_anchors_key_hashes_as_its_certificates() {
            // A trust anchor keeps its key without the SEQUENCE around it.
            let ca = CertificateDer::from(CA);
            let anchor = webpki::anchor_from_trusted_cert(&ca).unwrap();
            assert_eq!(crate::pins::base64(&sha256(&der_sequence(anchor.subject_public_key_info.as_ref()))), CA_PIN);
            let long = vec![0; 300];
            assert_eq!(der_sequence(&long)[..4], [0x30, 0x82, 0x01, 0x2c]);
        }

        /// The real thing: jsonplaceholder (Google Trust Services, through Cloudflare) with its
        /// roots pinned, then with wrong pins. Needs the internet.
        #[test]
        #[ignore]
        fn a_real_host_with_right_and_wrong_pins() {
            let _serial = crate::tests::SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
            let host = "jsonplaceholder.typicode.com";
            let set = |pins: &[&str]| PinSet { domain: host.into(), include_subdomains: false, pins: pins.iter().map(|p| p.to_string()).collect(), scope: PinScope::Ca, expires: String::new() };
            // GTS Root R4, GTS Root R1, ISRG Root X1.
            install_http_pins(vec![set(&["mEflZT5enoR1FuXLgYYGqnVEoZvmf9c2bVBpiOjYQ0c=", "hxqRlPTu1bMS/0DITB1SSu0vd4u/8l8TjPgfaAp63Gc=", "C5+lpZ7tcVwmwQIMcRtPbsQtWLABXhQzejna0wHFr8M="])]);
            let url = format!("https://{host}/posts/1");
            // Not kept in the pool, so the next request shakes hands again.
            let once = || Request::get(&url).header("Connection", "close");
            assert_eq!(blocking(&once()).unwrap().status, 200);
            install_http_pins(vec![set(&WRONG)]);
            let error = blocking(&once()).unwrap_err();
            assert!(matches!(error, HttpError::Pinning { .. }), "{error:?}");
            install_http_pins(Vec::new());
        }
    }
}
