# twinui-whisper

Speech to text in Rust: whisper.cpp through whisper-rs 0.16, on the CPU, from a ggml model file
the app downloads. No native adapter: the C++ is compiled into the app's library, the same on
Android, iOS and the host (an app's `cargo test` can transcribe a WAV).

## API

```rust
pub const SAMPLE_RATE: u32 = 16_000;
pub struct SpeechToText;  // a loaded model
impl SpeechToText {
    pub fn load(model: impl AsRef<Path>) -> Result<SpeechToText, SttError>;          // blocks: reads the file
    pub fn transcribe(&self, samples: &[f32], options: &TranscribeOptions) -> Result<String, SttError>; // blocks
}
pub struct TranscribeOptions { pub language: Option<String>, pub threads: u32, pub prompt: Option<String> } // Default: "en", auto (≤6), none
pub enum SttError { ModelMissing(PathBuf), Load(String), Transcribe(String), Wav(String) }
pub fn read_wav(path) -> Result<Vec<f32>, SttError>;   // 16 kHz mono 16-bit PCM only
pub fn parse_wav(&[u8]) -> Result<Vec<f32>, SttError>;
pub fn pcm16_to_f32(&[i16]) -> Vec<f32>;
pub fn clean(&str) -> String;                          // drops [BLANK_AUDIO], (silence)…
pub fn words(&str) -> Vec<String>;                     // loose comparison for tests
```

## The model

`ggml-base.en-q5_1.bin` (59,721,011 bytes, sha256 `4baf70dd…fdd2f`) from
`huggingface.co/ggerganov/whisper.cpp`: English only, a good speed on a phone. Download it into
the app's files (`twinui::platform::data_dir()`), check the hash, then `load`. Keep one
`SpeechToText` for the app's life (loading reads ~60 MB; whisper's buffers take ~230 MB more
while transcribing).

Measured: "Read me the last five messages." (2.2 s of audio) on the host, 1.7 s; on the x86_64
emulator (no SIMD tuning, 4 vCPUs), 6.1 s.

## Building

- whisper-rs-sys builds whisper.cpp with CMake: `cmake` on PATH. twinui's mise.toml pins 3.31.12;
  an app made by `twinui new` adds `cmake = "3.31.12"` to its own mise.toml's `[tools]`.
- bindgen needs libclang; without it set `WHISPER_DONT_GENERATE_BINDINGS=1` (twinui's
  `.cargo/config.toml` does; an app sets it in its own) to use the bundled bindings.
- Android: the crate's metadata sets `android-cxx-shared = true`, so the CLI passes
  `--link-libcxx-shared` to cargo-ndk (whisper.cpp links `libc++_shared.so`, which ships in the
  APK) and `ANDROID_NDK_ROOT` for CMake's own Android support. Built for arm64-v8a and x86_64.
- iOS: not built yet (whisper-rs-sys links Accelerate there).

## Testing

`cargo test -p twinui-whisper` runs the WAV and text helpers. With a model,
`TWINUI_WHISPER_MODEL=… TWINUI_WHISPER_WAV=…/examples/voice/fixtures/phrase.wav
TWINUI_WHISPER_EXPECT="Read me the last five messages." cargo test -p twinui-whisper -- --ignored`
transcribes the fixture. examples/voice/flows/microphone.yaml does the same on the emulator.
