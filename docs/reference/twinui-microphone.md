# twinui-microphone

The microphone from Rust: 16-bit mono PCM frames streamed into Rust as the platform reads them,
with a cancel flag. Built for speech to text (twinui-whisper) and a voice assistant's endpointing,
which stays in the app's Rust.

| | Android | iOS |
|---|---|---|
| Recorder | `AudioRecord`, `VOICE_RECOGNITION` source, on a thread of the adapter's | no adapter yet: `record` ends with `MicError::Unavailable` |
| Headset | a Bluetooth SCO or LE Audio headset is made the communication device while recording (API 31+), cleared after | — |
| Silenced | `AudioRecordingConfiguration.isClientSilenced` (API 29+), checked at start and every 16 frames | — |

## API

```rust
pub const SPEECH_RATE: u32 = 16_000;
pub struct MicOptions { pub sample_rate: u32, pub frame_ms: u32, pub prefer_headset: bool } // Default: 16 kHz, 30 ms, true
pub enum MicRoute { BuiltIn, BluetoothSco, BleHeadset }
pub enum MicPermission { Granted, Denied, Undetermined }
pub enum MicError { Denied, Unavailable, Busy, Failed { message: String } }
pub enum MicEvent { Started { route: MicRoute }, Frame(Vec<i16>), Silenced(bool), Ended(Option<MicError>) }

pub fn permission() -> MicPermission;                                   // never prompts
pub fn request_permission(answer: impl FnOnce(MicPermission) + Send + 'static); // UI thread, after the call returns
pub fn record(options: MicOptions) -> MicStream;                       // never prompts
impl MicStream { pub fn recv(&mut self) -> Option<MicEvent>; pub fn recv_timeout(&mut self, Duration) -> Option<MicEvent>;
                 pub fn stop(&self); pub fn stopper(&self) -> MicStop }  // drop = stop
pub fn record_until(options: MicOptions, cancel: &AtomicBool, on_frame: impl FnMut(&[i16]) -> bool) -> Result<Recording, MicError>;
pub struct Recording { pub samples: Vec<i16>, pub route: MicRoute, pub silenced: Option<bool>, pub finished: bool }
pub fn pcm16_to_f32(&[i16]) -> Vec<f32>;                                // Recording::to_f32
```

`record_until` blocks: call it on a worker thread. `on_frame` returning true (the person stopped
talking) ends the recording; `cancel` is read between frames. One recording at a time (`Busy`).

## Permissions and store

- `RECORD_AUDIO` (dangerous; asked by `request_permission`), `MODIFY_AUDIO_SETTINGS` (normal).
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
