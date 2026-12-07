//! The screen-driver example: twinui-accessibility, twinui-assistant and
//! twinui-notification-listener against another app (VMA's Fixture Chat), each test started by a
//! link so adb can drive it with the chat app in front:
//!
//! - `driver://a11y?delay=3000&text=test:+hi` waits (time to bring the chat to front), reads the
//!   top app's tree, types into its message box, presses Send, and checks the message arrived;
//!   then scrolls the list with a drag and with the node's own action.
//! - `driver://arm?text=…` runs the same test when the next assistant session shows, under its
//!   card. `driver://session` shows the session; `driver://fallback` the fallback card.
//! - `driver://back?delay=…` presses Back.
//! - `driver://reply?text=…` replies to Fixture Chat's newest notification;
//!   `driver://open?delay=…` opens its chat through the content intent, from the background.
//! - `driver://active` lists the notifications showing.
//!
//! Each step is a line on the screen and in logcat (`driver: …` under the tag "twinui").

use std::sync::Mutex;
use std::time::{Duration, Instant};

use twinui_accessibility::{A11yAction, A11yError, A11yNode, A11yTree};
use twinui_assistant::{AssistantEvent, AssistantSource};
use twinui_notification_listener::{ListenerEvent, ListenerNotification};

uniffi::setup_scaffolding!();

pub const CHAT: &str = "com.jacobbanghart.vma.fixturechat";

/// The test the next assistant session runs (`driver://arm`).
static ARMED: Mutex<Option<String>> = Mutex::new(None);
/// Fixture Chat's notifications as the listener last told them, newest last.
static SEEN: Mutex<Vec<ListenerNotification>> = Mutex::new(Vec::new());

/// A line on the screen and in logcat.
pub fn report(line: impl Into<String>) {
    let line = line.into();
    log::info!("driver: {line}");
    twinui::task::on_main(move || DriverModel::shared().update(|d| d.log.push(line)));
}

#[uniffi::export]
pub fn start() {
    twinui::platform::on_link(|url| link(url));
    twinui_accessibility::on_connected(|up| report(format!("a11y connected={up}")));
    twinui_accessibility::on_button(|| {
        report("a11y button pressed");
        report(format!("fallback shown={}", twinui_assistant::show_fallback()));
        // The fallback card comes down by itself after a moment, from Rust.
        std::thread::spawn(|| {
            std::thread::sleep(Duration::from_secs(3));
            twinui_assistant::set_status("Done");
            std::thread::sleep(Duration::from_secs(1));
            twinui_assistant::hide();
        });
    });
    twinui_assistant::on_event(|event| {
        report(format!("assistant {event:?}"));
        if let AssistantEvent::Shown { source: AssistantSource::Session } = event {
            if let Some(text) = ARMED.lock().unwrap().take() {
                std::thread::spawn(move || {
                    // Let the card's window settle, so the read sees the chat under it.
                    std::thread::sleep(Duration::from_millis(600));
                    let result = send_on_screen(&text);
                    twinui_assistant::set_status(&format!("Sent: {}", result.is_ok()));
                    report(format!("under the card: {result:?}"));
                    // Then take the card down from Rust.
                    std::thread::sleep(Duration::from_millis(1500));
                    twinui_assistant::hide();
                });
            }
        }
    });
    twinui_notification_listener::set_packages(vec![CHAT.into()]);
    twinui_notification_listener::on_event(|event| listened(event));
}

fn listened(event: ListenerEvent) {
    let mut seen = SEEN.lock().unwrap();
    match event {
        ListenerEvent::Connected { active } => {
            report(format!("listener connected, {} showing", active.len()));
            *seen = active;
        }
        ListenerEvent::Disconnected => report("listener disconnected"),
        ListenerEvent::Posted { notification: n } => {
            let last = n.messages.last().map(|m| format!("{}: {}", m.sender.as_deref().unwrap_or("(you)"), m.text));
            report(format!(
                "posted key={} conversation={:?} channel={:?} shortcut={:?} tag={:?} summary={} messages={} last={:?} reply={} open={}",
                n.key, n.conversation(), n.channel_id, n.shortcut_id, n.tag, n.group_summary, n.messages.len(), last, n.can_reply, n.can_open
            ));
            seen.retain(|s| s.key != n.key);
            *LAST.lock().unwrap() = Some(n.clone());
            seen.push(n);
        }
        ListenerEvent::Removed { notification: n } => {
            report(format!("removed key={} conversation={:?}", n.key, n.conversation()));
            seen.retain(|s| s.key != n.key);
            *LAST.lock().unwrap() = Some(n);
        }
    }
}

/// `driver://<test>?key=value&…`
pub fn parse(url: &str) -> Option<(String, Vec<(String, String)>)> {
    let rest = url.strip_prefix("driver://")?;
    let (test, query) = rest.split_once('?').unwrap_or((rest, ""));
    let params = query
        .split('&')
        .filter(|p| !p.is_empty())
        .map(|p| {
            let (k, v) = p.split_once('=').unwrap_or((p, ""));
            (k.to_string(), decode(v))
        })
        .collect();
    Some((test.trim_end_matches('/').to_string(), params))
}

/// `+` and `%XX`.
pub fn decode(value: &str) -> String {
    let bytes = value.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (b'+', _) => out.push(b' '),
            (b'%', Some(b)) => {
                out.push(b);
                i += 2;
            }
            (b, _) => out.push(b),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn link(url: &str) {
    let Some((test, params)) = parse(url) else { return report(format!("not a test: {url}")) };
    let get = |k: &str| params.iter().find(|(key, _)| key == k).map(|(_, v)| v.clone());
    let delay = Duration::from_millis(get("delay").and_then(|d| d.parse().ok()).unwrap_or(0));
    let text = get("text").unwrap_or_else(|| "test: hello from twinui".into());
    report(format!("link {test} {params:?}"));
    std::thread::spawn(move || {
        std::thread::sleep(delay);
        match test.as_str() {
            "a11y" => {
                report(format!("windows: {}", windows()));
                let sent = send_on_screen(&text);
                report(format!("send: {sent:?}"));
                report(format!("scroll: {:?}", scroll()));
            }
            "dump" => match twinui_accessibility::top_tree() {
                Ok(tree) => dump(&tree),
                Err(e) => report(format!("dump: {e:?}")),
            },
            "screenshot" => report(screenshot()),
            "back" => report(format!("back: {}", twinui_accessibility::global_action(twinui_accessibility::A11yGlobalAction::Back))),
            "state" => report(format!("state: {:?} enabled={}", twinui_accessibility::device_state(), twinui_accessibility::enabled())),
            "arm" => {
                *ARMED.lock().unwrap() = Some(text);
                report("armed: the next session sends");
            }
            "session" => report(format!("session: {}", twinui_assistant::show_session())),
            "fallback" => report(format!("fallback: {}", twinui_assistant::show_fallback())),
            "hide" => twinui_assistant::hide(),
            "assistant" => report(format!("assistant: is={} showing={:?}", twinui_assistant::is_assistant(), twinui_assistant::showing())),
            "active" => match twinui_notification_listener::active() {
                Ok(all) => report(format!("active: {:?}", all.iter().map(|n| (&n.key, n.conversation())).collect::<Vec<_>>())),
                Err(e) => report(format!("active: {e:?}")),
            },
            "reply" => match newest() {
                Some(n) => report(format!("reply to {:?}: {:?}", n.conversation(), twinui_notification_listener::reply(&n.key, &text))),
                None => report("reply: no notification"),
            },
            "open" => match newest().or_else(|| last_seen()) {
                Some(n) => report(format!("open {:?}: {:?}", n.conversation(), twinui_notification_listener::open(&n.key))),
                None => report("open: no notification"),
            },
            other => report(format!("unknown test {other}")),
        }
    });
}

/// A screenshot of the top app window that isn't the driver's own (the readable one, or the
/// error that says why not), saved to the app's files as screenshot.jpg.
fn screenshot() -> String {
    use twinui_accessibility::{A11yImageFormat, SCREENSHOT_INTERVAL, screenshot, top_app_window};
    let windows = twinui_accessibility::windows();
    let Some(window) = top_app_window(&windows, true) else { return "screenshot: no app window".into() };
    let package = window.package_name.clone().unwrap_or_default();
    let started = std::time::Instant::now();
    match screenshot(window.id, 1600, A11yImageFormat::Jpeg { quality: 85 }, Duration::from_secs(5)) {
        Ok(shot) => {
            let took = started.elapsed();
            let path = twinui::platform::data_dir().join("screenshot.jpg");
            let saved = std::fs::write(&path, &shot.bytes).is_ok();
            // A second one straight away: the interval is waited out, not refused.
            let again = std::time::Instant::now();
            let second = screenshot(window.id, 1600, A11yImageFormat::Png, Duration::from_secs(5)).map(|s| s.bytes.len());
            format!(
                "screenshot: {package} {}x{} {} bytes in {} ms, bounds {:?}, from_display={}, saved={saved:?}; second {second:?} after {} ms (interval {} ms)",
                shot.width,
                shot.height,
                shot.bytes.len(),
                took.as_millis(),
                shot.bounds,
                shot.from_display,
                again.elapsed().as_millis(),
                SCREENSHOT_INTERVAL.as_millis()
            )
        }
        Err(e) => format!("screenshot: {package} {e:?}"),
    }
}

fn newest() -> Option<ListenerNotification> {
    SEEN.lock().unwrap().iter().rev().find(|n| n.can_reply && !n.group_summary).cloned()
}

/// Kept after removal too: the content intent outlives the notification.
static LAST: Mutex<Option<ListenerNotification>> = Mutex::new(None);

fn last_seen() -> Option<ListenerNotification> {
    LAST.lock().unwrap().clone()
}

fn windows() -> String {
    twinui_accessibility::windows()
        .iter()
        .map(|w| format!("{}:{:?}:{}{}{}", w.id, w.kind, w.package_name.as_deref().unwrap_or("?"), if w.own { ":own" } else { "" }, if w.readable { ":readable" } else { "" }))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Every node, one line each, as the outline VMA's debug builds print.
fn dump(tree: &A11yTree) {
    report(format!("tree {} of {} ({} nodes, truncated={})", tree.id, tree.package_name, tree.nodes.len(), tree.truncated));
    for n in &tree.nodes {
        let flags: String = [(n.clickable, 'c'), (n.scrollable, 's'), (n.editable, 'e'), (n.password, 'p'), (n.visible, 'v'), (n.shown, 'S')]
            .iter()
            .filter(|(on, _)| *on)
            .map(|(_, c)| *c)
            .collect();
        let class = n.class_name.as_deref().unwrap_or("").rsplit('.').next().unwrap_or("");
        let b = n.bounds;
        log::info!(
            "driver: tree {}{} id={:?} [{flags}] [{},{}][{},{}] desc={:?} text={:?} hint={:?}",
            "  ".repeat(n.depth as usize),
            class,
            n.view_id.as_deref().map(|v| v.rsplit('/').next().unwrap_or(v)),
            b.left,
            b.top,
            b.right,
            b.bottom,
            n.description,
            n.text,
            n.hint
        );
    }
}

/// The bottom-most editable, shown, enabled box that isn't a password.
pub fn message_box(tree: &A11yTree) -> Option<&A11yNode> {
    tree.nodes.iter().filter(|n| n.editable && !n.password && n.shown && n.enabled).max_by_key(|n| n.bounds.bottom)
}

/// A clickable node labelled exactly "Send".
pub fn send_button(tree: &A11yTree) -> Option<&A11yNode> {
    tree.nodes
        .iter()
        .filter(|n| n.clickable && n.enabled && n.shown && !n.editable)
        .find(|n| [&n.description, &n.text].into_iter().flatten().any(|l| l.trim().eq_ignore_ascii_case("send")))
}

fn poll<T>(within: Duration, mut check: impl FnMut() -> Option<T>) -> Option<T> {
    let end = Instant::now() + within;
    loop {
        if let Some(found) = check() {
            return Some(found);
        }
        if Instant::now() >= end {
            return None;
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

/// Types into the top app's message box, presses Send, and waits for the box to empty and the
/// message to show in the list.
pub fn send_on_screen(text: &str) -> Result<String, String> {
    let e = |e: A11yError| e.to_string();
    let tree = twinui_accessibility::top_tree().map_err(e)?;
    dump(&tree);
    if tree.package_name != CHAT {
        return Err(format!("{} is on top, not Fixture Chat", tree.package_name));
    }
    let input = message_box(&tree).ok_or("no message box")?.clone();
    report(format!("message box: node {} visible={} shown={} hint={:?}", input.index, input.visible, input.shown, input.hint));
    let before = twinui_accessibility::change_count();
    twinui_accessibility::perform(tree.id, input.index, A11yAction::SetText { text: text.into() }).map_err(e)?;
    let typed = poll(Duration::from_millis(1500), || {
        twinui_accessibility::refresh(&tree, input.index).ok().filter(|n| n.text.as_deref() == Some(text))
    });
    if typed.is_none() {
        return Err("the text didn't take".into());
    }
    report(format!("typed; changes {before} -> {}", twinui_accessibility::change_count()));
    let tree = twinui_accessibility::top_tree().map_err(e)?;
    let send = send_button(&tree).ok_or("no Send button")?.clone();
    report(format!("send button: node {} desc={:?} visible={} shown={}", send.index, send.description, send.visible, send.shown));
    twinui_accessibility::perform(tree.id, send.index, A11yAction::Click).map_err(e)?;
    let shown = poll(Duration::from_secs(3), || {
        let now = twinui_accessibility::top_tree().ok()?;
        let emptied = message_box(&now).is_some_and(|b| b.text.is_none() || b.showing_hint || b.text.as_deref() == Some(""));
        let listed = now.nodes.iter().filter(|n| !n.editable).any(|n| n.text.as_deref() == Some(text));
        (emptied && listed).then_some(())
    });
    match shown {
        Some(()) => Ok(format!("sent {text:?}: the box emptied and the message is in the list")),
        None => Err("pressed Send, but the message didn't show".into()),
    }
}

/// Scrolls the chat's list toward older messages with a drag and a hold, then back with the
/// node's own action; each must change what Android reports.
pub fn scroll() -> Result<String, String> {
    let tree = twinui_accessibility::top_tree().map_err(|e| e.to_string())?;
    let list = tree.largest_scrollable().ok_or("nothing scrollable")?.clone();
    let first = |t: &A11yTree| t.subtree(list.index).iter().find_map(|n| n.text.clone());
    let top_before = first(&tree);
    let before = twinui_accessibility::change_count();
    twinui_accessibility::gesture_wait(twinui_accessibility::scroll_drag(list.bounds, true), Duration::from_secs(3)).map_err(|e| e.to_string())?;
    let moved = poll(Duration::from_secs(2), || (twinui_accessibility::change_count() > before).then_some(()));
    std::thread::sleep(Duration::from_millis(300));
    let after = twinui_accessibility::top_tree().map_err(|e| e.to_string())?;
    let top_after = after.largest_scrollable().map(|l| l.index).and_then(|i| after.subtree(i).iter().find_map(|n| n.text.clone()));
    report(format!("drag: events={} first row {top_before:?} -> {top_after:?}", moved.is_some()));
    let list_now = after.largest_scrollable().ok_or("nothing scrollable after the drag")?.clone();
    let action = twinui_accessibility::perform(after.id, list_now.index, A11yAction::ScrollForward);
    Ok(format!("drag moved={}, scroll forward action={action:?}", top_before != top_after))
}

twinui::screen! {
    /// What each test did, a line each.
    pub struct Driver {
        log: Vec<String>,
    }

    impl Driver {
        fn clear(&mut self) {
            self.log.clear();
        }

        fn open_accessibility(&mut self) {
            twinui_accessibility::open_settings();
        }

        fn open_listener(&mut self) {
            twinui_notification_listener::open_settings();
        }

        fn open_assistant(&mut self) {
            twinui_assistant::open_settings();
        }
    }

    view {
        Column(gap: 8, padding: 16) {
            Text("Driver", style: title)
            Row(gap: 8) {
                Button("Accessibility", action: open_accessibility, id: "driver-a11y")
                Button("Notifications", action: open_listener, id: "driver-listener")
            }
            Row(gap: 8) {
                Button("Assistant", action: open_assistant, id: "driver-assistant")
                Button("Clear", action: clear, style: plain, id: "driver-clear")
            }
            List(log) |line, index| {
                Text(line, fill: true)
            }
        }
    }
}
