//! Text to speech from Rust: the platform's voice, sentence by sentence, with an answer when it's
//! done or stopped, and two short tones for the start and end of a conversation. Android uses
//! `TextToSpeech` (the voice the person picked in settings, Google's by default) and
//! `ToneGenerator`. iOS has no adapter yet: [`speak`] answers [`SpeechEnd::Unavailable`] there.
//!
//! ```ignore
//! twinui_speech::speak("You have two new messages. Want me to read them?", SpeakOptions::default(), |end| match end {
//!     SpeechEnd::Done => listen(),
//!     SpeechEnd::Stopped => {}                 // stop() or a newer speak()
//!     other => log::warn!("{other:?}"),
//! });
//! ```
//!
//! Each sentence is its own utterance, so [`stop`] ends speech within the sentence playing and
//! nothing after it is spoken. One speech at a time: a new [`speak`] replaces what's playing,
//! which answers `Stopped`.
//!
//! **Lifecycle.** Speech plays in the background too (it's the app's audio). Process death ends
//! it with nothing answered.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::{Duration, Instant};

uniffi::setup_scaffolding!();

/// How speech ended.
#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq)]
pub enum SpeechEnd {
    /// Every sentence was spoken.
    Done,
    /// [`stop`], or a newer [`speak`], ended it.
    Stopped,
    /// The voice has no such language (or its data isn't downloaded).
    LanguageUnavailable,
    /// No text-to-speech engine, or no platform installed (a host test, iOS for now).
    Unavailable,
    /// The engine failed, with its words for the log.
    Failed { message: String },
}

/// How to speak.
#[derive(Clone, Debug, PartialEq)]
pub struct SpeakOptions {
    /// A BCP 47 language tag ("en-US", "es"); `None`: the phone's language.
    pub language: Option<String>,
    /// 1.0 is the voice's normal speed; 2.0 twice as fast.
    pub rate: f32,
}

impl Default for SpeakOptions {
    fn default() -> Self {
        SpeakOptions { language: None, rate: 1.0 }
    }
}

/// A short tone.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SpeechTone {
    /// A short beep: "I'm listening" (150 ms).
    Start,
    /// Lower and longer: the conversation is over (300 ms).
    End,
}

/// The native side: twinui-speech's Kotlin implements it, and installs it at startup.
#[uniffi::export(with_foreign)]
pub trait SpeechPlatform: Send + Sync {
    /// Speaks `sentences` in order, replacing anything playing; how it ends comes back through
    /// [`speech_finished`] with `id`. `language`: a BCP 47 tag, or empty for the phone's.
    fn speak(&self, id: u64, sentences: Vec<String>, language: String, rate: f32);
    /// Stops speaking now (what was playing answers through [`speech_finished`]).
    fn stop_speaking(&self);
    /// Starts the engine, which takes a moment the first time, so the first speak is prompt.
    fn warm_up(&self);
    /// Writes `text` spoken to a WAV file at `path` (the engine's rate, mono 16-bit); the answer
    /// comes through [`speech_finished`] with `id`.
    fn synthesize(&self, id: u64, text: String, path: String, language: String);
    /// Whether a headset (wired, USB or Bluetooth) is connected for output now.
    fn headset_connected(&self) -> bool;
    fn play_tone(&self, tone: SpeechTone);
}

static PLATFORM: RwLock<Option<Arc<dyn SpeechPlatform>>> = RwLock::new(None);
type Answer = Box<dyn FnOnce(SpeechEnd) + Send>;
/// What's waiting to hear how its speech (or file) ended, and which id is speaking.
static WAITING: Mutex<Option<HashMap<u64, Answer>>> = Mutex::new(None);
static SPEAKING: Mutex<Option<u64>> = Mutex::new(None);
static NEXT: AtomicU64 = AtomicU64::new(1);
/// When the app's last sound (speech or a tone) ended, or will: a tone sets it ahead.
static AUDIBLE_UNTIL: Mutex<Option<Instant>> = Mutex::new(None);

fn audible_until(at: Instant) {
    let mut until = AUDIBLE_UNTIL.lock().unwrap_or_else(PoisonError::into_inner);
    if until.is_none_or(|u| u < at) {
        *until = Some(at);
    }
}

fn platform() -> Option<Arc<dyn SpeechPlatform>> {
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_speech_platform(platform: Arc<dyn SpeechPlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

fn wait(answer: impl FnOnce(SpeechEnd) + Send + 'static) -> u64 {
    let id = NEXT.fetch_add(1, Ordering::SeqCst);
    WAITING.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default().insert(id, Box::new(answer));
    id
}

/// Speaks `text`, one sentence at a time; `answer` gets how it ended, on the UI thread and
/// outside any action, never before this returns. Replaces what's playing (which answers
/// `Stopped`). Empty text answers `Done` at once.
pub fn speak(text: &str, options: SpeakOptions, answer: impl FnOnce(SpeechEnd) + Send + 'static) {
    let sentences = split_sentences(text);
    let Some(platform) = platform() else {
        log::warn!("twinui-speech: no platform installed; not speaking");
        return twinui::task::on_main(move || answer(SpeechEnd::Unavailable));
    };
    if sentences.is_empty() {
        return twinui::task::on_main(move || answer(SpeechEnd::Done));
    }
    let id = wait(answer);
    let replaced = SPEAKING.lock().unwrap_or_else(PoisonError::into_inner).replace(id);
    if let Some(replaced) = replaced {
        speech_finished(replaced, SpeechEnd::Stopped);
    }
    platform.speak(id, sentences, options.language.unwrap_or_default(), options.rate);
}

/// Stops speaking: what's playing answers `Stopped`. Nothing playing: nothing happens.
pub fn stop() {
    if let Some(platform) = platform() {
        platform.stop_speaking();
    }
    let speaking = SPEAKING.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(id) = speaking {
        audible_until(Instant::now());
        speech_finished(id, SpeechEnd::Stopped);
    }
}

/// Whether something is being spoken now.
pub fn is_speaking() -> bool {
    SPEAKING.lock().unwrap_or_else(PoisonError::into_inner).is_some()
}

/// How long the app has been quiet: `None` while it speaks or a tone plays, else the time since
/// the last of them ended (`Duration::MAX` if it never made a sound). For an app that listens
/// while it talks (an open microphone): drop what's heard while this is `None`, and for a moment
/// after (the speaker's tail and the room's echo), so it never answers its own voice.
pub fn quiet_for() -> Option<Duration> {
    if is_speaking() {
        return None;
    }
    let now = Instant::now();
    match *AUDIBLE_UNTIL.lock().unwrap_or_else(PoisonError::into_inner) {
        Some(until) if until > now => None,
        Some(until) => Some(now - until),
        None => Some(Duration::MAX),
    }
}

/// Starts the engine now (it takes a moment the first time), so the first [`speak`] is prompt.
/// Call it from `start` or when a conversation is about to begin.
pub fn warm_up() {
    if let Some(platform) = platform() {
        platform.warm_up();
    }
}

/// Writes `text` spoken to a WAV file at `path`, in the engine's own rate (22.05 or 24 kHz on
/// Android), mono 16-bit. `answer` as for [`speak`], with `Done` once the file is written. For
/// tests and caching; it doesn't play anything.
pub fn synthesize_to_file(text: &str, path: &str, language: Option<&str>, answer: impl FnOnce(SpeechEnd) + Send + 'static) {
    let Some(platform) = platform() else {
        return twinui::task::on_main(move || answer(SpeechEnd::Unavailable));
    };
    let id = wait(answer);
    platform.synthesize(id, text.to_owned(), path.to_owned(), language.unwrap_or_default().to_owned());
}

/// Whether a headset is connected for output now: wired, USB, or Bluetooth (A2DP, SCO, LE
/// Audio). False with no platform.
pub fn headset_connected() -> bool {
    platform().is_some_and(|p| p.headset_connected())
}

/// Plays a short tone, without waiting for it.
pub fn tone(tone: SpeechTone) {
    if let Some(platform) = platform() {
        let length = match tone {
            SpeechTone::Start => 150,
            SpeechTone::End => 300,
        };
        audible_until(Instant::now() + Duration::from_millis(length));
        platform.play_tone(tone);
    }
}

/// The native adapter, when the speech (or file) with `id` ended. Answers once; later calls for
/// the same id are ignored.
#[uniffi::export]
pub fn speech_finished(id: u64, end: SpeechEnd) {
    {
        let mut speaking = SPEAKING.lock().unwrap_or_else(PoisonError::into_inner);
        if *speaking == Some(id) {
            *speaking = None;
            audible_until(Instant::now());
        }
    }
    let answer = WAITING.lock().unwrap_or_else(PoisonError::into_inner).as_mut().and_then(|w| w.remove(&id));
    if let Some(answer) = answer {
        twinui::task::on_main(move || answer(end));
    }
}

/// `text` as the sentences [`speak`] speaks one at a time: split after `.`, `!`, `?` (and `…`)
/// followed by a space or the end, and at line breaks; blank ones dropped. A number like "3.5"
/// or "e.g." inside a sentence doesn't split it.
pub fn split_sentences(text: &str) -> Vec<String> {
    let mut sentences = Vec::new();
    let mut current = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\n' {
            push(&mut sentences, &mut current);
            continue;
        }
        current.push(c);
        if matches!(c, '.' | '!' | '?' | '…') {
            // Closing quotes and brackets stay with their sentence.
            while let Some(&next) = chars.peek() {
                if matches!(next, '"' | '\'' | ')' | ']' | '”' | '’' | '.' | '!' | '?') {
                    current.push(next);
                    chars.next();
                } else {
                    break;
                }
            }
            if chars.peek().is_none_or(|n| n.is_whitespace()) && !abbreviation(&current) {
                push(&mut sentences, &mut current);
            }
        }
    }
    push(&mut sentences, &mut current);
    sentences
}

fn push(sentences: &mut Vec<String>, current: &mut String) {
    let sentence = current.trim();
    if sentence.chars().any(char::is_alphanumeric) {
        sentences.push(sentence.to_owned());
    }
    current.clear();
}

/// Whether the sentence so far ends in an abbreviation that isn't a sentence's end.
fn abbreviation(text: &str) -> bool {
    let last = text.split_whitespace().last().unwrap_or("").to_ascii_lowercase();
    ["e.g.", "i.e.", "mr.", "mrs.", "ms.", "dr.", "st.", "vs.", "etc.,"].contains(&last.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The platform is global: one test at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    #[derive(Default)]
    struct Fake {
        spoken: Mutex<Vec<(u64, Vec<String>, String)>>,
        stops: Mutex<u32>,
    }

    impl SpeechPlatform for Fake {
        fn speak(&self, id: u64, sentences: Vec<String>, language: String, _rate: f32) {
            self.spoken.lock().unwrap().push((id, sentences, language));
        }
        fn stop_speaking(&self) {
            *self.stops.lock().unwrap() += 1;
        }
        fn warm_up(&self) {}
        fn synthesize(&self, id: u64, _text: String, _path: String, _language: String) {
            std::thread::spawn(move || speech_finished(id, SpeechEnd::Done));
        }
        fn headset_connected(&self) -> bool {
            true
        }
        fn play_tone(&self, _tone: SpeechTone) {}
    }

    type Answer = Box<dyn FnOnce(SpeechEnd) + Send>;

    fn answers() -> (Arc<Mutex<Vec<SpeechEnd>>>, impl Fn() -> Answer) {
        let got = Arc::new(Mutex::new(Vec::new()));
        let make = {
            let got = got.clone();
            move || {
                let got = got.clone();
                Box::new(move |end| got.lock().unwrap().push(end)) as Answer
            }
        };
        (got, make)
    }

    #[test]
    fn speaks_sentence_by_sentence_and_answers_when_done() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Arc::new(Fake::default());
        install_speech_platform(fake.clone());
        let (got, answer) = answers();
        speak("Two new messages. Read them?", SpeakOptions { language: Some("en-GB".into()), rate: 1.0 }, answer());
        let (id, sentences, language) = fake.spoken.lock().unwrap()[0].clone();
        assert_eq!(sentences, ["Two new messages.", "Read them?"]);
        assert_eq!(language, "en-GB");
        assert!(is_speaking());
        speech_finished(id, SpeechEnd::Done);
        assert!(got.lock().unwrap().is_empty(), "on the UI thread, not inside the adapter's call");
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [SpeechEnd::Done]);
        assert!(!is_speaking());
        speech_finished(id, SpeechEnd::Stopped);
        twinui::task::settle();
        assert_eq!(got.lock().unwrap().len(), 1, "answers once");
    }

    #[test]
    fn stop_and_a_newer_speak_answer_stopped() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Arc::new(Fake::default());
        install_speech_platform(fake.clone());
        let (got, answer) = answers();
        speak("First.", SpeakOptions::default(), answer());
        speak("Second.", SpeakOptions::default(), answer());
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [SpeechEnd::Stopped], "the first was replaced");
        stop();
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [SpeechEnd::Stopped, SpeechEnd::Stopped]);
        assert_eq!(*fake.stops.lock().unwrap(), 1);
        // The adapter's own late report of the stop changes nothing.
        let second = fake.spoken.lock().unwrap()[1].0;
        speech_finished(second, SpeechEnd::Stopped);
        twinui::task::settle();
        assert_eq!(got.lock().unwrap().len(), 2);
        assert!(headset_connected());
    }

    #[test]
    fn empty_text_is_done_and_no_platform_is_unavailable() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_speech_platform(Arc::new(Fake::default()));
        let (got, answer) = answers();
        speak("  ...  ", SpeakOptions::default(), answer());
        assert!(got.lock().unwrap().is_empty());
        twinui::task::settle();
        assert_eq!(*got.lock().unwrap(), [SpeechEnd::Done]);
        *PLATFORM.write().unwrap() = None;
        speak("Hello.", SpeakOptions::default(), answer());
        synthesize_to_file("Hello.", "/tmp/x.wav", None, answer());
        twinui::task::settle();
        assert_eq!(got.lock().unwrap()[1..], [SpeechEnd::Unavailable, SpeechEnd::Unavailable]);
        assert!(!headset_connected());
    }

    #[test]
    fn a_file_answers_from_another_thread() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_speech_platform(Arc::new(Fake::default()));
        let (got, answer) = answers();
        synthesize_to_file("Hello.", "/tmp/x.wav", Some("en"), answer());
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while got.lock().unwrap().is_empty() && std::time::Instant::now() < deadline {
            twinui::task::settle();
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert_eq!(*got.lock().unwrap(), [SpeechEnd::Done]);
    }

    #[test]
    fn quiet_is_none_while_speaking_and_counts_after() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Arc::new(Fake::default());
        install_speech_platform(fake.clone());
        speak("Send it?", SpeakOptions::default(), |_| {});
        assert_eq!(quiet_for(), None, "speaking");
        let id = fake.spoken.lock().unwrap().last().unwrap().0;
        speech_finished(id, SpeechEnd::Done);
        let quiet = quiet_for().expect("quiet once done");
        assert!(quiet < Duration::from_secs(1));
        std::thread::sleep(Duration::from_millis(20));
        assert!(quiet_for().unwrap() >= Duration::from_millis(20));
        tone(SpeechTone::End);
        assert_eq!(quiet_for(), None, "a tone plays for 300 ms");
        std::thread::sleep(Duration::from_millis(320));
        assert!(quiet_for().is_some());
    }

    #[test]
    fn sentences() {
        assert_eq!(split_sentences("Hi. How are you? Great!"), ["Hi.", "How are you?", "Great!"]);
        assert_eq!(split_sentences("It costs 3.50 today. Ok"), ["It costs 3.50 today.", "Ok"]);
        assert_eq!(split_sentences("Ask Dr. Smith, e.g. tomorrow. Then go."), ["Ask Dr. Smith, e.g. tomorrow.", "Then go."]);
        assert_eq!(split_sentences("He said \"stop.\" Then left...  Really?!"), ["He said \"stop.\"", "Then left...", "Really?!"]);
        assert_eq!(split_sentences("line one\nline two"), ["line one", "line two"]);
        assert_eq!(split_sentences("  \n ... "), Vec::<String>::new());
        assert_eq!(split_sentences("Wait… what"), ["Wait…", "what"]);
    }
}
