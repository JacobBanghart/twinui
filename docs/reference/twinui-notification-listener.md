# twinui-notification-listener

Other apps' notifications from Rust: each one posted and removed, with its MessagingStyle messages,
and its Reply and open actions. **Android only**: on iOS every call answers
`ListenerError::Unavailable`.

## Setting it up

No twinui.toml keys. The crate's manifest adds `TwinListenerService` (protected by
`BIND_NOTIFICATION_LISTENER_SERVICE`). The user allows it in Settings › Notifications › Device &
app notifications (`open_settings()` opens the app's page on Android 11+); a sideloaded app on
Android 13+ must first be allowed "restricted settings". For tests:

```sh
adb shell cmd notification allow_listener <pkg>/dev.twinui.notificationlistener.TwinListenerService
```

## The API

| | |
|---|---|
| `enabled()`, `access_granted()`, `open_settings()` | the permission and the binding |
| `set_packages(Vec<String>)` | only these apps' notifications are copied (empty: every app's) |
| `on_event(Fn(ListenerEvent))` | `Connected { active }`, `Disconnected`, `Posted { notification }`, `Removed { notification }`, in Android's order |
| `active()` | what's showing now |
| `reply(key, text)` | fills in the Reply action's RemoteInput and sends it |
| `open(key)`, `forget(key)` | sends the content intent (kept after removal) |

A `ListenerNotification` has its key, package, id, tag, post time, `group_summary`, `ongoing`,
category, channel id, shortcut id, title, text, sub-text, MessagingStyle's conversation title,
`group_conversation` and messages (`sender` None for the phone's user), `can_reply` and
`can_open`; `conversation()` and `is_message()` are the usual questions.

## Behaviour carried over from VMA's Kotlin listener

- The Reply action is the one marked `SEMANTIC_ACTION_REPLY`, else the first that takes typed
  text, else one in the Wear extension. It works with the phone locked: no screen is involved.
- Content intents are `PendingIntent`s, which can't be stored: kept in memory (the newest 500),
  after their notification is gone too, until the process ends. `open` lends them the app's right
  to start an activity from the background (`MODE_BACKGROUND_ACTIVITY_START_ALLOW_ALWAYS` on
  Android 16, `…_ALLOWED` on 14–15). That right comes from a bound accessibility service or the
  assistant role; a notification listener alone doesn't give it.
- A force-stopped app's PendingIntents are cancelled: `reply` and `open` answer `Expired`.

## Lifecycle

The system binds the listener while it's allowed, starting the process at boot and after an update;
`Connected` lists what's showing then. Events before the app's `start` set a handler wait (the
newest 200).
