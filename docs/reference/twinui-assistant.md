# twinui-assistant

The app as the phone's digital assistant: the assist gesture (a long press of power, a corner
swipe, `KEYCODE_ASSIST`) shows a card at the bottom of the screen with a line of status text, over
whatever app is open. **Android only**: on iOS every call answers false or
`AssistantError::Unavailable`.

## Setting it up

```toml
[assistant]
status = "Listening…"   # the card's text until the app sets one
```

The crate's manifest adds `TwinInteractionService` (the `VoiceInteractionService`,
`supportsAssist`), `TwinSessionService`, the required but unused `TwinUnusedRecognitionService`,
and `TwinFallbackActivity`. The user picks the app under Settings › Apps › Default apps › Digital
assistant (`open_settings()`); Android doesn't let an app ask for the role. For tests:

```sh
adb shell cmd role add-role-holder android.app.role.ASSISTANT <pkg>
adb shell input keyevent KEYCODE_ASSIST
```

## The API

| | |
|---|---|
| `is_assistant()`, `open_settings()` | the role |
| `on_event(Fn(AssistantEvent))` | `Preparing`, `Shown`, `Hidden`, each with its `AssistantSource` (`Session` or `Fallback`) |
| `show_session()` | shows the session as the gesture would (only as the assistant) |
| `show_fallback()` | the same card as an activity, for the accessibility-button route when the app isn't the assistant |
| `set_status(&str)`, `hide()`, `showing()` | the card's text; take it down; which shows |
| `start_activity(AssistantIntent)` | this app's activity through the session (`startAssistantActivity`), or any other as a new task |

## How the card behaves

It isn't full screen: a full-screen session takes the app under it out of the accessibility
windows, so it couldn't be read or scrolled. Its window is `MATCH_PARENT` × `WRAP_CONTENT` at the
bottom, `FLAG_NOT_TOUCH_MODAL`, not dimmed: touches outside it go to the app under it. With
twinui-accessibility, the nodes it covers still count as `shown`.

While the app holds the assistant role, Android keeps its process able to use the microphone
(capability `M` in `dumpsys activity processes`, with or without the card). The fallback activity
is on screen, which is what gives an app that isn't the assistant the microphone; starting it from
the background needs a bound accessibility service or the role. It finishes when it leaves the
screen.

## Lifecycle

The system binds the assistant service while the app holds the role, starting its process at
boot. A session lasts until `hide()`, Back, Home or the screen going off. Events before the app's
`start` set a handler wait for one. Nothing persists.
