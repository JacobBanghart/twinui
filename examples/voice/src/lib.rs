//! The voice example: what a voice assistant needs from the phone, from Rust, one button each,
//! with what each answered. The emulator scripts put the files it reads into its files directory
//! ([`files`], through `adb shell run-as` on the debug build): the speech model (`whisper.bin`), a
//! recording of the fixture phrase (`phrase.wav`), and APKs to install.

use std::sync::Mutex;
use std::sync::atomic::AtomicBool;
use std::time::Instant;

use twinui_installer::InstallStatus;
use twinui_microphone::{ForegroundEvent, ForegroundNotice, MicEvent, MicOptions, MicPermission, MicStop};
use twinui_sms::SmsUpdate;
use twinui_speech::{SpeakOptions, SpeechEnd, SpeechTone};

uniffi::setup_scaffolding!();

/// The app's files directory, where the scripts put what it reads.
pub fn files() -> String {
    twinui::platform::data_dir().display().to_string()
}

/// The emulator's own number (current images' SIM; older ones were +1 555 521 <port>). Its modem
/// delivers a text to it back to itself.
pub const OWN_NUMBER: &str = "+15551234567";

/// What each button reports, for the screen and for logcat (the scripts read `voice:` lines).
fn report(what: &str, text: String) {
    log::info!("voice: {what}: {text}");
}

/// How a speech ended, in words.
pub fn spoken(end: &SpeechEnd) -> String {
    match end {
        SpeechEnd::Done => "Done".into(),
        SpeechEnd::Stopped => "Stopped".into(),
        SpeechEnd::LanguageUnavailable => "No such language".into(),
        SpeechEnd::Unavailable => "No text to speech".into(),
        SpeechEnd::Failed { message } => format!("Failed: {message}"),
    }
}

/// An install's status, in words.
pub fn installing(status: &InstallStatus) -> String {
    match status {
        InstallStatus::PendingUserAction => "Waiting for a tap".into(),
        InstallStatus::Installed => "Installed".into(),
        InstallStatus::Failed { failure } => format!("Failed: {failure:?}"),
    }
}

/// A text's progress, in words.
pub fn texting(update: &SmsUpdate) -> String {
    match update {
        SmsUpdate::Sent { parts } => format!("Sent in {parts} parts"),
        SmsUpdate::Delivered => "Delivered".into(),
        SmsUpdate::Failed { error } => format!("Failed: {error}"),
    }
}

/// Runs `work` on a thread of its own and puts its answer on the screen.
fn in_background(work: impl FnOnce() -> String + Send + 'static, show: fn(&mut Voice, String)) {
    std::thread::spawn(move || {
        let text = work();
        VoiceModel::shared().update(|s| show(s, text));
    });
}

/// The open-mic recording's stopper, while one runs.
static LISTENING: Mutex<Option<MicStop>> = Mutex::new(None);

/// Records with the open-mic options until stopped, logging once a second how many frames came
/// in and whether they're silenced, so a script can see the recording carries on in the
/// background.
fn listen_in_background() {
    let mut stream = twinui_microphone::record(MicOptions::open_mic());
    *LISTENING.lock().unwrap() = Some(stream.stopper());
    std::thread::spawn(move || {
        let (mut frames, mut silenced, mut last) = (0u64, None, Instant::now());
        while let Some(event) = stream.recv() {
            match event {
                MicEvent::Started { route } => report("listen", format!("started from {route:?}")),
                MicEvent::Effects { echo_cancel, noise_suppress } => {
                    report("listen", format!("echo_cancel={echo_cancel} noise_suppress={noise_suppress}"))
                }
                MicEvent::Frame(_) => frames += 1,
                MicEvent::Silenced(s) => silenced = Some(s),
                MicEvent::Ended(e) => report("listen", format!("ended {e:?} after {frames} frames")),
            }
            if last.elapsed().as_secs() >= 1 {
                last = Instant::now();
                report("listen", format!("frames={frames} silenced={silenced:?}"));
            }
        }
    });
}

twinui::screen! {
    /// One row per capability: a button, and what it last answered.
    pub struct Voice {
        mic: String,
        transcript: String,
        speech: String,
        install: String,
        sms: String,
        contacts: String,
    }

    impl Voice {
        fn allow_mic(&mut self) {
            twinui_microphone::request_permission(|p| {
                report("mic permission", format!("{p:?}"));
                VoiceModel::shared().update(|s| s.mic = format!("Permission: {p:?}"));
            });
        }

        /// Records two seconds (the emulator records silence) and says what came in.
        fn record(&mut self) {
            if twinui_microphone::permission() != MicPermission::Granted {
                self.mic = "Allow the microphone first".into();
                return;
            }
            self.mic = "Recording…".into();
            in_background(
                || {
                    let options = MicOptions::default();
                    let wanted = options.sample_rate as usize * 2;
                    let mut got = 0;
                    let text = match twinui_microphone::record_until(options, &AtomicBool::new(false), |frame| {
                        got += frame.len();
                        got >= wanted
                    }) {
                        Ok(r) => format!(
                            "Recorded {} samples from {:?}, silenced {:?}, finished {}",
                            r.samples.len(),
                            r.route,
                            r.silenced,
                            r.finished
                        ),
                        Err(e) => format!("Failed: {e}"),
                    };
                    report("mic", text.clone());
                    text
                },
                |s, text| s.mic = text,
            );
        }

        /// The open microphone: the foreground service (type microphone, a Stop action), then a
        /// recording with the call source and echo cancellation that runs until Stop.
        fn listen(&mut self) {
            if twinui_microphone::permission() != MicPermission::Granted {
                self.mic = "Allow the microphone first".into();
                return;
            }
            twinui_microphone::on_foreground(|event| {
                report("foreground", format!("{event:?}"));
                if matches!(event, ForegroundEvent::Stopped { .. } | ForegroundEvent::Refused { .. })
                    && let Some(stop) = LISTENING.lock().unwrap().take()
                {
                    stop.stop();
                }
                VoiceModel::shared().update(|s| s.mic = format!("Listening: {event:?}"));
            });
            twinui_microphone::request_notices(|allowed| {
                report("notices", format!("{allowed}"));
                let notice = ForegroundNotice {
                    title: "Listening".into(),
                    text: "twinui Voice keeps the microphone on".into(),
                    stop_label: "Stop".into(),
                    channel_name: "Listening".into(),
                };
                if twinui_microphone::start_foreground(notice) {
                    listen_in_background();
                }
            });
        }

        /// The fixture phrase's recording through whisper.
        fn transcribe(&mut self) {
            self.transcript = "Transcribing…".into();
            in_background(
                || {
                    let run = || -> Result<String, twinui_whisper::SttError> {
                        let loading = Instant::now();
                        let stt = twinui_whisper::SpeechToText::load(format!("{}/whisper.bin", files()))?;
                        let loaded = loading.elapsed().as_millis();
                        let samples = twinui_whisper::read_wav(format!("{}/phrase.wav", files()))?;
                        let started = Instant::now();
                        let text = stt.transcribe(&samples, &Default::default())?;
                        Ok(format!("{text} ({} ms audio, load {loaded} ms, transcribe {} ms)", samples.len() / 16, started.elapsed().as_millis()))
                    };
                    let text = run().unwrap_or_else(|e| format!("Failed: {e}"));
                    report("transcript", text.clone());
                    text
                },
                |s, text| s.transcript = text,
            );
        }

        fn speak(&mut self) {
            self.speech = "Speaking…".into();
            twinui_speech::speak("Hello from twinui. This is the second sentence.", SpeakOptions::default(), |end| {
                report("speech", spoken(&end));
                VoiceModel::shared().update(|s| s.speech = spoken(&end));
            });
        }

        /// Speaks, then stops half a second in.
        fn speak_and_stop(&mut self) {
            self.speech = "Speaking…".into();
            twinui_speech::speak("This is a long sentence that will be stopped before it ends. And this one never starts.", SpeakOptions::default(), |end| {
                report("speech", spoken(&end));
                VoiceModel::shared().update(|s| s.speech = spoken(&end));
            });
            std::thread::spawn(|| {
                std::thread::sleep(std::time::Duration::from_millis(1500));
                twinui_speech::stop();
            });
        }

        /// The fixture phrase, spoken into a file (the scripts make phrase.wav from it).
        fn synthesize(&mut self) {
            self.speech = "Writing…".into();
            let path = format!("{}/tts-phrase.wav", files());
            twinui_speech::synthesize_to_file(PHRASE, &path, Some("en-US"), |end| {
                report("synthesized", spoken(&end));
                VoiceModel::shared().update(|s| s.speech = format!("File: {}", spoken(&end)));
            });
        }

        fn tones(&mut self) {
            twinui_speech::tone(SpeechTone::Start);
            twinui_speech::tone(SpeechTone::End);
            self.speech = format!("Tones played; headset connected: {}", twinui_speech::headset_connected());
            report("tones", self.speech.clone());
        }

        fn install_v1(&mut self) {
            Self::install_apk("installee-v1.apk");
        }

        fn install_v2(&mut self) {
            Self::install_apk("installee-v2.apk");
        }

        /// This app, a newer build: the process is replaced when it works.
        fn update_self(&mut self) {
            Self::install_apk("self.apk");
        }

        fn install_apk(name: &str) {
            report("install", format!("{name}: can install {}", twinui_installer::can_install()));
            let name = name.to_owned();
            twinui_installer::install(&format!("{}/{name}", files()), move |status| {
                report("install", format!("{name}: {}", installing(&status)));
                let text = format!("{name}: {}", installing(&status));
                VoiceModel::shared().update(|s| s.install = text);
            });
        }

        fn allow_sms(&mut self) {
            twinui_sms::request_permission(|p| {
                report("sms permission", format!("{p:?}"));
                VoiceModel::shared().update(|s| s.sms = format!("Permission: {p:?}"));
            });
        }

        fn send_sms(&mut self) {
            self.sms = "Sending…".into();
            let body = format!("test: twinui-sms {}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()));
            report("sms body", body.clone());
            twinui_sms::send(OWN_NUMBER, &body, |update| {
                report("sms", texting(&update));
                VoiceModel::shared().update(|s| s.sms = texting(&update));
            });
        }

        fn allow_contacts(&mut self) {
            twinui_contacts::request_permission(|p| {
                report("contacts permission", format!("{p:?}"));
                VoiceModel::shared().update(|s| s.contacts = format!("Permission: {p:?}"));
            });
        }

        fn find_ada(&mut self) {
            twinui_contacts::find("ada", |found| {
                let text = match found {
                    Ok(people) if people.is_empty() => "Nobody".into(),
                    Ok(people) => people
                        .iter()
                        .map(|p| format!("{}: {}", p.name, p.phones.iter().map(|n| format!("{} ({})", n.number, n.label)).collect::<Vec<_>>().join(", ")))
                        .collect::<Vec<_>>()
                        .join(" · "),
                    Err(e) => format!("Failed: {e}"),
                };
                report("contacts", text.clone());
                VoiceModel::shared().update(|s| s.contacts = text);
            });
        }
    }

    view {
        Scroll {
            Column(gap: 8, padding: 16) {
                Text("Voice", style: title)
                Row(gap: 8) {
                    Button("Allow mic", action: allow_mic, style: plain, id: "voice-allow-mic")
                    Button("Record 2 s", action: record, id: "voice-record")
                }
                Button("Listen in the background", action: listen, style: plain, id: "voice-listen")
                Text(mic, id: "voice-mic")
                Button("Transcribe phrase.wav", action: transcribe, id: "voice-transcribe")
                Text(transcript, id: "voice-transcript")
                Row(gap: 8) {
                    Button("Speak", action: speak, id: "voice-speak")
                    Button("Speak, stop", action: speak_and_stop, style: plain, id: "voice-speak-stop")
                }
                Row(gap: 8) {
                    Button("Phrase to file", action: synthesize, style: plain, id: "voice-synthesize")
                    Button("Tones", action: tones, style: plain, id: "voice-tones")
                }
                Text(speech, id: "voice-speech")
                Row(gap: 8) {
                    Button("Install v1", action: install_v1, id: "voice-install-v1")
                    Button("Install v2", action: install_v2, id: "voice-install-v2")
                }
                Button("Update this app", action: update_self, style: plain, id: "voice-update-self")
                Text(install, id: "voice-install")
                Row(gap: 8) {
                    Button("Allow SMS", action: allow_sms, style: plain, id: "voice-allow-sms")
                    Button("Text myself", action: send_sms, id: "voice-send-sms")
                }
                Text(sms, id: "voice-sms")
                Row(gap: 8) {
                    Button("Allow contacts", action: allow_contacts, style: plain, id: "voice-allow-contacts")
                    Button("Find Ada", action: find_ada, id: "voice-find-ada")
                }
                Text(contacts, id: "voice-contacts")
            }
        }
    }
}

/// What phrase.wav says (voice-message-assistant's own test request).
pub const PHRASE: &str = "Read me the last five messages.";
