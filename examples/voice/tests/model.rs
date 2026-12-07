//! The voice screen with fakes standing in for the native adapters: what it asks the phone to do,
//! and what it shows with each answer.

use std::sync::{Arc, Mutex};

use twinui_sms::{SmsPermission, SmsPlatform};
use twinui_speech::{SpeechEnd, SpeechPlatform, SpeechTone};
use voice::VoiceModel;

#[derive(Default)]
struct Phone {
    spoken: Mutex<Vec<(u64, Vec<String>)>>,
    texts: Mutex<Vec<(u64, String, String)>>,
}

impl SpeechPlatform for Phone {
    fn speak(&self, id: u64, sentences: Vec<String>, _language: String, _rate: f32) {
        self.spoken.lock().unwrap().push((id, sentences));
    }
    fn stop_speaking(&self) {}
    fn warm_up(&self) {}
    fn synthesize(&self, id: u64, _text: String, _path: String, _language: String) {
        twinui_speech::speech_finished(id, SpeechEnd::Done);
    }
    fn headset_connected(&self) -> bool {
        false
    }
    fn play_tone(&self, _tone: SpeechTone) {}
}

impl SmsPlatform for Phone {
    fn permission(&self) -> SmsPermission {
        SmsPermission::Granted
    }
    fn request_permission(&self) {}
    fn send_text(&self, id: u64, to: String, body: String) -> u32 {
        self.texts.lock().unwrap().push((id, to, body));
        1
    }
}

/// One test: the screen and the platforms are process-wide.
#[test]
fn speech_and_texts_reach_the_screen() {
    let phone = Arc::new(Phone::default());
    twinui_speech::install_speech_platform(phone.clone());
    twinui_sms::install_sms_platform(phone.clone());
    let model = VoiceModel::shared();

    model.speak();
    assert_eq!(model.speech(), "Speaking…");
    let (id, sentences) = phone.spoken.lock().unwrap()[0].clone();
    assert_eq!(sentences, ["Hello from twinui.", "This is the second sentence."]);
    twinui_speech::speech_finished(id, SpeechEnd::Done);
    twinui::task::settle();
    assert_eq!(model.speech(), "Done");

    model.send_sms();
    let (id, to, body) = phone.texts.lock().unwrap()[0].clone();
    assert_eq!(to, voice::OWN_NUMBER);
    assert!(body.starts_with("test: twinui-sms "), "{body}");
    twinui_sms::sms_part_sent(id, None);
    twinui::task::settle();
    assert_eq!(model.sms(), "Sent in 1 parts");
    twinui_sms::sms_part_delivered(id, None);
    twinui::task::settle();
    assert_eq!(model.sms(), "Delivered");
}
