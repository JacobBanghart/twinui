# twinui-microphone

The microphone from Rust: 16-bit mono PCM frames streamed into Rust as the platform reads them,
with a cancel flag. Built for speech to text (twinui-whisper) and a voice assistant's endpointing,
which stays in the app's Rust.

| | Android | iOS |
|---|---|---|
| Recorder | `AudioRecord` on a thread of the adapter's: `VOICE_RECOGNITION` source, or `VOICE_COMMUNICATION` (`MicSource::Communication`) | no adapter yet: `record` ends with `MicError::Unavailable` |
| Echo, noise | `AcousticEchoCanceler`, `NoiseSuppressor` on the recording where the phone has them | — |
| Background | a foreground service of type `microphone` with a Stop action (`start_foreground`) | — |
| Headset | a Bluetooth SCO or LE Audio headset is made the communication device while recording (API 31+), cleared after | — |
| Silenced | `AudioRecordingConfiguration.isClientSilenced` (API 29+), checked at start and every 16 frames | — |

## API

```rust
pub const SPEECH_RATE: u32 = 16_000;
pub struct MicOptions { pub sample_rate: u32, pub frame_ms: u32, pub prefer_headset: bool,
                        pub source: MicSource, pub echo_cancel: bool, pub noise_suppress: bool }
// Default: 16 kHz, 30 ms, true, Recognition, false, false. MicOptions::open_mic(): Communication + both effects.
pub enum MicSource { Recognition, Communication }
pub enum MicRoute { BuiltIn, BluetoothSco, BleHeadset }
pub enum MicPermission { Granted, Denied, Undetermined }
pub enum MicError { Denied, Unavailable, Busy, Failed { message: String } }
pub enum MicEvent { Started { route: MicRoute }, Effects { echo_cancel: bool, noise_suppress: bool },
                    Frame(Vec<i16>), Silenced(bool), Ended(Option<MicError>) }

pub fn permission() -> MicPermission;                                   // never prompts
pub fn request_permission(answer: impl FnOnce(MicPermission) + Send + 'static); // UI thread, after the call returns
pub fn record(options: MicOptions) -> MicStream;                       // never prompts
impl MicStream { pub fn recv(&mut self) -> Option<MicEvent>; pub fn recv_timeout(&mut self, Duration) -> Option<MicEvent>;
                 pub fn stop(&self); pub fn stopper(&self) -> MicStop }  // drop = stop
pub fn record_until(options: MicOptions, cancel: &AtomicBool, on_frame: impl FnMut(&[i16]) -> bool) -> Result<Recording, MicError>;
pub struct Recording { pub samples: Vec<i16>, pub route: MicRoute, pub silenced: Option<bool>, pub finished: bool }
pub fn pcm16_to_f32(&[i16]) -> Vec<f32>;                                // Recording::to_f32

// Keeping the microphone in the background (an open microphone)
pub struct ForegroundNotice { pub title: String, pub text: String, pub stop_label: String, pub channel_name: String }
pub enum ForegroundEvent { Started, Refused { message: String }, Stopped { by_user: bool } }
pub fn start_foreground(notice: ForegroundNotice) -> bool;  // again while running: updates the notification
pub fn stop_foreground();
pub fn foreground_running() -> bool;
pub fn on_foreground(handler: impl Fn(ForegroundEvent) + Send + Sync);  // UI thread
pub fn notices_allowed() -> bool;                            // POST_NOTIFICATIONS (13+)
pub fn request_notices(answer: impl FnOnce(bool) + Send + 'static);
```

## An open microphone

Android 14+ lets an app keep recording in the background only while it runs a foreground service
of type `microphone` (before 14, the same service is what stops the recorder being silenced).
`start_foreground` starts `MicrophoneService` with an ongoing, silent notification: the notice's
title and text, tapping it opens the app, and a **Stop** action, which answers
`ForegroundEvent::Stopped { by_user: true }` (stop your recording then: the service only holds
the right to the microphone, it records nothing itself).

- **Where to start it.** Android allows it only while the app may use the microphone: an activity
  on screen, an assistant session showing (twinui-assistant), or a notification's action. From
  the background it answers `Refused` (`ForegroundServiceStartNotAllowedException`, or a
  `SecurityException` on 14+). Start it, then hide the card or leave the screen.
- **The notification.** Android 13+ shows it only with POST_NOTIFICATIONS (`request_notices`,
  from the app's action). Without it the service still runs, but the Stop isn't shown.
- **Echo.** `MicOptions::open_mic()` records from `VOICE_COMMUNICATION` with the echo canceller
  and noise suppressor, which the phone runs against what it plays. That's partial (an assistant's
  speech isn't a call), so an app that listens while it talks should also drop what it hears while
  twinui-speech speaks (`twinui_speech::quiet_for`). `MicEvent::Effects` says which effects the
  phone had.
- **Headset.** `prefer_headset` holds a Bluetooth SCO or LE Audio headset as the communication
  device for as long as the recording runs. For an hours-long recording in a car that keeps the
  car's hands-free link open the whole time.
- It doesn't come back after process death (`START_NOT_STICKY`).

`record_until` blocks: call it on a worker thread. `on_frame` returning true (the person stopped
talking) ends the recording; `cancel` is read between frames. One recording at a time (`Busy`).

## Permissions and store

- `RECORD_AUDIO` (dangerous; asked by `request_permission`), `MODIFY_AUDIO_SETTINGS` (normal).
- `FOREGROUND_SERVICE`, `FOREGROUND_SERVICE_MICROPHONE` (normal), and `POST_NOTIFICATIONS`
  (dangerous on 13+; asked by `request_notices`) for the open microphone's service.
- A background app is silenced unless it has a foreground service of type `microphone`, an
  assistant session (VoiceInteractionService), or a visible activity: `Silenced(true)` says so.
- Collects audio only while recording; nothing leaves the phone through this crate.

## Lifecycle

A recording lives in the process; backgrounding may silence it; process death ends it with
nothing delivered.

## Testing

Unit tests install a fake `MicrophonePlatform` that calls `microphone_started`,
`microphone_frame` and `microphone_ended` from a thread (the crate's own tests). On the emulator
(`-no-audio`), the recorder records silence: examples/voice/flows/microphone.yaml checks the
frames, the route and the silenced flag, not the content.

examples/voice/flows/background-mic checks the open microphone on an emulator: the service is in
the foreground with type `microphone` (dumpsys `types=0x00000080`), frames keep coming, unsilenced,
for 8 s after Home, and the notification's Stop ends the service and the recording.
