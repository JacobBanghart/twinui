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
pub struct TranscribeOptions { pub language: Option<String>, pub threads: u32, pub prompt: Option<String>,
                              pub audio_ctx: u32, pub max_tokens: u32 } // Default: "en", auto (≤6), none, 0 (all), 0 (none)
impl TranscribeOptions { pub fn sized(samples: usize) -> TranscribeOptions; } // window + token cap sized to the clip
pub fn audio_ctx_for(samples: usize) -> u32;
pub fn collapse_repeats(&str) -> String;               // a phrase repeated back to back, said once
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

## Short clips

whisper's encoder always looks at a 30 s window, so a 2 s clip costs as much as 30 s.
`TranscribeOptions::sized(samples)` sizes the window to the clip plus 6 s (`audio_ctx`), caps
the tokens (12 + 6 a second), and decodes one segment without the temperature fallback; the text
then goes through `collapse_repeats`. Measured on the host, 4 cores, 18 TTS clips of 0.7 to 4.5 s
(`cargo run --release -p twinui-whisper --example transcribe -- <model> <wav>...`):

| | whole window | sized, 1 s margin | sized, 6 s margin |
|---|---|---|---|
| base.en q5_1 | 2.8–3.1 s, all right | 0.15–0.47 s, a third loop or garble | 0.46–0.89 s, all right |
| tiny.en q5_1 | 1.25–1.6 s | 0.08–0.24 s, loops | 0.20–0.42 s, "Hey Ava" heard as "Hey Eva", "He either" |

A smaller margin is faster, but whisper loops on a cut window ("Yes, yes, yes…") or drops words.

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
