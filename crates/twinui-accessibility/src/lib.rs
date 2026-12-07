//! An accessibility service from Rust: the windows on screen, a copy of an app's node tree,
//! actions on its nodes, gestures, global actions (Back) and the accessibility button. Android
//! only: iOS has no API that reads or drives another app, so there every call answers
//! [`A11yError::Unavailable`] (or false, or an empty list).
//!
//! ```ignore
//! // twinui.toml
//! // [accessibility]
//! // packages = "com.example.chat,com.example.mail"   # the apps it may read, and nothing else
//! // dynamic = false   # optional; true lets set_readable choose any apps at run time
//! // description = "Reads the chat on screen aloud and types your replies."
//! // accessibility-tool = false
//!
//! use twinui_accessibility::{A11yAction, top_tree};
//!
//! // On a worker thread (a tree is a binder round trip per node batch: tens of ms).
//! let tree = top_tree()?;
//! if let Some(input) = tree.nodes.iter().find(|n| n.editable && n.shown) {
//!     twinui_accessibility::perform(tree.id, input.index, A11yAction::SetText { text: "hi".into() })?;
//! }
//! ```
//!
//! **Turning it on.** The user enables the service in Settings › Accessibility
//! ([`open_settings`]); Android shows its own warning there. Until then [`enabled`] is false and
//! every read answers [`A11yError::NotEnabled`]. Sideloaded apps on Android 13+ must first be
//! allowed "restricted settings" in the app's info page.
//!
//! **What it reads.** Only windows whose app is readable, and the app's own. By default that is
//! `packages` (twinui.toml), narrowed at run time with [`set_readable`]. With `dynamic = true` the
//! app chooses the set at run time instead: [`set_readable`] replaces it (any apps, say a list the
//! user keeps in the app's settings), `packages` is only the set before the first call, and the
//! service's XML has no package filter. A password field's text is never copied. The window list
//! ([`windows`]) names every window's app, so the app can tell what's in front.
//!
//! **Lifecycle.** The service is bound by the system while it's on, so it starts the app's
//! process and keeps it running; [`on_connected`] says when it comes and goes. Trees and their
//! node handles live in memory (the last few reads) and die with the process.

use std::collections::BTreeMap;
use std::sync::mpsc;
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::Duration;

uniffi::setup_scaffolding!();

/// A rectangle in screen pixels.
#[derive(uniffi::Record, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct A11yBounds {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

impl A11yBounds {
    pub fn width(&self) -> i32 {
        self.right - self.left
    }
    pub fn height(&self) -> i32 {
        self.bottom - self.top
    }
    pub fn center_x(&self) -> f32 {
        (self.left + self.right) as f32 / 2.0
    }
    pub fn center_y(&self) -> f32 {
        (self.top + self.bottom) as f32 / 2.0
    }
    pub fn is_empty(&self) -> bool {
        self.width() <= 0 || self.height() <= 0
    }
    /// Whether the two share any area.
    pub fn intersects(&self, other: &A11yBounds) -> bool {
        !self.is_empty() && !other.is_empty() && self.left < other.right && other.left < self.right && self.top < other.bottom && other.top < self.bottom
    }
}

/// What a window is (Android's `AccessibilityWindowInfo` types).
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum A11yWindowKind {
    /// An app's activity or dialog.
    Application,
    /// The keyboard.
    InputMethod,
    /// The status bar, the navigation bar, the notification shade, a voice session.
    System,
    AccessibilityOverlay,
    SplitScreenDivider,
    Magnification,
    Other,
}

/// A window on screen, topmost first in [`windows`].
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct A11yWindow {
    pub id: i32,
    pub kind: A11yWindowKind,
    /// Higher is nearer the user.
    pub layer: i32,
    /// The app whose views are in it, when Android says.
    pub package_name: Option<String>,
    pub title: Option<String>,
    pub bounds: A11yBounds,
    pub focused: bool,
    pub active: bool,
    /// One of this app's own windows (a voice card, a dialog).
    pub own: bool,
    /// Whether [`tree`] may copy it: its app is readable ([`readable_packages`]) or it's own.
    pub readable: bool,
}

/// One node of a [`A11yTree`]: a view or a Compose element, as the accessibility API sees it.
#[derive(uniffi::Record, Clone, Debug, Default, PartialEq)]
pub struct A11yNode {
    /// Its place in [`A11yTree::nodes`] (depth first, the root at 0), and its handle for
    /// [`perform`] and [`refresh`].
    pub index: u32,
    pub parent: Option<u32>,
    pub depth: u32,
    /// Which platform node this is, the same in every read while the node lives: Android's
    /// window id and source node id (the node's `hashCode`, which is built from them). Find a
    /// node again in a newer tree by this; `index` is only its place in one copy. Rarely, two
    /// nodes of one window share it (it's a hash).
    pub source: u64,
    /// Never a password field's: that's always None.
    pub text: Option<String>,
    pub hint: Option<String>,
    /// Its content description: an icon button's label.
    pub description: Option<String>,
    /// Its resource id (`com.example:id/send`), when the app reports one.
    pub view_id: Option<String>,
    /// `android.widget.EditText`, …
    pub class_name: Option<String>,
    pub bounds: A11yBounds,
    /// Clickable itself, or offers the click action.
    pub clickable: bool,
    pub long_clickable: bool,
    pub editable: bool,
    pub password: bool,
    pub scrollable: bool,
    pub enabled: bool,
    pub focused: bool,
    pub selected: bool,
    pub checked: bool,
    /// The box shows its hint, not text (some apps report the hint as the text).
    pub showing_hint: bool,
    /// Android's "visible to user": on screen and not covered by another window.
    pub visible: bool,
    /// Visible, or covered only by this app's own windows. A voice card over the bottom of a
    /// chat covers the message box, which Android then counts as not visible; this counts it.
    pub shown: bool,
}

/// A copy of one window's nodes at one moment. Copies don't change: read again for a newer one.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct A11yTree {
    /// The handle [`perform`] and [`refresh`] take, with a node's index. The adapter keeps the
    /// last few trees' nodes; an older one's actions answer [`A11yError::Gone`].
    pub id: u64,
    pub window_id: i32,
    pub package_name: String,
    pub nodes: Vec<A11yNode>,
    /// This app's own windows at the time of the copy, for [`A11yNode::shown`].
    pub own_windows: Vec<A11yBounds>,
    /// It stopped at the depth or node limit (40 deep, 5,000 nodes).
    pub truncated: bool,
}

impl A11yTree {
    pub fn node(&self, index: u32) -> Option<&A11yNode> {
        self.nodes.get(index as usize)
    }

    pub fn children(&self, index: u32) -> impl Iterator<Item = &A11yNode> {
        self.nodes.iter().filter(move |n| n.parent == Some(index))
    }

    /// The node and everything under it (depth first, so its descendants follow it).
    pub fn subtree(&self, index: u32) -> &[A11yNode] {
        let start = index as usize;
        let Some(root) = self.nodes.get(start) else { return &[] };
        let end = self.nodes[start + 1..].iter().position(|n| n.depth <= root.depth).map_or(self.nodes.len(), |p| start + 1 + p);
        &self.nodes[start..end]
    }

    /// The scrollable node with the largest area: usually the list the screen is about.
    pub fn largest_scrollable(&self) -> Option<&A11yNode> {
        self.nodes.iter().filter(|n| n.scrollable).max_by_key(|n| n.bounds.width() as i64 * n.bounds.height() as i64)
    }

    /// The first node with this resource id (with or without the `package:id/` prefix).
    pub fn by_view_id(&self, id: &str) -> Option<&A11yNode> {
        self.nodes.iter().find(|n| n.view_id.as_deref().is_some_and(|v| v == id || v.rsplit_once(":id/").is_some_and(|(_, short)| short == id)))
    }

    /// The node itself if it can be clicked, else its nearest clickable ancestor (6 up at most).
    pub fn pressable(&self, index: u32) -> Option<&A11yNode> {
        let mut node = self.node(index);
        for _ in 0..7 {
            let n = node?;
            if n.clickable && n.enabled {
                return Some(n);
            }
            node = n.parent.and_then(|p| self.node(p));
        }
        None
    }

    /// Recomputes [`A11yNode::shown`] from `visible` and [`A11yTree::own_windows`].
    fn mark_shown(&mut self) {
        for node in &mut self.nodes {
            node.shown = shown(node, &self.own_windows);
            if node.password {
                node.text = None;
            }
        }
    }
}

/// Visible, or hidden only by one of this app's own windows.
pub fn shown(node: &A11yNode, own_windows: &[A11yBounds]) -> bool {
    node.visible || (!node.bounds.is_empty() && own_windows.iter().any(|w| w.intersects(&node.bounds)))
}

/// What [`perform`] does to a node.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum A11yAction {
    Click,
    LongClick,
    /// Replaces the box's text (empty clears it).
    SetText { text: String },
    /// The node's own scroll: most apps jump a page, some ignore it. [`scroll_drag`] moves less.
    ScrollForward,
    ScrollBackward,
    /// Input focus.
    Focus,
}

/// Android's global actions.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum A11yGlobalAction {
    Back,
    Home,
    Recents,
    Notifications,
    QuickSettings,
}

/// A touch the service performs, in screen pixels. Android cancels one in progress when another
/// starts, and when the user touches the screen.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum A11yGesture {
    /// A press at one point; long enough (≥ 500 ms) and it's a long press.
    Tap { x: f32, y: f32, duration_ms: u32 },
    /// A drag from one point to another over `duration_ms`, then a hold of `hold_ms` at the end
    /// with the finger still down, which stops a fling: the list stays where the drag left it.
    Drag { from_x: f32, from_y: f32, to_x: f32, to_y: f32, duration_ms: u32, hold_ms: u32 },
}

/// The screen and the lock, which need no service.
#[derive(uniffi::Record, Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct A11yDeviceState {
    /// The screen is on (Android's "interactive").
    pub screen_on: bool,
    /// The keyguard is showing. With no lock set it never shows, so an app that must not act
    /// on a locked phone checks `screen_on` too.
    pub locked: bool,
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq)]
pub enum A11yError {
    /// No accessibility service on this platform (iOS), or none installed.
    Unavailable,
    /// The user hasn't turned the service on, or Android unbound it.
    NotEnabled,
    /// That window's app isn't readable (twinui.toml `packages` and `dynamic`, [`set_readable`]).
    NotReadable { package_name: String },
    /// The window, the tree or the node is gone: read again.
    Gone,
    /// Android or the app refused: the action isn't offered, or the gesture was cancelled.
    Refused,
    /// The window is marked secure (FLAG_SECURE: a banking app, a password screen), so Android
    /// won't let a screenshot capture it. Only preinstalled tools may.
    SecureWindow,
    Failed { message: String },
}

impl std::fmt::Display for A11yError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            A11yError::Unavailable => f.write_str("no accessibility service on this platform"),
            A11yError::NotEnabled => f.write_str("the accessibility service is off"),
            A11yError::NotReadable { package_name } => write!(f, "{package_name} isn't readable"),
            A11yError::Gone => f.write_str("the window or node is gone"),
            A11yError::Refused => f.write_str("refused"),
            A11yError::SecureWindow => f.write_str("the window is secure, so it can't be captured"),
            A11yError::Failed { message } => write!(f, "failed: {message}"),
        }
    }
}

impl std::error::Error for A11yError {}

/// A read's outcome, from the adapter (which never throws across UniFFI).
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum A11yRead {
    Tree { tree: A11yTree },
    Node { node: A11yNode },
    Error { error: A11yError },
}

/// The native side: twinui-accessibility's Kotlin implements it and installs it at startup.
/// Each method returns at once except `tree` and `refresh`, which read the screen.
#[uniffi::export(with_foreign)]
pub trait AccessibilityPlatform: Send + Sync {
    /// The service is bound.
    fn connected(&self) -> bool;
    fn open_settings(&self) -> bool;
    /// twinui.toml's `packages`.
    fn declared_packages(&self) -> Vec<String>;
    /// twinui.toml's `dynamic`: [`set_readable`] may go past the declared packages.
    fn dynamic(&self) -> bool;
    /// The packages readable now (the declared ones narrowed, or with `dynamic` any); the adapter
    /// also listens to events only from these and the app itself.
    fn set_readable(&self, packages: Vec<String>);
    /// Topmost first; empty when not connected.
    fn windows(&self) -> Vec<A11yWindow>;
    fn tree(&self, window_id: i32) -> A11yRead;
    /// The node read again (its `index`, `parent` and `depth` as in its tree).
    fn refresh(&self, tree: u64, node: u32) -> A11yRead;
    /// None when it was done.
    fn perform(&self, tree: u64, node: u32, action: A11yAction) -> Option<A11yError>;
    /// Starts the gesture; the end comes back through [`accessibility_gesture_finished`].
    fn gesture(&self, id: u64, gesture: A11yGesture);
    fn global_action(&self, action: A11yGlobalAction) -> bool;
    fn device_state(&self) -> A11yDeviceState;
    /// Counts the content, scroll and window changes reported from readable apps.
    fn change_count(&self) -> u64;
    /// Starts a screenshot of one window, scaled so its longer side is at most `max_long_edge`
    /// pixels and encoded as `format`; the result comes back through
    /// [`accessibility_screenshot_finished`]. The adapter checks the window's app is readable.
    fn screenshot(&self, id: u64, window_id: i32, max_long_edge: u32, format: A11yImageFormat);
}

static PLATFORM: RwLock<Option<Arc<dyn AccessibilityPlatform>>> = RwLock::new(None);

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_accessibility_platform(platform: Arc<dyn AccessibilityPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

fn platform() -> Option<Arc<dyn AccessibilityPlatform>> {
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone()
}

fn connected() -> Result<Arc<dyn AccessibilityPlatform>, A11yError> {
    let platform = platform().ok_or(A11yError::Unavailable)?;
    if platform.connected() { Ok(platform) } else { Err(A11yError::NotEnabled) }
}

/// Whether the service is on and bound.
pub fn enabled() -> bool {
    platform().is_some_and(|p| p.connected())
}

/// Opens Settings at this app's accessibility service (Android 12+; the list of services before);
/// false if nothing opened. The user may never come back from it: read [`enabled`] again on
/// resume, or wait for [`on_connected`].
pub fn open_settings() -> bool {
    platform().is_some_and(|p| p.open_settings())
}

/// The apps twinui.toml's `packages` declares.
pub fn declared_packages() -> Vec<String> {
    platform().map(|p| p.declared_packages()).unwrap_or_default()
}

/// Whether twinui.toml says `dynamic = true`: [`set_readable`] then sets the readable apps
/// outright, past the declared ones.
pub fn dynamic() -> bool {
    platform().is_some_and(|p| p.dynamic())
}

/// The apps that may be read now (besides the app's own): the declared ones until
/// [`set_readable`]; then those it gave, narrowed to the declared ones unless `dynamic`.
pub fn readable_packages() -> Vec<String> {
    let declared = declared_packages();
    match READABLE.lock().unwrap_or_else(PoisonError::into_inner).as_ref() {
        Some(chosen) => choose(&declared, chosen, dynamic()),
        None => declared,
    }
}

static READABLE: Mutex<Option<Vec<String>>> = Mutex::new(None);

/// Sets the readable apps (a user's choice in the app's settings). By default packages that
/// twinui.toml doesn't declare are ignored: the declaration is the ceiling. With `dynamic = true`
/// these are the readable apps, whatever twinui.toml declares. The app's own windows are always
/// readable. Kept in memory: set it again at start.
pub fn set_readable(packages: Vec<String>) {
    let declared = declared_packages();
    let dynamic = dynamic();
    let chosen = choose(&declared, &packages, dynamic);
    if !dynamic {
        for extra in packages.iter().filter(|p| !declared.contains(p)) {
            log::warn!("twinui-accessibility: {extra} isn't in twinui.toml's packages (and not `dynamic`); not readable");
        }
    }
    *READABLE.lock().unwrap_or_else(PoisonError::into_inner) = Some(packages);
    if let Some(p) = platform() {
        p.set_readable(chosen);
    }
}

/// The readable set from a chosen list: the declared ones it names, or with `dynamic` the list
/// itself (without repeats, in its order).
fn choose(declared: &[String], chosen: &[String], dynamic: bool) -> Vec<String> {
    if dynamic {
        let mut out: Vec<String> = Vec::new();
        for p in chosen.iter().filter(|p| !p.trim().is_empty()) {
            if !out.contains(p) {
                out.push(p.clone());
            }
        }
        out
    } else {
        declared.iter().filter(|p| chosen.contains(p)).cloned().collect()
    }
}

/// The windows on screen, topmost first. Empty when the service is off.
pub fn windows() -> Vec<A11yWindow> {
    let Some(platform) = platform() else { return Vec::new() };
    let mut windows = platform.windows();
    windows.sort_by(|a, b| b.layer.cmp(&a.layer));
    windows
}

/// The topmost app window (an activity or dialog): another app's when `skip_own`, which is how a
/// voice card above a chat is looked past.
pub fn top_app_window(windows: &[A11yWindow], skip_own: bool) -> Option<&A11yWindow> {
    windows.iter().filter(|w| w.kind == A11yWindowKind::Application && !(skip_own && w.own)).max_by_key(|w| w.layer)
}

/// A copy of a window's nodes. On Android 14+ the system's node cache is cleared first, so a
/// read after a scroll sees the screen as it is. A binder call per few nodes: tens of ms for a
/// chat, so read from a worker thread, not inside an action.
pub fn tree(window_id: i32) -> Result<A11yTree, A11yError> {
    match connected()?.tree(window_id) {
        A11yRead::Tree { mut tree } => {
            tree.mark_shown();
            Ok(tree)
        }
        A11yRead::Node { .. } => Err(A11yError::Failed { message: "the adapter answered a node for a tree".into() }),
        A11yRead::Error { error } => Err(error),
    }
}

/// The tree of the topmost other app's window ([`top_app_window`] skipping this app's own).
pub fn top_tree() -> Result<A11yTree, A11yError> {
    let platform = connected()?;
    let mut windows = platform.windows();
    windows.sort_by(|a, b| b.layer.cmp(&a.layer));
    let window = top_app_window(&windows, true).ok_or(A11yError::Gone)?;
    if !window.readable {
        return Err(A11yError::NotReadable { package_name: window.package_name.clone().unwrap_or_default() });
    }
    tree(window.id)
}

/// One node read again: its text after [`A11yAction::SetText`], say. [`A11yError::Gone`] when
/// the tree has been dropped (the adapter keeps the last few) or the node left the screen.
pub fn refresh(tree: &A11yTree, node: u32) -> Result<A11yNode, A11yError> {
    match connected()?.refresh(tree.id, node) {
        A11yRead::Node { mut node } => {
            node.shown = shown(&node, &tree.own_windows);
            if node.password {
                node.text = None;
            }
            Ok(node)
        }
        A11yRead::Tree { .. } => Err(A11yError::Failed { message: "the adapter answered a tree for a node".into() }),
        A11yRead::Error { error } => Err(error),
    }
}

/// Performs an action on a node of a tree read earlier.
pub fn perform(tree: u64, node: u32, action: A11yAction) -> Result<(), A11yError> {
    match connected()?.perform(tree, node, action) {
        None => Ok(()),
        Some(error) => Err(error),
    }
}

/// Back, Home and the rest; false if Android refused or the service is off.
pub fn global_action(action: A11yGlobalAction) -> bool {
    connected().is_ok_and(|p| p.global_action(action))
}

/// The screen and the lock. Without a platform (iOS, a host test) it's on and unlocked.
pub fn device_state() -> A11yDeviceState {
    platform().map_or(A11yDeviceState { screen_on: true, locked: false }, |p| p.device_state())
}

/// A counter of the content, scroll and window changes Android has reported from readable apps.
/// Note it before a scroll or a press and read again until it moves, so the next [`tree`] sees
/// the result. Some apps report nothing for some changes: bound the wait.
pub fn change_count() -> u64 {
    platform().map_or(0, |p| p.change_count())
}

/// A drag over a third of a list's height that moves its content toward the start (older
/// messages in a chat) or the end: less than a page, so two reads overlap. `ScrollForward`
/// jumps a page in most apps, and some ignore it.
pub fn scroll_drag(list: A11yBounds, toward_start: bool) -> A11yGesture {
    let x = list.center_x();
    let near = list.top as f32 + list.height() as f32 * 0.2;
    let far = list.top as f32 + list.height() as f32 * 0.53;
    let (from_y, to_y) = if toward_start { (near, far) } else { (far, near) };
    A11yGesture::Drag { from_x: x, from_y, to_x: x, to_y, duration_ms: 450, hold_ms: 150 }
}

/// How [`screenshot`] encodes the image.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum A11yImageFormat {
    /// `quality` 1–100; 80 to 90 keeps text sharp at a tenth of a PNG's size.
    Jpeg { quality: u8 },
    Png,
}

/// One window's pixels, as [`screenshot`] took them.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct A11yScreenshot {
    pub window_id: i32,
    pub package_name: String,
    /// The encoded image (JPEG or PNG, as asked).
    pub bytes: Vec<u8>,
    pub format: A11yImageFormat,
    /// The image's size in pixels: the window's, scaled down to fit the asked long edge.
    pub width: u32,
    pub height: u32,
    /// Where the window is on screen, in screen pixels: the image covers exactly this.
    pub bounds: A11yBounds,
    /// True on Android 11 to 13, where only the whole display can be captured: the window's
    /// part of it is cut out and every other window above it (the status bar, a notification,
    /// another app's bubble, this app's own card) is painted black. False on 14+, where the
    /// window alone is captured.
    pub from_display: bool,
}

/// A screenshot's outcome, from the adapter.
#[derive(uniffi::Enum, Clone, Debug, PartialEq)]
pub enum A11yShot {
    Image { shot: A11yScreenshot },
    /// Android's minimum interval between screenshots hadn't passed (it answers
    /// ERROR_TAKE_SCREENSHOT_INTERVAL_TIME_SHORT): [`screenshot`] waits and tries once more.
    TooSoon,
    Error { error: A11yError },
}

/// Android refuses screenshots closer together than this (333 ms in AOSP's
/// `ACCESSIBILITY_TAKE_SCREENSHOT_REQUEST_INTERVAL_TIMES_MS`, per window), plus a margin.
pub const SCREENSHOT_INTERVAL: Duration = Duration::from_millis(350);

/// When the last screenshot started, for [`SCREENSHOT_INTERVAL`]. One clock for every window:
/// stricter than Android's per-window limit, and the display shots of Android 11 to 13 share it.
static LAST_SHOT: Mutex<Option<std::time::Instant>> = Mutex::new(None);

type ShotAnswer = Box<dyn FnOnce(A11yShot) + Send>;

static SHOTS: Mutex<BTreeMap<u64, ShotAnswer>> = Mutex::new(BTreeMap::new());
static NEXT_SHOT: Mutex<u64> = Mutex::new(1);

/// Waits until [`SCREENSHOT_INTERVAL`] has passed since the last screenshot, and starts the clock.
fn pace_screenshots() {
    let mut last = LAST_SHOT.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(at) = *last {
        let since = at.elapsed();
        if since < SCREENSHOT_INTERVAL {
            std::thread::sleep(SCREENSHOT_INTERVAL - since);
        }
    }
    *last = Some(std::time::Instant::now());
}

fn start_screenshot(window_id: i32, max_long_edge: u32, format: A11yImageFormat, timeout: Duration) -> A11yShot {
    let platform = match connected() {
        Ok(p) => p,
        Err(error) => return A11yShot::Error { error },
    };
    pace_screenshots();
    let (send, receive) = mpsc::channel();
    let id = {
        let mut next = NEXT_SHOT.lock().unwrap_or_else(PoisonError::into_inner);
        let id = *next;
        *next += 1;
        id
    };
    SHOTS.lock().unwrap_or_else(PoisonError::into_inner).insert(id, Box::new(move |shot| drop(send.send(shot))));
    platform.screenshot(id, window_id, max_long_edge.max(1), format);
    match receive.recv_timeout(timeout) {
        Ok(shot) => shot,
        Err(_) => {
            SHOTS.lock().unwrap_or_else(PoisonError::into_inner).remove(&id);
            A11yShot::Error { error: A11yError::Failed { message: "the screenshot didn't come back in time".into() } }
        }
    }
}

/// A screenshot of one window (Android 11+): an app's window the service may read, never
/// another's. Scaled so its longer side is at most `max_long_edge` pixels, and encoded as
/// `format`. Waits for it, up to `timeout`: call from a worker thread, never the UI thread.
///
/// - Android 14+ captures the window alone (`takeScreenshotOfWindow`); 11 to 13 capture the
///   display (`takeScreenshot`) and keep only the window's own pixels ([`A11yScreenshot::from_display`]).
/// - A secure window (FLAG_SECURE) answers [`A11yError::SecureWindow`]: report it as unavailable.
///   On 11 to 13 Android paints it black instead, which is answered the same way.
/// - An app that isn't readable ([`readable_packages`]) answers [`A11yError::NotReadable`].
/// - Android allows one screenshot per 333 ms: this waits out [`SCREENSHOT_INTERVAL`] since the
///   last one, and once more if Android still says it's too soon.
/// - Below Android 11, and with no platform, it's [`A11yError::Unavailable`].
///
/// The app needs `screenshots = true` under `[accessibility]` in twinui.toml, which sets the
/// service's `canTakeScreenshot`; without it Android refuses ([`A11yError::Refused`]).
pub fn screenshot(window_id: i32, max_long_edge: u32, format: A11yImageFormat, timeout: Duration) -> Result<A11yScreenshot, A11yError> {
    let mut retried = false;
    loop {
        match start_screenshot(window_id, max_long_edge, format, timeout) {
            A11yShot::Image { shot } => return Ok(shot),
            A11yShot::TooSoon if !retried => {
                retried = true;
                // The clock above was started; the next call waits a full interval from now.
            }
            A11yShot::TooSoon => {
                return Err(A11yError::Failed { message: "screenshots are coming too fast".into() });
            }
            A11yShot::Error { error } => return Err(error),
        }
    }
}

/// The native adapter, when a screenshot is done (from whatever thread it's told on).
#[uniffi::export]
pub fn accessibility_screenshot_finished(id: u64, shot: A11yShot) {
    let answer = SHOTS.lock().unwrap_or_else(PoisonError::into_inner).remove(&id);
    if let Some(answer) = answer {
        answer(shot);
    }
}

/// A tap at a point, in screen pixels: a press of `TAP_MILLIS`.
pub fn tap_gesture(x: f32, y: f32) -> A11yGesture {
    A11yGesture::Tap { x, y, duration_ms: TAP_MILLIS }
}

/// How long [`tap_gesture`] holds: a tap, well under a long press.
pub const TAP_MILLIS: u32 = 60;

type GestureAnswer = Box<dyn FnOnce(Result<(), A11yError>) + Send>;

struct Gestures {
    next: u64,
    waiting: BTreeMap<u64, GestureAnswer>,
}

static GESTURES: Mutex<Gestures> = Mutex::new(Gestures { next: 1, waiting: BTreeMap::new() });

fn start_gesture(gesture: A11yGesture, answer: GestureAnswer) {
    let platform = match connected() {
        Ok(p) => p,
        Err(error) => return answer(Err(error)),
    };
    let id = {
        let mut gestures = GESTURES.lock().unwrap_or_else(PoisonError::into_inner);
        let id = gestures.next;
        gestures.next += 1;
        gestures.waiting.insert(id, answer);
        id
    };
    platform.gesture(id, gesture);
}

/// Performs a gesture; `answer` hears whether it completed, on the UI thread, outside any action,
/// never before this returns. Cancelled (by another gesture, or the user's touch) is
/// [`A11yError::Refused`].
pub fn gesture(gesture: A11yGesture, answer: impl FnOnce(Result<(), A11yError>) + Send + 'static) {
    start_gesture(gesture, Box::new(move |result| twinui::task::on_main(move || answer(result))));
}

/// Performs a gesture and waits for it to end, up to `timeout`. For a worker thread only: on the
/// UI thread Android's answer couldn't arrive while it waits.
pub fn gesture_wait(gesture: A11yGesture, timeout: Duration) -> Result<(), A11yError> {
    let (send, receive) = mpsc::channel();
    start_gesture(gesture, Box::new(move |result| drop(send.send(result))));
    receive.recv_timeout(timeout).unwrap_or(Err(A11yError::Failed { message: "the gesture didn't end in time".into() }))
}

/// The native adapter, when a gesture ends (from whatever thread it's told on).
#[uniffi::export]
pub fn accessibility_gesture_finished(id: u64, completed: bool) {
    let answer = GESTURES.lock().unwrap_or_else(PoisonError::into_inner).waiting.remove(&id);
    if let Some(answer) = answer {
        answer(if completed { Ok(()) } else { Err(A11yError::Refused) });
    }
}

/// Pushed events and who hears of them: one lock, so an event can't fall between the two.
struct Events {
    connected: Option<Arc<dyn Fn(bool) + Send + Sync>>,
    button: Option<Arc<dyn Fn() + Send + Sync>>,
    /// Connections that came before a handler (the system binds the service at boot).
    waiting_connected: Vec<bool>,
    waiting_button: u32,
}

static EVENTS: Mutex<Events> = Mutex::new(Events { connected: None, button: None, waiting_connected: Vec::new(), waiting_button: 0 });

/// Calls `handle` with true when the service is bound (the user turned it on, or the system bound
/// it at boot or after an update) and false when it's unbound. On the UI thread, outside any
/// action. Those before there's a handler wait for one. Set it in twinui.toml's `start`; a second
/// call replaces it.
pub fn on_connected(handle: impl Fn(bool) + Send + Sync + 'static) {
    let handle: Arc<dyn Fn(bool) + Send + Sync> = Arc::new(handle);
    let waiting = {
        let mut events = EVENTS.lock().unwrap_or_else(PoisonError::into_inner);
        events.connected = Some(handle.clone());
        std::mem::take(&mut events.waiting_connected)
    };
    for up in waiting {
        let handle = handle.clone();
        twinui::task::on_main(move || handle(up));
    }
}

/// Calls `handle` each time the accessibility button (the navigation bar's, or the floating one)
/// is pressed for this service, on the UI thread, outside any action. A press before there's a
/// handler waits for one. The service always asks for the button, because Android decides from
/// that what a press of the shortcut does: without it, a press turns the service off. So the
/// button shows while the service is on; the user can move the shortcut to a gesture or a
/// volume-key hold in Settings.
pub fn on_button(handle: impl Fn() + Send + Sync + 'static) {
    let handle: Arc<dyn Fn() + Send + Sync> = Arc::new(handle);
    let waiting = {
        let mut events = EVENTS.lock().unwrap_or_else(PoisonError::into_inner);
        events.button = Some(handle.clone());
        std::mem::take(&mut events.waiting_button)
    };
    for _ in 0..waiting {
        let handle = handle.clone();
        twinui::task::on_main(move || handle());
    }
}

/// The native adapter, when the service is bound or unbound.
#[uniffi::export]
pub fn accessibility_connected(up: bool) {
    let mut events = EVENTS.lock().unwrap_or_else(PoisonError::into_inner);
    match events.connected.clone() {
        Some(handle) => twinui::task::on_main(move || handle(up)),
        None => events.waiting_connected.push(up),
    }
}

/// The native adapter, when the accessibility button is pressed.
#[uniffi::export]
pub fn accessibility_button_pressed() {
    let mut events = EVENTS.lock().unwrap_or_else(PoisonError::into_inner);
    match events.button.clone() {
        Some(handle) => twinui::task::on_main(move || handle()),
        None => events.waiting_button += 1,
    }
}

#[cfg(test)]
mod tests;
