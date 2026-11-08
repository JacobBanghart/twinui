//! Which screen shows: a stack of routes, kept in Rust so it survives the platform recreating
//! its UI (rotation) and can be tested without a phone. The generated native hosts (Compose
//! `TwinNavHost`, SwiftUI `TwinNavRoot`) show its top and send the system's back gesture here.
//!
//! A route is a screen and, when its state struct marks fields `#[param]`, its parameters: the
//! screen's generated route struct, which the compiler checks like any struct literal.
//!
//! ```ignore
//! twinui::navigation::push(Settings::ROUTE);                 // a screen without parameters
//! twinui::navigation::push(ContactRoute { id: 42 });         // `#[param] id: u32` on Contact
//! ```
//!
//! The screen's model gets the parameters before the screen enters (`on_enter`), each time its
//! entry comes to the top: pushed, uncovered by back, its tab chosen again, restored.
//!
//! A screen whose view is `Tabs { Tab(…) … }` holds a stack per tab. Pushing goes onto the
//! chosen tab's stack, under the tab bar; `back` pops it. Choosing the chosen tab again pops it
//! to its root. Android's system back ([`navigation_system_back`]) also goes from another tab's
//! root to the first tab before it leaves; iOS has no back across tabs.

use std::collections::HashMap;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};

/// Where to go: a screen, with its route parameters if it has any. Made from a screen's
/// `ROUTE`, a screen's route struct (`ContactRoute { id: 42 }`), or a tab screen's `ROUTE`.
#[derive(Clone, Debug, PartialEq)]
pub struct Route {
    screen: String,
    /// The parameters, encoded (see [`Param`]); None for a screen without any.
    args: Option<String>,
    /// For a screen whose view is `Tabs`: the screen at the root of each tab.
    tabs: Vec<String>,
}

impl Route {
    /// The screen's name.
    pub fn screen(&self) -> &str {
        &self.screen
    }

    /// The generated route struct's: `name=value&…`, each encoded by [`Param`].
    #[doc(hidden)]
    pub fn __with_args(screen: &str, args: &[(&str, Option<String>)]) -> Route {
        let args = args
            .iter()
            .filter_map(|(name, value)| value.as_ref().map(|v| format!("{name}={}", escape(v))))
            .collect::<Vec<_>>()
            .join("&");
        Route { screen: screen.to_owned(), args: Some(args), tabs: Vec::new() }
    }
}

impl From<&str> for Route {
    fn from(screen: &str) -> Route {
        Route { screen: screen.to_owned(), args: None, tabs: Vec::new() }
    }
}

impl From<String> for Route {
    fn from(screen: String) -> Route {
        Route { screen, args: None, tabs: Vec::new() }
    }
}

/// A tab screen's `ROUTE`: the screen whose view is `Tabs`, and the screen at the root of each
/// of its tabs, in order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tabs {
    pub screen: &'static str,
    pub tabs: &'static [&'static str],
}

impl From<Tabs> for Route {
    fn from(tabs: Tabs) -> Route {
        Route { screen: tabs.screen.to_owned(), args: None, tabs: tabs.tabs.iter().map(|t| (*t).to_owned()).collect() }
    }
}

/// What a route parameter (`#[param]` on a screen's field) can be: it's written into the
/// platform's saved state, so it comes back after the OS ends the app in the background.
#[diagnostic::on_unimplemented(
    message = "a route parameter can't be `{Self}`",
    label = "a #[param] is a String, bool, integer, float, or an Option of one",
    note = "pass what identifies the thing (an id), and load the rest in on_enter"
)]
pub trait Param: Sized {
    /// As text; None leaves it out (an Option's None).
    fn to_param(&self) -> Option<String>;
    /// From what [`Self::to_param`] wrote (None: it was left out); None if it isn't one.
    fn from_param(text: Option<&str>) -> Option<Self>;
}

macro_rules! parsed_params {
    ($($ty:ty),*) => {$(
        impl Param for $ty {
            fn to_param(&self) -> Option<String> {
                Some(self.to_string())
            }

            fn from_param(text: Option<&str>) -> Option<Self> {
                text?.parse().ok()
            }
        }
    )*};
}

parsed_params!(bool, i8, i16, i32, i64, u8, u16, u32, u64, usize, isize, f32, f64);

impl Param for String {
    fn to_param(&self) -> Option<String> {
        Some(self.clone())
    }

    fn from_param(text: Option<&str>) -> Option<Self> {
        text.map(str::to_owned)
    }
}

impl<T: Param> Param for Option<T> {
    fn to_param(&self) -> Option<String> {
        self.as_ref().and_then(T::to_param)
    }

    fn from_param(text: Option<&str>) -> Option<Self> {
        match text {
            None => Some(None),
            Some(_) => T::from_param(text).map(Some),
        }
    }
}

/// The generated arrival: parameter `name` of `screen` out of `args`. A value that doesn't read
/// (it can come only from saved state of another build) is a panic that says which.
#[doc(hidden)]
pub fn __param<T: Param>(args: &str, screen: &str, name: &str) -> T {
    let text = args.split('&').filter_map(|pair| pair.split_once('=')).find(|(n, _)| *n == name).map(|(_, v)| unescape(v));
    T::from_param(text.as_deref()).unwrap_or_else(|| panic!("{screen}'s route parameter `{name}` is missing or isn't a {}: `{args}`", std::any::type_name::<T>()))
}

/// Percent-encodes what would end a value, or a line of the saved state.
fn escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for c in value.chars() {
        match c {
            '%' | '&' | '=' | '?' | '#' | ' ' | '\t' | '\n' | '\r' | '/' => out.push_str(&format!("%{:02X}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn unescape(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if let Some(byte) = value.get(i + 1..i + 3).and_then(|hex| u8::from_str_radix(hex, 16).ok()) {
                out.push(byte);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// One visit to a screen: its place in a stack.
#[derive(Clone, Debug, PartialEq)]
struct Entry {
    /// Unique for the process: what tells two visits to the same screen apart.
    id: u64,
    screen: String,
    args: Option<String>,
}

impl Entry {
    /// What the hosts know it by (`Contact#7`): the screen, then the visit.
    fn key(&self) -> String {
        format!("{}#{}", self.screen, self.id)
    }

    /// The screen and its parameters, as saved: `Contact?id=42`.
    fn route(&self) -> String {
        match &self.args {
            Some(args) => format!("{}?{args}", self.screen),
            None => self.screen.clone(),
        }
    }

    fn same(&self, route: &Route) -> bool {
        self.screen == route.screen && self.args == route.args
    }
}

/// A tab screen's tabs: which one is chosen, and each one's stack (its root first).
#[derive(Clone, Debug, PartialEq)]
struct TabBar {
    selected: usize,
    stacks: Vec<Vec<Entry>>,
}

#[derive(Default)]
struct Nav {
    /// The root stack: the app's root first. A tab screen in it holds a stack per tab (`tabs`).
    stack: Vec<Entry>,
    /// The tabs of each tab screen in `stack`, by its entry's id.
    tabs: HashMap<u64, TabBar>,
    /// Each tab screen's tabs, as its `ROUTE` or the host declared them.
    declared: HashMap<String, Vec<String>>,
    next: u64,
    /// The stack has its bottom: the host started it, or `reset` or a restore put one there.
    rooted: bool,
    /// A tab chosen before the start (a link the app was opened with), for the root's tabs.
    early_tab: Option<u32>,
}

impl Nav {
    fn entry(&mut self, route: &Route) -> Entry {
        if !route.tabs.is_empty() {
            self.declared.insert(route.screen.clone(), route.tabs.clone());
        }
        self.next += 1;
        Entry { id: self.next, screen: route.screen.clone(), args: route.args.clone() }
    }

    /// A tab screen's tabs, each its root screen, the first chosen.
    fn tab_bar(&mut self, entry: &Entry) {
        if self.tabs.contains_key(&entry.id) {
            return;
        }
        if let Some(roots) = self.declared.get(&entry.screen).cloned() {
            let stacks = roots.iter().map(|root| vec![self.entry(&Route::from(root.as_str()))]).collect();
            self.tabs.insert(entry.id, TabBar { selected: 0, stacks });
        }
    }

    fn is_tabs(&self, screen: &str) -> bool {
        self.declared.contains_key(screen)
    }

    /// The tab bar on top, if a tab screen is the top of the root stack.
    fn bar(&self) -> Option<&TabBar> {
        self.stack.last().and_then(|top| self.tabs.get(&top.id))
    }

    fn bar_mut(&mut self) -> Option<&mut TabBar> {
        let id = self.stack.last()?.id;
        self.tabs.get_mut(&id)
    }

    /// The stack that's showing: the chosen tab's, or the root stack.
    fn visible(&mut self) -> &mut Vec<Entry> {
        let id = self.stack.last().map(|top| top.id);
        match id.and_then(|id| self.tabs.get_mut(&id)) {
            Some(bar) => &mut bar.stacks[bar.selected],
            None => &mut self.stack,
        }
    }

    /// Root first: the root stack, then the chosen tab's stack under a tab screen on top.
    fn path(&self) -> Vec<&Entry> {
        let mut path: Vec<&Entry> = self.stack.iter().collect();
        if let Some(bar) = self.bar() {
            path.extend(&bar.stacks[bar.selected]);
        }
        path
    }

    fn top(&self) -> Option<&Entry> {
        self.path().last().copied()
    }

    fn push(&mut self, route: &Route) {
        if self.is_tabs(&route.screen) || !route.tabs.is_empty() {
            // A tab screen goes on the root stack, over any tab bar.
            if self.stack.last().is_some_and(|top| top.same(route)) {
                return;
            }
            let entry = self.entry(route);
            self.tab_bar(&entry);
            self.stack.push(entry);
            return;
        }
        if self.visible().last().is_some_and(|top| top.same(route)) {
            return;
        }
        let entry = self.entry(route);
        self.visible().push(entry);
    }

    fn back(&mut self) -> bool {
        let visible = self.visible();
        if visible.len() > 1 {
            visible.pop();
            return true;
        }
        self.pop_root()
    }

    /// Off a tab screen's tabs, or the root stack's top.
    fn pop_root(&mut self) -> bool {
        if self.stack.len() > 1 {
            if let Some(top) = self.stack.pop() {
                self.tabs.remove(&top.id);
            }
            return true;
        }
        false
    }

    /// Android's back: the chosen tab's stack, then the first tab, then the root stack.
    fn system_back(&mut self) -> bool {
        let visible = self.visible();
        if visible.len() > 1 {
            visible.pop();
            return true;
        }
        if let Some(bar) = self.bar_mut() {
            if bar.selected != 0 {
                bar.selected = 0;
                return true;
            }
        }
        self.pop_root()
    }

    fn can_system_back(&self) -> bool {
        let tab = self.bar().map(|bar| (bar.selected, bar.stacks[bar.selected].len()));
        match tab {
            Some((selected, depth)) => depth > 1 || selected != 0 || self.stack.len() > 1,
            None => self.stack.len() > 1,
        }
    }

    fn reset(&mut self, route: &Route) {
        self.rooted = true;
        self.stack.clear();
        self.tabs.clear();
        let entry = self.entry(route);
        self.tab_bar(&entry);
        self.stack.push(entry);
    }

    fn state(&self) -> NavigationState {
        let keys = |stack: &[Entry]| stack.iter().map(Entry::key).collect::<Vec<_>>();
        NavigationState {
            stack: keys(&self.stack),
            tabs: self
                .stack
                .iter()
                .filter_map(|entry| {
                    let bar = self.tabs.get(&entry.id)?;
                    Some(NavigationTabs { key: entry.key(), selected: bar.selected as u32, stacks: bar.stacks.iter().map(|s| keys(s)).collect() })
                })
                .collect(),
            top: self.top().map(Entry::key).unwrap_or_default(),
            back: self.can_system_back(),
        }
    }

    /// One root-stack entry per line; a tab screen's line has its chosen tab, then each tab's
    /// stack, tab-separated.
    fn save(&self) -> String {
        let routes = |stack: &[Entry]| stack.iter().map(Entry::route).collect::<Vec<_>>().join(" ");
        self.stack
            .iter()
            .map(|entry| match self.tabs.get(&entry.id) {
                Some(bar) => {
                    let tabs = self.declared.get(&entry.screen).cloned().unwrap_or_default().join(" ");
                    let stacks: Vec<String> = bar.stacks.iter().map(|s| routes(s)).collect();
                    format!("{}\t{tabs}\t{}\t{}", entry.route(), bar.selected, stacks.join("\t"))
                }
                None => entry.route(),
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn restore(&mut self, saved: &str) -> bool {
        let mut stack = Vec::new();
        for line in saved.lines().filter(|l| !l.is_empty()) {
            let mut parts = line.split('\t');
            let entry = self.saved_entry(parts.next().unwrap_or_default());
            if let (Some(tabs), Some(selected)) = (parts.next(), parts.next()) {
                let roots: Vec<String> = tabs.split(' ').filter(|t| !t.is_empty()).map(str::to_owned).collect();
                let stacks: Vec<Vec<Entry>> = parts.map(|s| s.split(' ').filter(|r| !r.is_empty()).map(|r| self.saved_entry(r)).collect()).collect();
                let selected = selected.parse::<usize>().unwrap_or(0);
                if stacks.len() != roots.len() || stacks.iter().any(Vec::is_empty) || selected >= stacks.len() {
                    return false;
                }
                self.declared.insert(entry.screen.clone(), roots);
                self.tabs.insert(entry.id, TabBar { selected, stacks });
            }
            stack.push(entry);
        }
        if stack.is_empty() {
            return false;
        }
        self.stack = stack;
        self.rooted = true;
        true
    }

    fn saved_entry(&mut self, route: &str) -> Entry {
        let (screen, args) = match route.split_once('?') {
            Some((screen, args)) => (screen, Some(args.to_owned())),
            None => (route, None),
        };
        self.next += 1;
        Entry { id: self.next, screen: screen.to_owned(), args }
    }
}

/// The native host: told the whole navigation after every change.
#[uniffi::export(with_foreign)]
pub trait NavigationHost: Send + Sync {
    fn navigated(&self, state: NavigationState);
}

/// Everything the hosts show. Each entry is a key (`Contact#7`): the screen's name, `#`, and
/// what tells two visits to it apart.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct NavigationState {
    /// The root stack, the app's root first.
    pub stack: Vec<String>,
    /// Each tab screen in the stack, with its tabs.
    pub tabs: Vec<NavigationTabs>,
    /// The entry showing (what's entered): the top of the root stack, or of the chosen tab's.
    pub top: String,
    /// Android's back would go somewhere ([`navigation_system_back`]); false: it leaves the app.
    pub back: bool,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct NavigationTabs {
    /// The tab screen's entry in the root stack.
    pub key: String,
    pub selected: u32,
    /// Each tab's stack, its root first.
    pub stacks: Vec<Vec<String>>,
}

/// Told the screens showing after every change: their names, root first (a tab screen's
/// chosen tab's stack after it).
#[uniffi::export(with_foreign)]
pub trait NavigationObserver: Send + Sync {
    fn changed(&self, stack: Vec<String>);
}

static NAV: LazyLock<Mutex<Nav>> = LazyLock::new(|| Mutex::new(Nav::default()));
static OBSERVERS: Mutex<Vec<Arc<dyn NavigationObserver>>> = Mutex::new(Vec::new());
static HOSTS: Mutex<Vec<Arc<dyn NavigationHost>>> = Mutex::new(Vec::new());
/// Parameters on their way to a screen's model, by screen: the model takes them as it can (at
/// once, after its own action, or as it's made).
static ARRIVING: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);
/// How to tell each screen's model that parameters are waiting, once it exists.
static RECEIVERS: LazyLock<Mutex<HashMap<String, fn()>>> = LazyLock::new(Default::default);

fn nav() -> std::sync::MutexGuard<'static, Nav> {
    NAV.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Shows `route` on top of the current screen, on the chosen tab's stack under a tab bar.
/// Nothing happens if it's already on top with the same parameters: a screen has one model, so
/// a second copy would show the same thing, and a double tap would leave back on the screen it
/// left. The same screen with other parameters is a new visit: back goes to the one before, and
/// its parameters come back to the model.
pub fn push(route: impl Into<Route>) {
    let route = route.into();
    change(|nav| nav.push(&route));
}

/// Back to the previous screen (on a tab's root: off the tab screen, if it isn't the root);
/// false (and nothing changes) on the root.
#[uniffi::export(name = "navigation_back")]
pub fn back() -> bool {
    let mut went = false;
    change(|nav| went = nav.back());
    went
}

/// Replaces the whole stack with `route`: there's no going back (the end of onboarding, or a
/// first launch that starts somewhere other than the app's root).
pub fn reset(route: impl Into<Route>) {
    let route = route.into();
    change(|nav| nav.reset(&route));
}

/// Chooses tab `index` of the tab screen on top; the tab it was on keeps its stack. The tab
/// already chosen: back to its root (a tap on the chosen tab, on both platforms). Before the
/// host starts the stack (a link the app was opened with), the root's tab, and what's pushed
/// then goes on its stack.
pub fn select_tab(index: u32) {
    change(|nav| {
        if !nav.rooted {
            nav.early_tab = Some(index);
            return;
        }
        if let Some(bar) = nav.bar_mut() {
            let index = index as usize;
            if index >= bar.stacks.len() {
                return;
            }
            if bar.selected == index {
                bar.stacks[index].truncate(1);
            } else {
                bar.selected = index;
            }
        }
    });
}

/// The chosen tab of the tab screen on top, if there is one.
pub fn selected_tab() -> Option<u32> {
    nav().bar().map(|bar| bar.selected as u32)
}

/// The names of the screens showing, root first.
#[uniffi::export(name = "navigation_stack")]
pub fn stack() -> Vec<String> {
    nav().path().into_iter().map(|e| e.screen.clone()).collect()
}

/// The screen on top: the one showing.
pub fn current() -> Option<String> {
    nav().top().map(|e| e.screen.clone())
}

/// The whole navigation, as the hosts see it.
#[uniffi::export]
pub fn navigation_state() -> NavigationState {
    nav().state()
}

/// Called by the host at launch: the app's root screen, unless a stack is already there (the
/// UI was recreated while the process lived, a restore, or a `reset` in the app's start).
/// Screens pushed before it (a link the app was opened with) go on top of the root.
#[uniffi::export]
pub fn navigation_start(root: String) {
    change(|nav| {
        if nav.rooted {
            return;
        }
        let early = std::mem::take(&mut nav.stack);
        nav.reset(&Route::from(root));
        if let (Some(index), Some(bar)) = (nav.early_tab.take(), nav.bar_mut()) {
            bar.selected = (index as usize).min(bar.stacks.len() - 1);
        }
        for entry in early {
            let route = Route { screen: entry.screen, args: entry.args, tabs: Vec::new() };
            nav.push(&route);
        }
    });
}

/// The host, for a screen whose view is `Tabs`: the screen at the root of each tab. A tab
/// screen in the stack without its tabs gets them.
#[uniffi::export]
pub fn navigation_declare_tabs(screen: String, tabs: Vec<String>) {
    change(|nav| {
        nav.declared.insert(screen.clone(), tabs);
        let entries: Vec<Entry> = nav.stack.iter().filter(|e| e.screen == screen).cloned().collect();
        for entry in entries {
            nav.tab_bar(&entry);
        }
    });
}

/// iOS's swipe back pops in a NavigationStack first; this brings the visible stack to its depth.
#[uniffi::export]
pub fn navigation_pop_to(depth: u32) {
    change(|nav| nav.visible().truncate((depth as usize).max(1)));
}

/// [`navigation_pop_to`] for the stack whose root is the entry `root` (a tab's, or the root
/// stack's): each NavigationStack on iOS follows its own.
#[uniffi::export]
pub fn navigation_pop_stack_to(root: String, depth: u32) {
    change(|nav| {
        let depth = (depth as usize).max(1);
        if nav.stack.first().is_some_and(|e| e.key() == root) {
            nav.stack.truncate(depth);
            let ids: Vec<u64> = nav.stack.iter().map(|e| e.id).collect();
            nav.tabs.retain(|id, _| ids.contains(id));
            return;
        }
        for bar in nav.tabs.values_mut() {
            for stack in &mut bar.stacks {
                if stack.first().is_some_and(|e| e.key() == root) {
                    stack.truncate(depth);
                }
            }
        }
    });
}

/// A tab chosen in the tab bar of the tab screen `key` (see [`select_tab`]).
#[uniffi::export]
pub fn navigation_select_tab(key: String, index: u32) {
    if nav().stack.last().is_some_and(|top| top.key() == key) {
        select_tab(index);
    }
}

/// Android's back gesture: the chosen tab's stack, then from another tab's root to the first
/// tab, then the root stack. False on the first tab's root (the app goes to the background).
#[uniffi::export]
pub fn navigation_system_back() -> bool {
    let mut went = false;
    change(|nav| went = nav.system_back());
    went
}

/// The navigation as text, for the platform's saved state (Android's instance state; on iOS a
/// file while the app is in the background): every stack with each screen's parameters, and
/// the chosen tabs.
#[uniffi::export]
pub fn navigation_save() -> String {
    nav().save()
}

/// After the OS ended the app in the background: the navigation [`navigation_save`] wrote, in
/// place of the root (call it before [`navigation_start`]). Nothing happens if a stack is
/// already there: the process lived, and Rust's is current.
#[uniffi::export]
pub fn navigation_restore(saved: String) {
    change(|nav| {
        if !nav.rooted && nav.stack.is_empty() {
            let mut restored = Nav { declared: nav.declared.clone(), next: nav.next, ..Nav::default() };
            if restored.restore(&saved) {
                *nav = restored;
            }
        }
    });
}

#[uniffi::export]
pub fn navigation_observe(observer: Arc<dyn NavigationObserver>) {
    OBSERVERS.lock().unwrap_or_else(PoisonError::into_inner).push(observer);
}

/// The native host, told of every change (as [`navigation_state`]).
#[uniffi::export]
pub fn navigation_host(host: Arc<dyn NavigationHost>) {
    HOSTS.lock().unwrap_or_else(PoisonError::into_inner).push(host);
}

/// The generated model of a screen with parameters: how to tell it some are waiting.
#[doc(hidden)]
pub fn __receive(screen: &str, deliver: fn()) {
    RECEIVERS.lock().unwrap_or_else(PoisonError::into_inner).insert(screen.to_owned(), deliver);
}

/// The generated model: the parameters waiting for it, if any.
#[doc(hidden)]
pub fn __arrival(screen: &str) -> Option<String> {
    ARRIVING.lock().unwrap_or_else(PoisonError::into_inner).remove(screen)
}

fn arrive(screen: &str, args: &str) {
    ARRIVING.lock().unwrap_or_else(PoisonError::into_inner).insert(screen.to_owned(), args.to_owned());
    let deliver = RECEIVERS.lock().unwrap_or_else(PoisonError::into_inner).get(screen).copied();
    if let Some(deliver) = deliver {
        deliver();
    }
}

fn change(f: impl FnOnce(&mut Nav)) {
    let (after, path, arrival) = {
        let mut nav = nav();
        let before = nav.state();
        f(&mut nav);
        let after = nav.state();
        if before == after {
            return;
        }
        let top = nav.top().cloned();
        let path: Vec<String> = nav.path().into_iter().map(|e| e.screen.clone()).collect();
        let arrival = top.filter(|top| top.key() != before.top).and_then(|top| Some((top.screen, top.args?)));
        (after, path, arrival)
    };
    // The parameters first, so the screen's model has them before the host shows it (and
    // before its on_enter).
    if let Some((screen, args)) = arrival {
        arrive(&screen, &args);
    }
    let hosts = HOSTS.lock().unwrap_or_else(PoisonError::into_inner).clone();
    for host in hosts {
        host.navigated(after.clone());
    }
    let observers = OBSERVERS.lock().unwrap_or_else(PoisonError::into_inner).clone();
    for observer in observers {
        observer.changed(path.clone());
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The navigation is the process's: one test at a time, each from nothing.
    pub(crate) fn fresh() -> std::sync::MutexGuard<'static, ()> {
        static ONE: Mutex<()> = Mutex::new(());
        let guard = ONE.lock().unwrap_or_else(PoisonError::into_inner);
        *nav() = Nav::default();
        ARRIVING.lock().unwrap().clear();
        RECEIVERS.lock().unwrap().clear();
        guard
    }

    fn contact(id: u32) -> Route {
        Route::__with_args("Contact", &[("id", id.to_param())])
    }

    const MAIN: Tabs = Tabs { screen: "Main", tabs: &["Inbox", "People", "Settings"] };

    /// A double tap on what pushes a screen, and back out of it.
    #[test]
    fn pushing_the_screen_on_top_again_does_nothing() {
        let _one = fresh();
        reset("Home");
        push("Emergency");
        push("Emergency");
        assert_eq!(stack(), ["Home", "Emergency"]);
        assert!(back());
        assert_eq!(current().as_deref(), Some("Home"));
        // Lower down the stack it's still a new visit.
        push("Emergency");
        push("Readout");
        push("Emergency");
        assert_eq!(stack(), ["Home", "Emergency", "Readout", "Emergency"]);
    }

    #[test]
    fn parameters_arrive_as_their_entry_comes_to_the_top() {
        let _one = fresh();
        reset("People");
        push(contact(42));
        assert_eq!(__arrival("Contact").as_deref(), Some("id=42"));
        // The same parameters again: nothing; others: a new visit.
        push(contact(42));
        assert_eq!(__arrival("Contact"), None);
        push(contact(7));
        assert_eq!(stack(), ["People", "Contact", "Contact"]);
        assert_eq!(__arrival("Contact").as_deref(), Some("id=7"));
        // Back: 42's come back.
        assert!(back());
        assert_eq!(__arrival("Contact").as_deref(), Some("id=42"));
        // A model that exists is told at once.
        static TOLD: Mutex<u32> = Mutex::new(0);
        __receive("Contact", || *TOLD.lock().unwrap() += 1);
        push("Note");
        back();
        assert_eq!(*TOLD.lock().unwrap(), 1);
        assert_eq!(__arrival("Contact").as_deref(), Some("id=42"));
    }

    #[test]
    fn parameters_are_escaped_and_read_back() {
        let route = Route::__with_args("Search", &[("q", "a&b=c d%/é".to_string().to_param()), ("page", Some(2).to_param()), ("none", None::<u32>.to_param())]);
        let args = route.args.clone().unwrap();
        assert_eq!(__param::<String>(&args, "Search", "q"), "a&b=c d%/é");
        assert_eq!(__param::<u32>(&args, "Search", "page"), 2);
        assert_eq!(__param::<Option<u32>>(&args, "Search", "none"), None);
        assert_eq!(__param::<Option<i64>>(&args, "Search", "page"), Some(2));
        assert!(!args.contains(' ') && !args.contains('\t'));
        let missing = std::panic::catch_unwind(|| __param::<u32>("page=x", "Search", "page")).unwrap_err();
        assert!(missing.downcast_ref::<String>().unwrap().contains("Search's route parameter `page`"));
    }

    #[test]
    fn links_before_the_start_go_on_the_root() {
        let _one = fresh();
        push(contact(3));
        navigation_start("People".into());
        assert_eq!(stack(), ["People", "Contact"]);
        assert!(back());
        assert!(!back());
        // Started already: a recreated UI starts nothing.
        push("Note");
        navigation_start("People".into());
        assert_eq!(stack(), ["People", "Note"]);
    }

    #[test]
    fn a_link_before_the_start_can_choose_the_tab() {
        let _one = fresh();
        navigation_declare_tabs("Main".into(), MAIN.tabs.iter().map(|t| t.to_string()).collect());
        select_tab(1);
        push(contact(3));
        navigation_start("Main".into());
        assert_eq!(stack(), ["Main", "People", "Contact"]);
        assert_eq!(__arrival("Contact").as_deref(), Some("id=3"));
    }

    #[test]
    fn a_reset_before_the_start_is_the_root() {
        let _one = fresh();
        reset("Welcome");
        navigation_start("Home".into());
        assert_eq!(stack(), ["Welcome"]);
    }

    #[test]
    fn each_tab_has_its_own_stack() {
        let _one = fresh();
        reset(MAIN);
        assert_eq!(stack(), ["Main", "Inbox"]);
        push(contact(1));
        assert_eq!(stack(), ["Main", "Inbox", "Contact"]);
        select_tab(1);
        assert_eq!(stack(), ["Main", "People"]);
        assert_eq!(selected_tab(), Some(1));
        push("Note");
        // Back to the first tab: its stack as it was, and its top's parameters again.
        __arrival("Contact");
        select_tab(0);
        assert_eq!(stack(), ["Main", "Inbox", "Contact"]);
        assert_eq!(__arrival("Contact").as_deref(), Some("id=1"));
        // The chosen tab again: its root.
        select_tab(0);
        assert_eq!(stack(), ["Main", "Inbox"]);
        select_tab(1);
        assert_eq!(stack(), ["Main", "People", "Note"]);
        // Rust's back stays in the tab; it ends at the tab's root.
        assert!(back());
        assert!(!back());
        assert_eq!(stack(), ["Main", "People"]);
    }

    #[test]
    fn androids_back_goes_to_the_first_tab_before_it_leaves() {
        let _one = fresh();
        reset(MAIN);
        select_tab(2);
        push("Language");
        assert!(navigation_state().back);
        assert!(navigation_system_back());
        assert_eq!(stack(), ["Main", "Settings"]);
        assert!(navigation_state().back);
        assert!(navigation_system_back());
        assert_eq!(stack(), ["Main", "Inbox"]);
        assert!(!navigation_state().back);
        assert!(!navigation_system_back());
    }

    #[test]
    fn a_tab_screen_pushed_covers_the_stack() {
        let _one = fresh();
        reset("Welcome");
        push(MAIN);
        push("Note");
        assert_eq!(stack(), ["Welcome", "Main", "Inbox", "Note"]);
        assert!(back());
        assert!(back());
        assert_eq!(stack(), ["Welcome"]);
        // By name, once its tabs are known.
        reset("Main");
        assert_eq!(stack(), ["Main", "Inbox"]);
        // A tab screen the host declares later gets its tabs then.
        reset("Other");
        assert_eq!(stack(), ["Other"]);
        navigation_declare_tabs("Other".into(), vec!["Inbox".into(), "People".into()]);
        assert_eq!(stack(), ["Other", "Inbox"]);
    }

    #[test]
    fn saved_navigation_comes_back_in_a_new_process() {
        let _one = fresh();
        reset(MAIN);
        push(contact(42));
        select_tab(1);
        push(Route::__with_args("Search", &[("q", "two words".to_string().to_param())]));
        let saved = navigation_save();
        // A new process: nothing in Rust.
        *nav() = Nav::default();
        ARRIVING.lock().unwrap().clear();
        navigation_restore(saved.clone());
        navigation_start("Main".into());
        assert_eq!(stack(), ["Main", "People", "Search"]);
        assert_eq!(__arrival("Search").as_deref(), Some("q=two%20words"));
        select_tab(0);
        assert_eq!(stack(), ["Main", "Inbox", "Contact"]);
        assert_eq!(__arrival("Contact").as_deref(), Some("id=42"));
        assert_eq!(navigation_save(), saved.replace("\t1\t", "\t0\t"));
        // The process lived: Rust's stack stands.
        navigation_restore("Elsewhere".into());
        assert_eq!(stack(), ["Main", "Inbox", "Contact"]);
        // What isn't a saved navigation is ignored.
        *nav() = Nav::default();
        navigation_restore("Main\tInbox\t5\tInbox".into());
        navigation_start("Home".into());
        assert_eq!(stack(), ["Home"]);
    }

    #[test]
    fn ios_pops_each_stack_by_its_root() {
        let _one = fresh();
        reset(MAIN);
        push("A");
        push("B");
        let state = navigation_state();
        let inbox = state.tabs[0].stacks[0][0].clone();
        assert!(inbox.starts_with("Inbox#"));
        navigation_pop_stack_to(inbox, 1);
        assert_eq!(stack(), ["Main", "Inbox"]);
        let main = navigation_state().stack[0].clone();
        navigation_select_tab(main, 1);
        assert_eq!(stack(), ["Main", "People"]);
    }
}
