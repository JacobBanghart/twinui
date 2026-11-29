# twinui-accessibility

An Android accessibility service from Rust: the windows on screen, a copy of an app's node tree,
actions on its nodes, gestures, global actions and the accessibility button. **Android only**: iOS
has no API that reads or drives another app, so there every call answers `A11yError::Unavailable`
(or false, or an empty list). The API's doc comments in `crates/twinui-accessibility/src/lib.rs`
are the detail; this page is the overview.

## Setting it up

```toml
# Cargo.toml
twinui-accessibility = { git = "https://github.com/JacobBanghart/twinui", rev = "…" }

# twinui.toml (the first three required)
[accessibility]
packages = "com.example.chat,com.example.mail"   # the only apps it may read
description = "What Settings shows under the switch: why the app reads the screen."
accessibility-tool = false   # Android's isAccessibilityTool; true only for an app built for people with disabilities
dynamic = false   # optional: true lets set_readable choose any apps at run time (below)
```

**Which apps it reads.** Always the app's own windows. Besides those, by default, `packages`:
`set_readable` only narrows that list (an app the user turns off), and a package it doesn't name
is ignored with a warning. With `dynamic = true` the app keeps the list at run time instead, for
an app whose user picks the apps it may read (VMA's Apps page):

- `set_readable(list)` makes exactly `list` readable, whatever `packages` names (repeats and blanks
  dropped); an empty list leaves only the app's own;
- `packages` is the readable set until the first `set_readable`, so call it at start and whenever
  the user's list changes (it lives in memory: the process starting again resets it);
- the service's XML has no package filter (`android:packageNames` is `@null`); the adapter sets the
  running service's filter to the readable set plus the app's own when it connects and on every
  `set_readable`, so events come only from readable apps either way.

Android's own switch in Settings › Accessibility is still the user's; `dynamic` only moves the
choice of apps from the build into the app. Put a warning where the user adds apps: whatever is
added can be read and driven.

The crate's manifest adds `dev.twinui.accessibility.TwinAccessibilityService` (protected by
`BIND_ACCESSIBILITY_SERVICE`) to the app; the app adds nothing. The service's XML asks for window
and content events, interactive windows, view ids, gestures and the accessibility button.

**Turning it on** is the user's: `open_settings()` opens Settings › Accessibility, where they turn
the app's service on and Android warns them. A sideloaded app on Android 13+ must first be allowed
"restricted settings" (App info › ⋮). `on_connected(|up| …)` says when it's bound. For tests:

```sh
adb shell settings put secure enabled_accessibility_services <pkg>/dev.twinui.accessibility.TwinAccessibilityService
# the floating button's press goes to this service (not another one's):
adb shell settings put secure accessibility_button_targets <pkg>/dev.twinui.accessibility.TwinAccessibilityService
```

Setting `enabled_accessibility_services` replaces the list: include the services already there.

## The API

| | |
|---|---|
| `enabled()`, `open_settings()`, `on_connected(Fn(bool))` | the service's state |
| `declared_packages()`, `readable_packages()`, `set_readable(Vec<String>)`, `dynamic()` | what may be read; `set_readable` narrows twinui.toml's list, or with `dynamic = true` replaces it |
| `windows() -> Vec<A11yWindow>` | every window, topmost first, with its app, kind, layer, bounds, `own` and `readable` |
| `top_app_window(&windows, skip_own)` | the top activity window, past the app's own (a voice card) |
| `tree(window_id)`, `top_tree() -> Result<A11yTree, A11yError>` | a copy of a readable window's nodes (depth first, `parent` indices; 40 deep, 5,000 nodes at most) |
| `refresh(&tree, index) -> Result<A11yNode, _>` | one node read again |
| `perform(tree.id, index, A11yAction)` | `Click`, `LongClick`, `SetText { text }`, `ScrollForward`, `ScrollBackward`, `Focus` |
| `gesture(A11yGesture, answer)`, `gesture_wait(A11yGesture, timeout)` | `Tap { x, y, duration_ms }`, `Drag { …, duration_ms, hold_ms }`; `scroll_drag(list_bounds, toward_start)` makes the drag VMA scrolls chats with |
| `global_action(A11yGlobalAction)` | `Back`, `Home`, `Recents`, `Notifications`, `QuickSettings` |
| `device_state() -> A11yDeviceState` | `screen_on`, `locked` (no service needed) |
| `change_count()` | counts content, scroll and window events from readable apps: note it, act, wait for it to move |
| `on_button(Fn())` | the accessibility button's presses |

What each node carries: `source`, which names the platform node and stays the same in every read while it lives (Android's window id and source node id, as `hashCode` builds them), so a node can be found again in a newer tree; text (never a password field's), hint, description, view id, class,
bounds, and `clickable`, `long_clickable`, `editable`, `password`, `scrollable`, `enabled`,
`focused`, `selected`, `checked`, `showing_hint`, `visible` (Android's) and `shown`: visible, or
covered only by this app's own windows. A voice card over the bottom of a chat covers the message
box, which Android then reports as not visible; `shown` counts it.

## Behaviour carried over from VMA's Kotlin service

- `clearCache()` before every read and refresh on Android 14+, and window, content and scroll
  events subscribed: without both, a read after a scroll returns the old tree.
- The node handles of the last four trees stay live; an older one's actions answer `Gone`.
- A drag's hold is a second stroke continuing the first (`continueStroke`), so the list doesn't
  fling past what was read.
- The button flag is always on. Android decides from the running service's flag what a press of
  the shortcut does; without it a press turns the service off (seen on API 36).

## Threads and lifecycle

Reads are a binder call per batch of nodes, tens of ms for a chat: call them from a worker thread.
`gesture_wait` blocks for Android's answer, so never on the UI thread; `gesture`'s answer and every
pushed event come on the UI thread, outside any action. The system binds the service while it's
on, starting the app's process at boot; trees die with the process.

## Testing

`cargo test -p twinui-accessibility` runs the crate with a fake platform (the `Fake` in
`src/tests.rs` is the template for an app's). `examples/driver` drives VMA's Fixture Chat on the
emulator: `adb shell am start -a android.intent.action.VIEW -d 'driver://a11y?delay=4000&text=…'`,
then bring Fixture Chat to front; logcat's `driver:` lines say what it read, typed and pressed.
UI-automation tools (uiautomator, Maestro, agent-device's snapshot) suspend accessibility services
while attached: use screenshots and the service's own tree.

## Privacy

It reads only the declared apps, keeps nothing on disk and sends nothing anywhere. What the app
does with the text is the app's to declare (Play's accessibility declaration and Data safety form).
