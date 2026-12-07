# twinui-speech

Text to speech from Rust: the platform's voice, one sentence per utterance, with an answer when
it's done or stopped; a file for tests and caching; whether a headset is connected; start and end
tones.

| | Android | iOS |
|---|---|---|
| Voice | `TextToSpeech` (the engine and voice the person chose; Google's by default), usage `ASSISTANT` | no adapter yet: answers `SpeechEnd::Unavailable` |
| Tones | `ToneGenerator` on the music stream: `TONE_PROP_BEEP` 150 ms, `TONE_PROP_ACK` 300 ms | — |

## API

```rust
pub enum SpeechEnd { Done, Stopped, LanguageUnavailable, Unavailable, Failed { message: String } }
pub struct SpeakOptions { pub language: Option<String>, pub rate: f32 }   // Default: the phone's, 1.0
pub enum SpeechTone { Start, End }

pub fn speak(text: &str, options: SpeakOptions, answer: impl FnOnce(SpeechEnd) + Send + 'static);
pub fn stop();                       // what's speaking answers Stopped
pub fn is_speaking() -> bool;
pub fn quiet_for() -> Option<Duration>;  // None while speaking or a tone plays; else since the last ended
pub fn warm_up();                    // start the engine early
pub fn synthesize_to_file(text: &str, path: &str, language: Option<&str>, answer: impl FnOnce(SpeechEnd) + Send + 'static);
pub fn headset_connected() -> bool;  // wired, USB, A2DP, SCO, LE Audio
pub fn tone(tone: SpeechTone);
pub fn split_sentences(text: &str) -> Vec<String>;
```

`quiet_for` is for an app that listens while it talks (twinui-microphone's open microphone): drop
what the microphone hears while it's `None` and for a moment after (a few hundred ms: the
speaker's tail and the room's echo), so the app never answers its own voice. Tones count for
their length (150 and 300 ms).

Answers come on the UI thread, outside any action, never before the call returns. A new `speak`
replaces what's playing, which answers `Stopped`. `stop` ends speech within the sentence playing.

## Permissions and store

None. The manifest declares a `<queries>` for `TTS_SERVICE` (Android 11+ package visibility).

## Lifecycle

Speech plays in the background (it's the app's audio). Process death ends it unanswered.
