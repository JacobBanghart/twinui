//! What a panic in a screen's code says, and what it does (decision D10b). A view expression, a
//! getter or an action that panics logs one line naming the screen and the code it was running,
//! with the view line of an expression (logcat on Android, stderr on iOS), and then the app
//! crashes, in debug and release builds alike. Off the phone (`cargo test`) the panic unwinds as
//! usual, after the same line.
//!
//! Without this, UniFFI turned the panic into an exception the native side didn't catch (a crash
//! whose log didn't say where), and the state lock it poisoned made every later action on the
//! screen panic again.

use std::cell::RefCell;
use std::panic::PanicHookInfo;
use std::sync::{Once, OnceLock};

/// A piece of a screen's code, for the panic line: written by `screen!` as a constant.
#[derive(Debug)]
pub struct Site {
    pub screen: &'static str,
    /// "view expression", "getter" or "action".
    pub kind: &'static str,
    /// The expression as written, or the method's name.
    pub code: &'static str,
    /// Where it's written: the view's line for an expression, the method's for the others.
    pub file: &'static str,
    pub line: u32,
    pub column: u32,
}

thread_local! {
    /// The screen code this thread is running, innermost last.
    static RUNNING: RefCell<Vec<&'static Site>> = const { RefCell::new(Vec::new()) };
    /// Inside code that catches a panic on purpose (a task's work): log it, don't crash.
    static CATCHING: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    /// This thread's last panic line (for tests).
    static LAST: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// While it lives, this thread is running `site`.
pub struct Running(());

impl Drop for Running {
    fn drop(&mut self) {
        RUNNING.with(|r| r.borrow_mut().pop());
    }
}

/// Notes that this thread runs `site` until the guard drops.
pub fn running(site: &'static Site) -> Running {
    RUNNING.with(|r| r.borrow_mut().push(site));
    Running(())
}

/// Runs `f`, which catches its own panics (twinui::task's work): those are logged but don't
/// crash the app.
pub(crate) fn catching<R>(f: impl FnOnce() -> R) -> R {
    struct Done;
    impl Drop for Done {
        fn drop(&mut self) {
            CATCHING.with(|c| c.set(c.get() - 1));
        }
    }
    CATCHING.with(|c| c.set(c.get() + 1));
    let _done = Done;
    f()
}

static FIRST: OnceLock<String> = OnceLock::new();

/// The first panic's line, if there was one.
pub fn first_panic() -> Option<&'static str> {
    FIRST.get().map(String::as_str)
}

/// A panic's own message.
pub(crate) fn message(payload: &(dyn std::any::Any + Send)) -> String {
    match payload.downcast_ref::<&str>() {
        Some(s) => (*s).to_string(),
        None => payload.downcast_ref::<String>().cloned().unwrap_or_else(|| "(no message)".into()),
    }
}

/// The line a panic logs: where in the screen it happened, then the panic's own message.
fn describe(info: &PanicHookInfo<'_>, site: Option<&Site>) -> String {
    let message = message(info.payload());
    let at = info.location().map_or_else(String::new, |l| format!(" (at {}:{}:{})", l.file(), l.line(), l.column()));
    match site {
        Some(site) => format!(
            "{}'s {} `{}` at {}:{}:{} panicked: {message}{at}",
            site.screen, site.kind, site.code, site.file, site.line, site.column
        ),
        None => format!("panicked: {message}{at}"),
    }
}

/// Installs the hook (once; every screen model does it when it's made, and the runtime at launch).
pub fn install() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let previous = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let site = RUNNING.try_with(|r| r.borrow().last().copied()).ok().flatten();
            let line = describe(info, site);
            let _ = FIRST.set(line.clone());
            let _ = LAST.try_with(|l| *l.borrow_mut() = Some(line.clone()));
            log::error!("{line}");
            #[cfg(target_os = "ios")]
            eprintln!("twinui: {line}");
            if CATCHING.try_with(std::cell::Cell::get).unwrap_or(0) > 0 {
                return;
            }
            previous(info);
            // On the phone: one crash, here, whatever the build. UniFFI would otherwise turn the
            // panic into an exception, and the next action would run on half-changed state.
            #[cfg(any(target_os = "android", target_os = "ios"))]
            std::process::abort();
        }));
    });
}

/// A screen whose state lock an earlier panic poisoned: stop with that panic's line rather than
/// run (and panic again) on what it left half-changed. Only reached off the phone (the phone
/// stopped at the first panic).
pub fn poisoned(screen: &str) -> ! {
    match first_panic() {
        Some(first) => panic!("{screen} can't go on after an earlier panic left its state half-changed: {first}"),
        None => panic!("{screen} can't go on after an earlier panic left its state half-changed"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    static SITE: Site = Site { screen: "Probe", kind: "view expression", code: "&name[..1]", file: "src/probe.rs", line: 12, column: 30 };

    #[test]
    fn a_panic_names_the_screen_code_it_came_from() {
        install();
        let result = std::panic::catch_unwind(|| {
            let _at = running(&SITE);
            let name = String::from("É");
            let _ = &name[..1];
        });
        assert!(result.is_err());
        let first = LAST.with(|l| l.borrow().clone()).expect("logged");
        assert!(first.starts_with("Probe's view expression `&name[..1]` at src/probe.rs:12:30 panicked: end byte index 1 is not a char boundary"), "{first}");
        // The guard was dropped as the panic unwound.
        assert!(RUNNING.with(|r| r.borrow().is_empty()));
    }
}
