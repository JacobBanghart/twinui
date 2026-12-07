# Spike: how a twinui app talks to an API

2026-11-03, branch `spike-network`. Prototype: `crates/twinui-http`, `examples/feed`.

## Problem

No twinui app has made a network call, and nothing decides how one should. The choice is
between an HTTP client compiled into the app's Rust library and the phone's own client reached
through a capability, or some mix. It decides binary size, which of the phone's network rules
apply, how tests work, and what the async runtime (twinui::task, being built alongside) has to
wrap.

## What was built

**`twinui-http`**, a capability crate with both clients behind one API:

```rust
twinui_http::get(url, |result| …);                         // Result<Response, HttpError>
twinui_http::send(Request::post(url, "application/json", body).header("Authorization", …), |result| …);
twinui_http::send_with(Backend::Rust, request, |result| …); // a specific client
```

- `Request { method, url, headers, body: Vec<u8>, timeout_ms }`; `Response { status, headers,
  body: Vec<u8> }` (a 404 is a response); `HttpError::{Unreachable, Timeout, Tls, NotPermitted,
  Other}`. Both clients map their failures onto these. The emulator found three mappings that
  were wrong at first.
- `HttpPlatform` is a UniFFI foreign trait, `send(request, answer: Arc<HttpAnswer>)`. The
  adapter calls `answer.respond(…)` or `answer.fail(…)` once, from any thread. Unlike the other
  capabilities' single global answer slot, each request carries its own answer object, so
  requests run concurrently. If an adapter drops a request without answering, the caller still
  gets an error.
- **The answer never runs before `send` returns.** A screen's action holds its state while it
  runs, and the answer usually calls `…Model::shared().update`, which panics if it re-enters.
  An adapter that fails synchronously (a bad URL, no adapter installed) would have hit that.
  The crate defers such answers to a thread. There is a test for it.
- Android adapter (`TwinHttp.kt`): HttpURLConnection on a 4-thread pool. It needs no
  dependency and honours the network security config. The manifest adds `INTERNET`, which
  **both** clients need: without it Android refuses even the Rust client's sockets (EACCES).
- iOS adapter (`TwinHttp.swift`): one URLSession, `dataTask` with a completion handler,
  `URLError` codes mapped. **Not compiled** (no Mac). I checked it by reading it against the
  Swift bindings `twinui generate ios` writes: labels, `Data` bodies, enum case names and
  `installHttpPlatform(platform:)` all match.
- Rust client (`rust` feature): **ureq 3** + rustls (ring) + webpki-roots + gzip, one global
  agent (keep-alive pool), one thread per request. The `platform-verifier` feature swaps the
  bundled roots for **rustls-platform-verifier**: Android's TrustManager through JNI, SecTrust
  on iOS. Its Kotlin half comes from its own Maven archive and is reached only through JNI. To
  support that, the CLI gained two small things any capability can use: `android-repositories`,
  and `android/proguard-rules.pro` shipped as consumer rules. Without the keep rule, R8 strips
  the verifier class in release builds.
- **Default client**: the app's choice if it made one (`set_backend`). Otherwise the platform's
  where an adapter is installed (on the phone, at startup), and the Rust client where none is
  (host tests, tools).

Why ureq rather than reqwest: there is no async runtime yet, and reqwest needs tokio (even
`reqwest::blocking` runs a tokio runtime on a hidden thread). It is also about twice the size
(measured below). ureq is blocking HTTP/1.1, which fits "a thread per request, answer by
callback". When twinui::task lands, `async fn fetch(request) -> Result<Response, HttpError>`
is a oneshot around `send`. The Rust client would then run `blocking` on the runtime's
blocking pool, or move to hyper if the runtime is tokio. The callback API doesn't change.

**`examples/feed`**: one screen with an address field (empty means
jsonplaceholder.typicode.com/posts), a "Platform client" toggle, Load, and "Measure 1 MB". Measure
fetches `/photos` (1,039,898 bytes of JSON) five times in a row and shows the first time and
the median of the rest. A JSON array of objects becomes rows of title and body; an object
becomes rows of key and value (try api.github.com/repos/rust-lang/rust). Features pick the
clients: `default = ["rust-client", "platform-verifier"]`; `["http"]` builds the platform
client alone; `[]` builds no HTTP at all.

Also fixed on the way: the CLI treated a capability that appears only in `[dev-dependencies]`
as part of the app. Feed's tests name twinui-http for its fake, so with the real dependency
switched off by a feature, the app got the Kotlin adapter without the Rust side.

## Measurements

### Release size (Android, arm64-v8a)

Method as in the production app port's size comparison: `twinui build android --release --abis arm64-v8a`
of examples/feed with each feature set. The `.so` is stored uncompressed in the APK, so the APK
grows by about its raw size; "gz" (gzip -9 of the `.so`) stands in for the download.

| examples/feed | libfeed.so | gz | dex | APK |
|---|---|---|---|---|
| no HTTP | 0.71 MB | 0.29 MB | 2.32 MB | 2.24 MB |
| platform client only | 0.89 MB (+0.18) | 0.36 MB (+0.08) | 2.38 MB (+0.06) | 2.43 MB (+0.20) |
| + Rust client, webpki-roots | 2.81 MB (**+1.92**) | 1.33 MB (**+0.97**) | 2.38 MB | 4.35 MB |
| + Rust client, platform verifier | 3.09 MB (**+2.20**) | 1.43 MB (**+1.07**) | 2.39 MB (+0.01) | 4.64 MB |

With a production app's size profile (`opt-level = "z"`, fat LTO, one codegen unit; `CARGO_PROFILE_RELEASE_*`):

| examples/feed, size profile | libfeed.so | gz | APK |
|---|---|---|---|
| no HTTP | 0.59 MB | 0.26 MB | 2.11 MB |
| platform client only | 0.71 MB (+0.13) | 0.32 MB (+0.05) | 2.25 MB |
| + Rust client, webpki-roots | 2.24 MB (**+1.53**) | 1.14 MB (**+0.83**) | 3.78 MB |

The other Rust clients, measured the same way but in isolation: a scratch cdylib whose one
`extern "C"` function does a GET, against the same function without a client. Default release
profile, arm64:

| client | +.so | +gz |
|---|---|---|
| ureq 3.5: rustls, ring, webpki-roots, gzip | 1.95 MB | 0.98 MB |
| the same without gzip | 1.88 MB | 0.94 MB |
| ureq: rustls, ring, platform verifier, gzip | 2.15 MB | 1.03 MB |
| reqwest 0.13 blocking: rustls on ring, http2, gzip | 3.85 MB | 1.69 MB |
| reqwest 0.13 defaults + blocking + gzip (aws-lc-rs, platform verifier, http2, system proxy) | 5.38 MB | 2.37 MB |

Where ureq's 1.95 MB goes, by symbol size (unstripped build): rustls 0.54 MB, ring 0.36 MB
(plus its tables in .rodata), ureq 0.20 MB, http 0.07 MB, webpki 0.06 MB, flate2 0.02 MB. The
rest is std grown to fit, and Mozilla's roots in .rodata. TLS is most of it, and no Rust
client avoids paying for it. The phone already ships a TLS stack (Conscrypt, Secure Transport)
that the platform client uses for free.

For scale, a production app port's whole arm64 download is 5.2 MB. The Rust client adds about 1 MB to it,
per ABI.

### Latency, and the cost of the UniFFI copy (Android emulator)

An Android 16 x86_64 emulator on a dev machine (KVM, so the CPU runs at near-native speed; not a
phone), release build, that machine's network to jsonplaceholder (Cloudflare). Each figure is the
spread over several runs of Measure (5 fetches each).

| 1,039,898-byte JSON body | first request, fresh process | later requests, median |
|---|---|---|
| Rust client, webpki-roots | 552–556 ms | 29–33 ms |
| Rust client, platform verifier | 1,207–1,245 ms | 29–33 ms (57 ms in one noisy run) |
| platform client (HttpURLConnection) | 570–573 ms | 38–41 ms (59 ms in one noisy run) |

- **Crossing UniFFI costs about 10 ms per MB.** The Kotlin adapter times `answer.respond(…)`:
  Kotlin writes the body into a RustBuffer, Rust reads it into a `Vec<u8>`, and the app's
  callback runs (trivial during Measure). Over 15 one-MB responses that took 8.7–14.0 ms in
  the release build (median 10.9 ms), and 7–18 ms (median 14.5 ms) in a debuggable build.
  That is most of the gap between the two clients' warm medians. For a JSON API (kilobytes) it
  is about 10 µs per KB, so it doesn't matter. For megabyte media it does, and those should go
  to a file instead: the platform downloads to a path and Rust gets the path, as twinui-photos
  already does. Swift's copy (`Data` into a RustBuffer) should be similar; it isn't measured.
- **The platform verifier costs about 650 ms on the first request** (1.2 s against 0.55 s with
  bundled roots or the platform client), and it is likely not only once per process. A second
  host after warm-up took 681–1,285 ms with the verifier against 573–953 ms without. The
  verifier asks Android's PKIXRevocationChecker for revocation. That checker can fetch OCSP or
  CRLs over the network, which would explain a per-handshake cost, but the network here was
  too noisy to tell init from per-handshake cost. Must be settled before the Rust client is
  shipped with the verifier.
- On the host (no emulator), the Rust client fetches the same megabyte in a 13 ms median.

### What the phone's rules do to each client (seen on the emulator)

| | Rust client | platform client |
|---|---|---|
| self-signed certificate (self-signed.badssl.com) | refused, `Tls` | refused, `Tls` |
| expired certificate (expired.badssl.com) | refused | refused |
| `http://` (cleartext), Android's default policy | **fetched**: the network security config doesn't apply to it | refused, `NotPermitted` |
| airplane mode | fails at once, `Unreachable` | fails at once, `Unreachable` |
| system proxy | not verified: `settings put global http_proxy` didn't take on this image (connectivity reported no proxy, and neither client changed) | |

## The options, point by point

| concern | does it matter for twinui apps | Rust client | platform client |
|---|---|---|---|
| **Binary size** | Yes. +1 MB download per ABI is a fifth of a production app's. | +1.5–2.2 MB raw, +0.8–1.1 MB download | +0.13–0.2 MB raw, +0.06 MB dex |
| **TLS roots** | Yes. Enterprise/MDM roots, roots added or removed by system updates, user CAs for debugging proxies. | webpki-roots: a snapshot frozen into each release, blind to the phone's store. The platform verifier fixes that for +0.29 MB, JNI setup, a Maven repo, an R8 rule, and the ~650 ms first request above. | the phone's own store, updated with the OS |
| **Cleartext / ATS** | Yes, for policy. Store review expects the platform's rules to hold. | bypasses both: http:// works whatever the manifest or Info.plist says | Android's network security config and iOS's ATS apply |
| **Certificate pinning** | Only if the owner wants it (question 1) | easy and exact (a custom rustls verifier), but all in code | declarative: `<pin-set>` in the network security config (HttpURLConnection and OkHttp), `NSPinnedDomains` in Info.plist (iOS 14+); OkHttp's CertificatePinner |
| **System proxy, VPN** | Some users (corporate Wi-Fi, Charles/mitmproxy while debugging) | ignores the system proxy (ureq reads only `*_PROXY` environment variables, which phones don't set). Per-app and full VPNs work at the IP level for both. iOS: Apple's networking guidance says BSD sockets don't bring up the cellular radio or VPN On Demand; unverified here (no Mac). | follows the proxy, PAC, VPN On Demand |
| **Captive portals** | Little: the OS detects them, not the app | a TLS failure or the portal's page | the same; iOS waits for connectivity if asked to |
| **Background transfers** | iOS only, and only for big uploads/downloads that must finish while suspended | impossible on iOS (the process is suspended) | iOS background URLSession. Android has no equivalent in either: the work runs in WorkManager or a foreground service, and either client works inside it. |
| **HTTP/2, HTTP/3** | Rarely for JSON APIs; it helps many parallel requests (image grids) | ureq: HTTP/1.1 only (reqwest: h2 for +1.9 MB more) | URLSession: h2 and h3. HttpURLConnection: HTTP/1.1. OkHttp: h2, dex cost not measured. Cronet: h3. |
| **Connection reuse** | Yes | one agent, keep-alive pool (warm requests above) | per-process pools in both |
| **Offline, reachability** | Yes, an error to show | fails fast; mapped to `Unreachable` | the same. Watching connectivity (ConnectivityManager, NWPathMonitor) is a separate capability either way. |
| **HTTP cache, cookies** | Some apps | none (http-cache crates exist) | URLCache and HTTPCookieStorage on iOS. HttpURLConnection has a cache and cookies only if the app installs them. |
| **Streaming bodies** | Large downloads, server-sent events | natural (read from the stream in Rust) | every chunk crosses UniFFI; needs a chunk callback or a file |
| **Host tests** | Yes | real requests to a localhost server: tests/model.rs `the_rust_client_fetches_for_real` | a fake `HttpPlatform`, like every capability's: `the_platform_client_fills_the_list`. The adapters themselves are tested only on a device. |
| **One behaviour everywhere** | Some: a shared core that also runs on a server or desktop | the same code on host, Android, iOS | two adapters to keep in step (error mapping, redirects, headers) |

## Recommendation

**Use the platform's client on the phone, by default, behind the backend-neutral API. Keep the
Rust client as an opt-in feature for code that runs off the phone and for the cases below.**
That is what the prototype now does: `backend()` is the platform's wherever an adapter is
installed, and the Rust client's on the host.

Why:

1. **Size.** The platform client costs about 0.2 MB; the Rust client about 1 MB of download per
   ABI. That is the largest single item twinui would add to an app, and most of it is a second
   TLS stack the phone already has.
2. **Policy and trust come free.** Cleartext rules, ATS, pins in config, the system proxy, MDM
   roots and VPN On Demand all hold without work. The Rust client bypasses each one silently;
   the cleartext row above shows it.
3. **The copy is cheap at API sizes.** About 10 ms per MB means about 10 µs for a typical JSON
   response. Large media goes to files instead.
4. **The Rust client's trust story isn't finished.** With webpki-roots it ignores the phone's
   trust store. With the platform verifier it pays about 650 ms on the first request, possibly
   on every handshake, and still needs JNI, a Maven repo and an R8 rule.
5. **Testing doesn't suffer.** A fake adapter covers app logic, and the same `send` uses the
   real Rust client in host tests and tools when the feature is on.

Use the Rust client (the `rust` feature, opted into per app or per call with `send_with`) when:

- a Rust core shared with a server, desktop or CLI wants identical behaviour everywhere;
- the app needs TLS control the platform makes awkward, such as client certificates or exact
  pinning in code;
- a body is streamed into Rust for processing, rather than ending up in a file or on screen.

## Certificate pinning (N1, built)

The owner decided pins are needed, as platform config for the platform client, and the Rust client
holds the same pins, so what a request can reach doesn't depend on the client.

**Config.** `[[http.pins]]` in twinui.toml, one entry per domain:

```toml
[[http.pins]]
domain = "jsonplaceholder.typicode.com"
include-subdomains = false     # the default
expires = 2027-06-01           # a TOML date, or "2027-06-01"
ca = ["mEflZT5…Q0c=", "hxqRlPT…3Gc=", "C5+lpZ7…r8M="]   # or leaf = […]
```

A pin is the base64 SHA-256 of a certificate's SubjectPublicKeyInfo, as
`openssl x509 -in cert.pem -pubkey -noout | openssl pkey -pubin -outform der | openssl dgst -sha256 -binary | base64`
prints it. `ca` pins a CA in the chain (an intermediate or the root), and `leaf` pins the server's
own key. An entry takes one or the other: iOS keeps them apart (`NSPinnedCAIdentities`,
`NSPinnedLeafIdentities`) and requires a match in each one given, while Android matches any
certificate in the chain. With both kinds in one entry, the same config would mean different
things on each platform.

**Checked when the CLI generates** (`crates/twinui-cli/src/pins.rs`, run by `generate android`
and `generate ios` before anything is built):

| Error | Why |
|---|---|
| a pin that isn't base64 of 32 bytes (hex, SHA-1, a typo) | the platforms would ignore it or reject the config |
| fewer than two different pins | no backup: when the key changes, every installed copy stops reaching the host |
| `domain` with a scheme, port, path or `*`, or the same domain twice | Android refuses a duplicate; `include-subdomains` replaces wildcards |
| both `ca` and `leaf`, or neither; an unknown key; an `expires` that isn't a date | |

| Warning | Why |
|---|---|
| no `expires` | pins are enforced until the app is updated; a phone that never updates breaks when the keys change |
| `expires` today or earlier | Android doesn't enforce expired pins; the iOS build leaves them out, as iOS has no expiry and would enforce them forever |

**What the CLI writes.**

- Android: `res/xml/twinui_network_security.xml`, one `<domain-config>` per entry, with
  `<pin-set expiration="…">` and `<pin digest="SHA-256">`, wired in the manifest as
  `android:networkSecurityConfig`. Cleartext and trust anchors are left to their defaults, but
  for the CRL hosts the `platform-verifier` feature needs, which come with that feature alone.
- iOS: a partial Info.plist (`App-Info.plist`, which used to be `Links-Info.plist` and still
  carries the URL schemes) with `NSAppTransportSecurity › NSPinnedDomains › <domain>`:
  `NSIncludesSubdomains`, and `NSPinnedCAIdentities` or `NSPinnedLeafIdentities` as a list of
  `SPKI-SHA256-BASE64`.
- No pins, no change: apps without `[[http.pins]]` generate exactly as before.

**One error kind.** `HttpError::Pinning { message }` is new beside `Tls`. It means the chain was
trusted, but none of its keys is pinned: either the server changed keys under a shipped app, or
someone is in the middle. twinui-http logs every pinning failure from either client at error
level (`twinui-http: <url>: certificate pinning failed with the <client> client: …`).

- The **platform client**: Android's NetworkSecurityTrustManager throws
  `CertificateException("Pin verification failed")` under the handshake's `SSLHandshakeException`.
  The adapter looks for it in the cause chain.
  On iOS, ATS refuses the connection. The adapter reports `.pinning` when the host is pinned and
  the server trust that the URLError carries (`NSURLErrorFailingURLPeerTrustErrorKey`) evaluates
  as trusted on its own. That is **unverified** (no Mac): Apple doesn't document which URLError
  code a pin failure gives, so every TLS code is checked this way.
- The **Rust client**: twinui-http now does TLS through its own ureq connector, a copy of ureq's
  rustls transport (~60 lines). That lets a verifier of its own wrap the usual one (Mozilla's
  roots, or the platform verifier). After the usual verifier accepts a chain, it builds the path
  to the trust anchor with webpki and hashes each key. The path runs leaf, intermediates, anchor,
  as Android checks it. Without a path to a Mozilla root (a private CA that only the platform
  verifier trusts), it hashes the certificates the server sent.
  - **Where the Rust client gets the pins:** from the platform config, read back at startup by
    the adapters. Kotlin parses the network security config (`getIdentifier` and `XmlPullParser`);
    Swift reads `NSPinnedDomains` from the bundle. Both hand the pins to
    `install_http_pins(Vec<PinSet>)`. So on each platform the Rust client holds exactly what the
    platform client does: Android's expiry, iOS's lack of one, iOS's CA/leaf split, and the most
    specific matching domain. Off the phone (tests, tools), call `install_http_pins` directly.
  - **The platform verifier on Android** applies the network security config's pins itself, but
    reports a mismatch only as "not trusted". The Rust verifier tells it apart: if the usual
    verifier refuses a chain that builds to a Mozilla root, and the chain has no pinned key, it's
    `Pinning`.
  - **Session resumption** skips certificate verification in rustls, so replacing the pins also
    rebuilds the TLS config and drops its session cache. Found by the live test: without this, a
    wrong pin set after a good request still connected. In an app the pins are set once, before
    any request.

**The network security config replaces a library's.** rustls-platform-verifier's AAR (on every
twinui-http app's classpath, whether or not the feature is on) declares its own
`android:networkSecurityConfig`. It allows cleartext to about 380 CRL hosts, because its
revocation check fetches CRLs over http with `SOFT_FAIL`. Two configs can't merge, so with pins
the app's manifest uses `tools:replace`. To keep revocation checks working, twinui-http carries
that domain list in `android/network-security.xml`, copied from the AAR (update it with the
verifier's version). The CLI appends any capability's `android/network-security.xml` to the
config it writes, and refuses a pinned domain that a capability already configures (Android
rejects duplicates). Without this, the verifier's CRL fetches would be refused and, being soft
fails, would silently pass.

**Proven on the Android emulator** (API 36, x86_64, debug build). The flow is
`examples/feed/flows/pins.yaml` (Maestro). Feed pins jsonplaceholder to GTS Root R4 (today's
anchor), with GTS Root R1 and ISRG Root X1 as backups. It also pins `pinning-test.badssl.com` to
two keys no certificate has.

| | platform client | Rust client (platform verifier) |
|---|---|---|
| jsonplaceholder, right pins | HTTP 200, the list fills | HTTP 200 |
| pinning-test.badssl.com, wrong pins | "Failed with the platform's client: certificate pinning: javax.net.ssl.SSLHandshakeException: Pin verification failed" | "Failed with the Rust client: certificate pinning: no key in pinning-test.badssl.com's certificate chain is one it's pinned to" |

Each failure also appears in logcat under the `twinui` tag. Startup logs
`twinui-http: pins for jsonplaceholder.typicode.com, pinning-test.badssl.com`, which shows the
adapter read the config back. The http.yaml flow still passes. Screenshots:
`docs/spikes/networking/pins-platform.png` and `pins-rust.png`.

- Host tests (twinui-http):
  - the verifier against a test CA and leaf whose pins openssl computed: a pinned key anywhere in
    the chain passes; a CA key pinned as a leaf fails; other hosts and expired pins aren't held to
    them; an untrusted chain stays `Tls`; an anchor's key hashes like its certificate's;
  - domain matching and expiry;
  - the CLI's checks and both outputs;
  - `a_real_host_with_right_and_wrong_pins` (ignored: it needs the internet), which passes with
    both the bundled roots and the platform verifier.
- Not built: pins in code, only config. Also no reporting of pin failures to a server. An app
  can do that from the `Pinning` error.

## Decided without building (N2–N5)

- **N2: no background uploads.** Requests run while the app runs. Nothing uses iOS's
  background URLSession, and the CLI doesn't forward `handleEventsForBackgroundURLSession`.
- **N3: phone builds only.** The Rust client stays opt-in for size and TLS control, not for running
  app cores on a server or desktop.
- **N4: HttpURLConnection stays the Android client**, until HTTP/2 or a response cache is needed.
  No OkHttp: its dex cost and CertificatePinner aren't needed, since the network security config
  pins for HttpURLConnection.
- **N5: no `[http] cleartext-hosts`** for now.

## Cost to productionize (platform default)

| work | estimate |
|---|---|
| Cancellation: a request handle, `cancel()` through to the adapter (`HttpURLConnection.disconnect`, `URLSessionTask.cancel`) | 1 day |
| Download to a file and upload from one, for media, with progress callbacks; avoids the copy | 2 days |
| `async fn fetch` on twinui::task, once it lands (a oneshot around `send`) | 0.5 day |
| Android: OkHttp instead of HttpURLConnection, if HTTP/2, a cache or CertificatePinner are wanted (measure its dex cost first) | 1 day |
| iOS: compile and run on the Mac; a background URLSession for big uploads needs the generated App to forward `handleEventsForBackgroundURLSession` (a CLI change) | 1 day, +2 for background |
| An emulator test of each adapter against a local server (`adb reverse`): headers, redirects, errors, 4xx bodies | 1 day |
| Cookies and cache policy (decide, then configure in both adapters) | 0.5 day |
| Swift: give the records twinui-specific names. Every crate's bindings share one Swift module, so an app's own `Request` or `Response` record would clash. | 0.5 day |
| Total for the platform-default path | **about 1.5 weeks** |
| Rust client: settle the verifier's first-request cost, add proxy support (read the system proxy from the adapter), a thread pool or runtime instead of a thread per request | +1 week if it's wanted |

## Open questions for the owner

All five were answered on 2026-11-03 (docs/decisions.md N1–N5; pinning built above).

1. **Pinning:** does any planned app need certificate pinning? If so, should pins be config
   (network security config / Info.plist: platform client) or code (Rust client)?
2. **Background transfers:** must uploads (photos, backups) finish while the app is suspended
   on iOS? That forces the platform client and a background URLSession for those requests.
3. **Shared core off the phone:** will app cores (like a ported app's shared Rust core) run on a server or desktop
   too? If so, ship the `rust` feature in those builds; the phone builds stay on the platform.
4. **OkHttp:** on Android, is HTTP/2 or a response cache worth OkHttp's dex (not yet measured),
   or is HttpURLConnection enough?
5. **Cleartext in development:** local dev servers over http:// need a network security
   config / ATS exception per app. Should twinui.toml grow `[http] cleartext-hosts = […]` for
   the generated manifest and Info.plist?

## Reproducing

```sh
mise exec -- cargo test -p twinui-http -p feed                      # host: fake platform, localhost server
mise exec -- cargo test -p feed --test model -- --ignored --nocapture # the real API, Rust client
mise exec -- cargo run -q -p twinui-cli -- run android --app examples/feed --abis x86_64
adb logcat -s twinui-http        # "respond: N bytes into Rust in X µs" per platform response
mise exec -- cargo test -p twinui-http --features platform-verifier -- --include-ignored   # pins, live too
mise exec maestro@cli-2.11.0 -- maestro --device emulator-<port> test -e OUT=target/feed examples/feed/flows/pins.yaml
```

Size rows: set `default = […]` in examples/feed/Cargo.toml, then
`twinui build android --release --abis arm64-v8a` and read `lib/arm64-v8a/libfeed.so` and
`classes*.dex` from the APK.
