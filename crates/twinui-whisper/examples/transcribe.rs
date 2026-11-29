//! Transcribes WAV files (16 kHz mono 16-bit) and prints each one's text and time, with the
//! whole window and with one sized to the clip:
//!   cargo run --release -p twinui-whisper --example transcribe -- <model> <wav>... [--prefix-ms N]
//! `--prefix-ms` transcribes only the first N ms of each file (a wake check's view).

use std::time::Instant;

use twinui_whisper::{SpeechToText, TranscribeOptions, read_wav};

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut prefix = None;
    if let Some(i) = args.iter().position(|a| a == "--prefix-ms") {
        prefix = args.get(i + 1).and_then(|v| v.parse::<usize>().ok());
        args.drain(i..(i + 2).min(args.len()));
    }
    let (model, wavs) = args.split_first().expect("usage: transcribe <model> <wav>... [--prefix-ms N]");
    let started = Instant::now();
    let stt = SpeechToText::load(model).expect("the model loads");
    println!("load {} ms", started.elapsed().as_millis());
    for wav in wavs {
        let mut samples = read_wav(wav).expect("a 16 kHz mono WAV");
        if let Some(ms) = prefix {
            samples.truncate(ms * 16);
        }
        let name = std::path::Path::new(wav).file_stem().unwrap_or_default().to_string_lossy();
        let mut sized = TranscribeOptions::sized(samples.len());
        if let Ok(margin) = std::env::var("MARGIN").map(|m| m.parse::<u32>().unwrap()) {
            sized.audio_ctx = ((samples.len() as u32 * 50).div_ceil(16_000) + margin).min(1500);
        }
        let mut cases = vec![("sized", sized)];
        if std::env::var("FULL").is_ok() {
            cases.insert(0, ("full", TranscribeOptions::default()));
        }
        for (label, options) in cases {
            let started = Instant::now();
            let text = stt.transcribe(&samples, &options).unwrap_or_else(|e| format!("error {e:?}"));
            println!("{name}\t{}ms audio\t{label}:{}\t{} ms\t{text}", samples.len() / 16, options.audio_ctx, started.elapsed().as_millis());
        }
    }
}
