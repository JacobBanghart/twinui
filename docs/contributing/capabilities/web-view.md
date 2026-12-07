# Web view: `twinui-web`

**Size:** S for part 1 (the in-app browser), M for part 2 (an embedded web view, after G4).
**Depends on:** part 2 needs G4 (views a capability ships). The JS bridge needs nothing more: it
uses the controller pattern ([../capabilities.md](../capabilities.md), "Capabilities that are
views").

## Goal

Two different things that both get called "a web view":

1. **Show a web page without leaving the app** (terms, a help article, a receipt): the system's
   in-app browser, with the user's cookies, autofill, Safe Browsing and a Done button. Most apps
   need only this, and it's small.
2. **Web content inside a screen** (a rich article, a third-party widget, an existing web feature
   the app hosts), optionally talking to the app's Rust through a small, origin-checked bridge.

Sign-in is neither: it goes through `twinui-auth`'s auth browser, never a web view (sign-in.md).

## Part 1: the in-app browser

```rust
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum WebError { Unavailable, NotWeb, Busy, Failed { message: String } }

/// Shows an https: page in the system's in-app browser; `answer` gets Ok once it's closed (iOS),
/// or once it's shown (Android, which doesn't report closing).
pub fn browse(url: &str, answer: impl FnOnce(Result<WebClosed, WebError>) + Send + 'static);

#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq)]
pub enum WebClosed { Closed, HandedOff }
```

- iOS: `SFSafariViewController(url:)`, presented from the top view controller;
  `safariViewControllerDidFinish` → `Closed`. https and http only (`NotWeb` for anything else,
  checked in Rust).
- Android: `CustomTabsIntent.Builder().build().launchUrl(activity, uri)` (`androidx.browser`),
  with the theme's `primary` as the toolbar colour where it's set. With no browser that supports
  Custom Tabs, `ACTION_VIEW` (the browser itself). → `HandedOff`. `<queries>` for
  `android.support.customtabs.action.CustomTabsService`.
- twinui-links' `open` hands a URL to the browser app; `browse` keeps the user in the app. Both
  stay: the reference page says which to use when.

## Part 2: an embedded web view

### In a screen

```rust
view {
    Column {
        Native("TwinWebView", web: "article", height: 480, label: "Article")
    }
}
```

`Native` arguments are string and number literals or the screen's values (`web:` names the view, `height:`, `label:`; a literal `true` isn't one of them); everything else
goes through the Rust API, keyed by the name. This is the controller pattern, which works with
today's `Native` once G4 lets a capability ship the view.

### Proposed Rust API

```rust
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct WebSettings {
    /// JavaScript on (default true: most pages need it).
    pub javascript: bool,
    /// Origins ("https://example.com") whose pages may use the bridge. Empty: no bridge.
    pub bridge_origins: Vec<String>,
    /// Hosts the view may navigate to; a link elsewhere goes to twinui-links' open (the browser).
    /// Empty: the first page's host only.
    pub allowed_hosts: Vec<String>,
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum WebContent {
    Url { url: String },
    /// HTML the app has, with the origin it runs as (for relative links and the bridge).
    Html { html: String, base_url: String },
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum WebEvent {
    Started { url: String },
    Finished { url: String, title: Option<String> },
    Failed { url: String, message: String },
    /// A page in `bridge_origins` posted `message` (a string; JSON by convention).
    Message { origin: String, message: String },
    /// A link the view didn't follow (outside allowed_hosts), handed to the browser.
    LeftForBrowser { url: String },
}

pub fn configure(web: &str, settings: WebSettings);
pub fn load(web: &str, content: WebContent);
pub fn reload(web: &str);
/// Back within the view's history; false at its start (the screen's `on_back` uses this).
pub fn go_back(web: &str) -> bool;
/// Sends `message` to the page, if it's in `bridge_origins` (else dropped and logged).
pub fn post_message(web: &str, message: &str);
/// Events for the view named `web`, on the UI thread.
pub fn on_event(web: &str, handler: impl Fn(WebEvent) + Send + Sync + 'static);

#[uniffi::export(with_foreign)]
pub trait WebPlatform: Send + Sync {
    fn browse(&self, id: u64, url: String);
    fn configure(&self, web: String, settings: WebSettings);
    fn load(&self, web: String, content: WebContent);
    fn reload(&self, web: String);
    fn go_back(&self, web: String) -> bool;
    fn post_message(&self, web: String, message: String);
}
// From the views: web_event(web, event), web_browsed(id, …).
```

In the page, the bridge is `window.twinui.postMessage(string)` and
`window.twinui.onmessage = (string) => …`, the same on both platforms. The adapters inject that
shim.

### Platform implementations

**Android: `android.webkit.WebView`** in an `AndroidView` composable (`TwinWebView`, `android-compose
= true`)
- `settings.javaScriptEnabled`; `allowFileAccess = false`, `allowContentAccess = false`; mixed
  content never (`MIXED_CONTENT_NEVER_ALLOW`); Safe Browsing on (the default).
- `WebViewClient.shouldOverrideUrlLoading` applies `allowed_hosts` and hands others to
  twinui-links. `onPageStarted`, `onPageFinished`, and `onReceivedError` for main-frame errors,
  become events.
- The bridge: **`WebViewCompat.addWebMessageListener(webView, "twinuiBridge", allowedOriginRules,
  listener)`** (androidx.webkit), which only pages from the listed origins can see, and which says
  which origin and frame sent each message. **Not `addJavascriptInterface`**, which exposes an
  object to every frame and origin. Messages to the page go back through the listener's
  `JavaScriptReplyProxy.postMessage`. Check `WebViewFeature.isFeatureSupported(WEB_MESSAGE_LISTENER)`;
  where it's unsupported (an old WebView), there's no bridge, and `configure` logs it.
- Back: the screen's `on_back` calls `go_back`. The view doesn't take the back gesture itself.
- **Rotation**: the activity is recreated, and a `WebView` built with it would be rebuilt and reload.
  The adapter keeps one `WebView` per name, created with a `MutableContextWrapper` whose base
  context is swapped to the new activity. Drop it when the screen leaves (`on_exit` calls a
  `release(web)`; add it to the API if the wrapper approach holds).

**iOS: `WKWebView`** in a `UIViewRepresentable` (`TwinWebView`). SwiftUI's own `WebView` is iOS 26
only, and twinui targets 17.
- `WKWebViewConfiguration` with `defaultWebpagePreferences.allowsContentJavaScript`.
- `WKNavigationDelegate.decidePolicyFor` applies `allowed_hosts`; `didStartProvisionalNavigation`,
  `didFinish` and `didFail…` become events.
- The bridge: `userContentController.add(handler, contentWorld: .page, name: "twinuiBridge")`, with
  a `WKUserScript` for the shim. Every message is checked in the handler:
  `message.frameInfo.isMainFrame` and `message.frameInfo.securityOrigin` against `bridge_origins`.
  Messages to the page go through `evaluateJavaScript(_:in:in:)` calling `window.twinui.onmessage`
  with a JSON-encoded string, never by splicing text into script.
- ATS applies: https only, unless the app's Info.plist says otherwise (it doesn't).

### Permissions, manifest, entitlements, store review

- Android: `INTERNET`; `<queries>` for Custom Tabs (part 1). No `QUERY_ALL_PACKAGES`.
- iOS: none.
- **App Store 4.2 (Minimum Functionality)**: an app that's mostly a web view gets rejected. The
  reference page says embedded web content is for parts of an app, not for wrapping a website.
- Pages can collect data. The app's privacy labels must cover what its pages do.

### Threading and lifecycle

- Every platform call posts to the main thread; WebViews live there on both.
- Events come from the main thread and reach the handler through `on_main`.
- Backgrounding: pages keep their state while the process lives. Process death loses the page
  and its history. On return, the screen's `on_enter` loads again.
- `configure` and `load` before the view exists (the screen's `on_enter` runs before it's
  composed) are kept per name and applied when the view appears. The controller pattern needs
  this, so test it.

### What differs, and how the API hides it

- The bridge's API is the same in the page on both platforms (the injected shim).
- Android's WebView updates with Chrome; iOS's is the OS's WebKit. Web features differ, which is
  the page author's concern. The reference page links each engine's notes.
- Part 1: iOS reports closing, Android doesn't (`HandedOff`, as twinui-links' `TextResult`).

## Test plan

- **Unit tests**: the controller (per-name settings and content kept until the view exists,
  `post_message` refused for an origin not listed, events routed to the right name's handler on the
  UI thread, `go_back` passes through); `browse` refuses non-http(s).
- **Example screen**: "Open in browser" (part 1); an embedded view of a local HTML page
  (`WebContent::Html` with base `https://example.invalid`, so no network) whose button posts
  "ping" and whose text shows what the app sent; the app replies "pong" (`id: web-status`).
- **Maestro flow** `web-view.yaml`: tap the page's button (Maestro reaches web content through
  accessibility); assert `web-status` reads `ping`; assert the page shows `pong`; tap an outside
  link and assert the browser opened (`LeftForBrowser`); rotate (Android: `- setOrientation`) and
  assert the page is still loaded without a second `Started`.
- **Part 1 flow**: open the browser, assert its toolbar, Done (iOS) / Back (Android), and assert
  the status.
- **Real device**: none needed.

## Acceptance criteria

- [ ] Part 1: `browse` opens SFSafariViewController / a Custom Tab; iOS reports `Closed`.
- [ ] Part 2 (after G4): a `Native("TwinWebView", web: …)` shows the content; events reach the app.
- [ ] The bridge works both ways for a listed origin and is absent for any other origin and for
      subframes (test with an iframe from another origin in the example's HTML).
- [ ] Links outside `allowed_hosts` go to the browser.
- [ ] No reload on rotation (Android).
- [ ] No `addJavascriptInterface`, no file access, no mixed content.
- [ ] Unit tests, example, flows, reference page, CHANGELOG per the definition of done.
