//! Which screen shows: a stack of routes (screen names), kept in Rust so it survives the
//! platform recreating its UI (rotation) and can be tested without a phone. The generated
//! native hosts (Compose `TwinNavHost`, SwiftUI `TwinNavRoot`) show its top and send the
//! system's back gesture here.
//!
//! ```ignore
//! fn open(&mut self, index: u32) {
//!     NoteDetailModel::shared().update(|detail| detail.text = self.notes[index as usize].text.clone());
//!     twinui::navigation::push("NoteDetail");
//! }
//! ```

use std::sync::{Arc, Mutex, PoisonError};

/// The native host: told the whole stack after every change.
#[uniffi::export(with_foreign)]
pub trait NavigationObserver: Send + Sync {
    fn changed(&self, stack: Vec<String>);
}

static STACK: Mutex<Vec<String>> = Mutex::new(Vec::new());
static OBSERVERS: Mutex<Vec<Arc<dyn NavigationObserver>>> = Mutex::new(Vec::new());

/// Shows `route` on top of the current screen. Nothing happens if it's already on top: a screen
/// has one model, so a second copy would show the same thing, and a double tap would leave back
/// on the screen it left.
pub fn push(route: &str) {
    change(|stack| {
        if stack.last().map(String::as_str) != Some(route) {
            stack.push(route.to_owned());
        }
    });
}

/// Back to the previous screen; false (and nothing changes) on the root.
#[uniffi::export(name = "navigation_back")]
pub fn back() -> bool {
    let mut went = false;
    change(|stack| {
        if stack.len() > 1 {
            stack.pop();
            went = true;
        }
    });
    went
}

/// Replaces the whole stack with `route`: there's no going back (the end of onboarding, or a
/// first launch that starts somewhere other than the app's root).
pub fn reset(route: &str) {
    change(|stack| {
        stack.clear();
        stack.push(route.to_owned());
    });
}

/// The routes, root first.
#[uniffi::export(name = "navigation_stack")]
pub fn stack() -> Vec<String> {
    STACK.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

/// The screen on top.
pub fn current() -> Option<String> {
    STACK.lock().unwrap_or_else(PoisonError::into_inner).last().cloned()
}

/// Called by the host at launch: the app's root screen, unless a stack is already there
/// (the UI was recreated while the process lived).
#[uniffi::export]
pub fn navigation_start(root: String) {
    let empty = STACK.lock().unwrap_or_else(PoisonError::into_inner).is_empty();
    if empty {
        change(|stack| stack.push(root));
    }
}

/// iOS's swipe back pops in the NavigationStack first; this brings the stack to its depth.
#[uniffi::export]
pub fn navigation_pop_to(depth: u32) {
    change(|stack| stack.truncate((depth as usize).max(1)));
}

#[uniffi::export]
pub fn navigation_observe(observer: Arc<dyn NavigationObserver>) {
    OBSERVERS.lock().unwrap_or_else(PoisonError::into_inner).push(observer);
}

fn change(f: impl FnOnce(&mut Vec<String>)) {
    let (before, after) = {
        let mut stack = STACK.lock().unwrap_or_else(PoisonError::into_inner);
        let before = stack.clone();
        f(&mut stack);
        (before, stack.clone())
    };
    if before == after {
        return;
    }
    let observers = OBSERVERS.lock().unwrap_or_else(PoisonError::into_inner).clone();
    for observer in observers {
        observer.changed(after.clone());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A double tap on what pushes a screen, and back out of it.
    #[test]
    fn pushing_the_screen_on_top_again_does_nothing() {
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
}
