//! Speech to text on the phone, in Rust: whisper.cpp through whisper-rs, on the CPU. The same code
//! runs on Android, iOS and the host (so an app's tests can transcribe a WAV). There's no native
//! adapter: whisper.cpp is C++ compiled into the app's library.
//!
//! The model is a ggml file the app downloads (they're 30–500 MB: too large for an APK), for
//! example `ggml-base.en-q5_1.bin` (60 MB, English, a good speed for a phone):
//!
//! ```ignore
//! let stt = twinui_whisper::SpeechToText::load(twinui::platform::data_dir().join("whisper.bin"))?;
//! // On a worker thread: a few seconds of speech take about a second on a recent phone.
//! let text = stt.transcribe(&samples, &TranscribeOptions::default())?;
//! ```
//!
//! Samples are 16 kHz mono f32 in [-1, 1): what twinui-microphone's `Recording::to_f32` gives.
//!
//! **Building.** whisper-rs-sys builds whisper.cpp with CMake, which must be on PATH (the Android
//! SDK's `cmake/3.22.1/bin` works), and runs bindgen, which needs libclang; without one, set
//! `WHISPER_DONT_GENERATE_BINDINGS=1` (twinui's `.cargo/config.toml` does) and its bundled
//! bindings are used. On Android whisper.cpp links the NDK's `libc++_shared.so`, which the CLI
//! ships beside the app's library (`android-cxx-shared` below).

use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub use whisper_rs;

/// The sample rate whisper wants.
pub const SAMPLE_RATE: u32 = 16_000;

/// What can go wrong.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SttError {
    /// No model file at this path (not downloaded yet?).
    ModelMissing(PathBuf),
    /// whisper.cpp couldn't load the model (a partial download, not a ggml file).
    Load(String),
    /// whisper.cpp failed to transcribe.
    Transcribe(String),
    /// The WAV file isn't one [`read_wav`] reads.
    Wav(String),
}

impl std::fmt::Display for SttError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SttError::ModelMissing(path) => write!(f, "no speech model at {}", path.display()),
            SttError::Load(message) => write!(f, "the speech model didn't load: {message}"),
            SttError::Transcribe(message) => write!(f, "transcribing failed: {message}"),
            SttError::Wav(message) => write!(f, "not a 16 kHz mono 16-bit WAV: {message}"),
        }
    }
}

impl std::error::Error for SttError {}

/// How to transcribe.
#[derive(Clone, Debug, PartialEq)]
pub struct TranscribeOptions {
    /// The spoken language, an ISO 639-1 code ("en"); `None` lets whisper detect it (multilingual
    /// models only).
    pub language: Option<String>,
    /// CPU threads; 0 picks the cores available, at most 6 (more is slower on phones' little
    /// cores).
    pub threads: u32,
    /// Text that came before, or words to expect (names, a chat's jargon): whisper's initial
    /// prompt.
    pub prompt: Option<String>,
    /// How much of whisper's 30 s window the encoder looks at, in its 20 ms steps (1500 is all
    /// of it); 0 is all of it. Short clips are several times faster with a window sized to them:
    /// [`TranscribeOptions::sized`]. Too small a window loses words, so keep a margin.
    pub audio_ctx: u32,
    /// At most this many text tokens (0: whisper's own limit). With a short window, a cap sized
    /// to the clip stops whisper repeating itself.
    pub max_tokens: u32,
}

impl Default for TranscribeOptions {
    fn default() -> Self {
        TranscribeOptions { language: Some("en".into()), threads: 0, prompt: None, audio_ctx: 0, max_tokens: 0 }
    }
}

impl TranscribeOptions {
    /// The defaults with the encoder's window sized to `samples` (16 kHz) plus a second's margin:
    /// for clips of a few seconds, such as a wake word, this is most of the speed-up whisper.cpp
    /// can give on a phone.
    pub fn sized(samples: usize) -> TranscribeOptions {
        let seconds = samples as u32 / SAMPLE_RATE;
        TranscribeOptions { audio_ctx: audio_ctx_for(samples), max_tokens: 12 + seconds * 6, ..TranscribeOptions::default() }
    }
}

/// The encoder window (in whisper's 20 ms steps) for `samples` at 16 kHz, with 6 s of margin;
/// 0 (all of it) from about 24 s up. Measured (examples/transcribe, base.en and tiny.en on 18
/// TTS clips of 0.7 to 4.5 s): a 1 s margin is ~10x faster than the whole window but loops on a
/// third of the clips ("Yes, yes, yes…"); 3 s still loops on a few; 6 s is clean on base.en and
/// still 4 to 5x faster than the whole window.
pub fn audio_ctx_for(samples: usize) -> u32 {
    let steps = (samples as u64 * 50).div_ceil(SAMPLE_RATE as u64) + 300;
    if steps >= 1500 { 0 } else { steps as u32 }
}

/// `text` with a phrase whisper repeated back to back said once: "Stop listening. Stop
/// listening." → "Stop listening." A short window can still loop now and then; nobody says the
/// same three or more words twice in a row to an assistant.
pub fn collapse_repeats(text: &str) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let key = |w: &str| w.trim_matches(|c: char| !c.is_alphanumeric()).to_lowercase();
    let keys: Vec<String> = words.iter().map(|w| key(w)).collect();
    let n = words.len();
    // The shortest phrase at the start that the rest repeats (the last copy may be cut off),
    // seen often enough to be a loop: a word 4 times, two words 2.5 times, longer phrases twice.
    for len in 1..=n / 2 {
        let enough = match len {
            1 => n >= 4,
            2 => n >= 5,
            _ => n >= len * 2,
        };
        if enough && (len..n).all(|i| keys[i] == keys[i % len]) {
            return words[..len].join(" ");
        }
    }
    text.to_owned()
}

/// A loaded model. Loading takes a moment (the file is read into memory, ~70 MB for base.en q5),
/// so keep one for the app's life. One transcription at a time per model; calls from two threads
/// take turns.
pub struct SpeechToText {
    context: whisper_rs::WhisperContext,
    /// whisper.cpp's state is per transcription but costly to make: one, reused.
    state: Mutex<Option<whisper_rs::WhisperState>>,
}

impl SpeechToText {
    /// Loads a ggml model file. Blocks while it reads the file: not on the UI thread.
    pub fn load(model: impl AsRef<Path>) -> Result<SpeechToText, SttError> {
        let model = model.as_ref();
        if !model.is_file() {
            return Err(SttError::ModelMissing(model.to_owned()));
        }
        static HOOKS: std::sync::Once = std::sync::Once::new();
        // whisper.cpp's logging into `log` (the app's logger: logcat on Android) instead of stderr.
        HOOKS.call_once(whisper_rs::install_logging_hooks);
        let params = whisper_rs::WhisperContextParameters { use_gpu: false, ..Default::default() };
        let context = whisper_rs::WhisperContext::new_with_params(model, params).map_err(|e| SttError::Load(e.to_string()))?;
        Ok(SpeechToText { context, state: Mutex::new(None) })
    }

    /// The text spoken in `samples` (16 kHz mono f32), trimmed; empty for silence. Blocks for
    /// roughly a third of the audio's length on a recent phone: not on the UI thread.
    pub fn transcribe(&self, samples: &[f32], options: &TranscribeOptions) -> Result<String, SttError> {
        let mut params = whisper_rs::FullParams::new(whisper_rs::SamplingStrategy::Greedy { best_of: 1 });
        params.set_n_threads(threads(options.threads) as i32);
        params.set_language(options.language.as_deref());
        params.set_print_progress(false);
        params.set_print_realtime(false);
        params.set_print_timestamps(false);
        params.set_print_special(false);
        params.set_no_context(true);
        params.set_single_segment(false);
        if options.audio_ctx > 0 {
            params.set_audio_ctx(options.audio_ctx as i32);
            // A short window decodes one segment, greedily, without the temperature fallback's
            // retries (which, on a cut window, loop on the same words for seconds).
            params.set_single_segment(true);
            params.set_no_timestamps(true);
            params.set_temperature_inc(0.0);
        }
        if options.max_tokens > 0 {
            params.set_max_tokens(options.max_tokens as i32);
        }
        if let Some(prompt) = &options.prompt {
            params.set_initial_prompt(prompt);
        }
        // whisper.cpp wants at least a second; pad shorter clips with silence.
        let padded;
        let samples = if samples.len() < SAMPLE_RATE as usize {
            padded = [samples, &vec![0.0; SAMPLE_RATE as usize + 1600 - samples.len()]].concat();
            &padded[..]
        } else {
            samples
        };
        let mut slot = self.state.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if slot.is_none() {
            *slot = Some(self.context.create_state().map_err(|e| SttError::Transcribe(e.to_string()))?);
        }
        let state = slot.as_mut().expect("made above");
        state.full(params, samples).map_err(|e| SttError::Transcribe(e.to_string()))?;
        let mut text = String::new();
        for i in 0..state.full_n_segments() {
            if let Some(segment) = state.get_segment(i) {
                text += &segment.to_str_lossy().map_err(|e| SttError::Transcribe(e.to_string()))?;
            }
        }
        let text = clean(&text);
        Ok(if options.audio_ctx > 0 { collapse_repeats(&text) } else { text })
    }
}

fn threads(wanted: u32) -> u32 {
    if wanted > 0 {
        return wanted;
    }
    std::thread::available_parallelism().map_or(4, |n| n.get() as u32).clamp(1, 6)
}

/// whisper's text without what it writes for no speech ("[BLANK_AUDIO]", "(silence)") and the
/// spaces around it.
pub fn clean(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find(['[', '(']) {
        let close = if rest[open..].starts_with('[') { ']' } else { ')' };
        match rest[open..].find(close) {
            Some(len) => {
                let inner = &rest[open + 1..open + len];
                let marker = inner.chars().all(|c| c.is_ascii_uppercase() || c == '_' || c == ' ')
                    || ["silence", "music", "inaudible", "blank_audio"].contains(&inner.to_ascii_lowercase().as_str());
                out += &rest[..open];
                if !marker {
                    out += &rest[open..=open + len];
                }
                rest = &rest[open + len + 1..];
            }
            None => break,
        }
    }
    out += rest;
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// 16-bit samples as f32 in [-1, 1).
pub fn pcm16_to_f32(samples: &[i16]) -> Vec<f32> {
    samples.iter().map(|&s| s as f32 / 32768.0).collect()
}

/// Reads a 16 kHz mono 16-bit PCM WAV file (what tests feed in place of the microphone).
pub fn read_wav(path: impl AsRef<Path>) -> Result<Vec<f32>, SttError> {
    let path = path.as_ref();
    let bytes = std::fs::read(path).map_err(|e| SttError::Wav(format!("{}: {e}", path.display())))?;
    parse_wav(&bytes)
}

/// [`read_wav`] on the file's bytes.
pub fn parse_wav(bytes: &[u8]) -> Result<Vec<f32>, SttError> {
    if bytes.len() < 12 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WAVE" {
        return Err(SttError::Wav("no RIFF/WAVE header".into()));
    }
    let u16_at = |at: usize| u16::from_le_bytes([bytes[at], bytes[at + 1]]);
    let u32_at = |at: usize| u32::from_le_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
    let mut at = 12;
    let mut format = None;
    while at + 8 <= bytes.len() {
        let id = &bytes[at..at + 4];
        let size = u32_at(at + 4) as usize;
        let body = at + 8;
        if id == b"fmt " && body + 16 <= bytes.len() {
            format = Some((u16_at(body), u16_at(body + 2), u32_at(body + 4), u16_at(body + 14)));
        } else if id == b"data" {
            let Some((kind, channels, rate, bits)) = format else { return Err(SttError::Wav("data before fmt".into())) };
            if (kind != 1 && kind != 0xFFFE) || channels != 1 || rate != SAMPLE_RATE || bits != 16 {
                return Err(SttError::Wav(format!("format {kind}, {channels} channels, {rate} Hz, {bits} bits")));
            }
            let end = (body + size).min(bytes.len());
            let samples: Vec<i16> = bytes[body..end].as_chunks::<2>().0.iter().map(|b| i16::from_le_bytes(*b)).collect();
            return Ok(pcm16_to_f32(&samples));
        }
        at = body + size + (size & 1);
    }
    Err(SttError::Wav("no data chunk".into()))
}

/// Words compared loosely: lowercase, without punctuation, numbers up to twenty spelled out
/// (whisper writes "5" as often as "five"). For a test's "did it hear the phrase".
pub fn words(text: &str) -> Vec<String> {
    const NUMBERS: [&str; 21] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve", "thirteen", "fourteen",
        "fifteen", "sixteen", "seventeen", "eighteen", "nineteen", "twenty",
    ];
    text.split(|c: char| c.is_whitespace() || c == '-')
        .map(|w| w.chars().filter(|c| c.is_alphanumeric() || *c == '\'').collect::<String>().to_lowercase())
        .filter(|w| !w.is_empty())
        .map(|w| match w.parse::<usize>() {
            Ok(n) if n < NUMBERS.len() => NUMBERS[n].to_owned(),
            _ => w,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wav(rate: u32, channels: u16, samples: &[i16]) -> Vec<u8> {
        let data: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        let mut out = b"RIFF".to_vec();
        out.extend((36 + data.len() as u32).to_le_bytes());
        out.extend(b"WAVEfmt ");
        out.extend(16u32.to_le_bytes());
        out.extend(1u16.to_le_bytes());
        out.extend(channels.to_le_bytes());
        out.extend(rate.to_le_bytes());
        out.extend((rate * 2 * channels as u32).to_le_bytes());
        out.extend((2 * channels).to_le_bytes());
        out.extend(16u16.to_le_bytes());
        // An odd-sized chunk before the data, padded, as some writers add.
        out.extend(b"LIST");
        out.extend(3u32.to_le_bytes());
        out.extend(b"abc\0");
        out.extend(b"data");
        out.extend((data.len() as u32).to_le_bytes());
        out.extend(data);
        out
    }

    #[test]
    fn reads_16k_mono_wavs_and_refuses_others() {
        let samples = parse_wav(&wav(16_000, 1, &[0, 16384, -32768])).unwrap();
        assert_eq!(samples, [0.0, 0.5, -1.0]);
        assert!(matches!(parse_wav(&wav(44_100, 1, &[0])), Err(SttError::Wav(_))));
        assert!(matches!(parse_wav(&wav(16_000, 2, &[0, 0])), Err(SttError::Wav(_))));
        assert!(matches!(parse_wav(b"nope"), Err(SttError::Wav(_))));
    }

    #[test]
    fn repeats_collapse() {
        assert_eq!(collapse_repeats("Stop listening. Stop listening. Stop listening. Stop"), "Stop listening.");
        assert_eq!(collapse_repeats("Hey Ava, What's new? Hey Ava, What's new? Hey Ava"), "Hey Ava, What's new?");
        assert_eq!(collapse_repeats("Yes, yes, yes, yes, yes, yes, yes"), "Yes,");
        assert_eq!(collapse_repeats("Yes, send it."), "Yes, send it.");
        assert_eq!(collapse_repeats("Yes yes"), "Yes yes", "two short words may be meant");
        assert_eq!(collapse_repeats("tell him no no"), "tell him no no");
        assert_eq!(collapse_repeats(""), "");
    }

    #[test]
    fn short_clips_get_a_sized_window() {
        assert_eq!(audio_ctx_for(16_000), 350);
        assert_eq!(audio_ctx_for(32_000), 400);
        assert_eq!(audio_ctx_for(16_000 * 25), 0, "long clips use all of it");
        let options = TranscribeOptions::sized(16_000 * 2);
        assert_eq!((options.audio_ctx, options.max_tokens), (400, 24));
    }

    #[test]
    fn cleans_whispers_markers() {
        assert_eq!(clean(" [BLANK_AUDIO]"), "");
        assert_eq!(clean(" Hello there. (silence) How are you?"), "Hello there. How are you?");
        assert_eq!(clean("Call [Ada] (the one from work)"), "Call [Ada] (the one from work)");
        assert_eq!(clean(" unbalanced ( bracket"), "unbalanced ( bracket");
    }

    #[test]
    fn words_compare_loosely() {
        assert_eq!(words("Reply to Ada: I'm on my way!"), ["reply", "to", "ada", "i'm", "on", "my", "way"]);
        assert_eq!(words("Read me the last 5 messages."), words("read me the last five messages"));
        assert_eq!(words("in 30 minutes"), ["in", "30", "minutes"]);
    }

    #[test]
    fn a_missing_model_says_so() {
        assert!(matches!(SpeechToText::load("/nonexistent/whisper.bin"), Err(SttError::ModelMissing(_))));
    }

    /// The real model on a real recording, when they're there (TWINUI_WHISPER_MODEL and
    /// TWINUI_WHISPER_WAV, with TWINUI_WHISPER_EXPECT the phrase): `cargo test -p twinui-whisper
    /// -- --ignored`.
    #[test]
    #[ignore = "needs a model and a WAV: TWINUI_WHISPER_MODEL, TWINUI_WHISPER_WAV, TWINUI_WHISPER_EXPECT"]
    fn transcribes_a_recording() {
        let model = std::env::var("TWINUI_WHISPER_MODEL").expect("TWINUI_WHISPER_MODEL");
        let wav = std::env::var("TWINUI_WHISPER_WAV").expect("TWINUI_WHISPER_WAV");
        let expect = std::env::var("TWINUI_WHISPER_EXPECT").expect("TWINUI_WHISPER_EXPECT");
        let stt = SpeechToText::load(model).unwrap();
        let started = std::time::Instant::now();
        let text = stt.transcribe(&read_wav(wav).unwrap(), &TranscribeOptions::default()).unwrap();
        eprintln!("transcript ({:?}): {text}", started.elapsed());
        assert_eq!(words(&text), words(&expect));
        // A second transcription reuses the state.
        assert_eq!(stt.transcribe(&[0.0; 8000], &TranscribeOptions::default()).unwrap(), "");
    }
}
