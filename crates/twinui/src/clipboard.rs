//! The system clipboard, from Rust: `twinui::clipboard::copy(text)`.

use std::sync::{Arc, PoisonError, RwLock};

/// The runtime's side (ClipboardManager / UIPasteboard).
#[uniffi::export(with_foreign)]
pub trait ClipboardPlatform: Send + Sync {
    fn copy(&self, text: String) -> bool;
}

static PLATFORM: RwLock<Option<Arc<dyn ClipboardPlatform>>> = RwLock::new(None);

/// The runtime, at startup.
#[uniffi::export]
pub fn clipboard_platform(platform: Arc<dyn ClipboardPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Puts `text` on the clipboard; false if that failed.
pub fn copy(text: &str) -> bool {
    let platform = PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone();
    platform.is_some_and(|p| p.copy(text.to_owned()))
}
