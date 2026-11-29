//! The microphone from Rust: 16-bit mono PCM frames, streamed from the platform's recorder into
//! Rust as they're read, with a cancel flag. On Android it's `AudioRecord` with the
//! `VOICE_RECOGNITION` source (the one tuned for speech to text: no echo cancellation or gain
//! games), and a Bluetooth SCO or LE Audio headset is made the communication device while it
//! records, so a driver's headset mic is the one heard; the route is put back after. iOS has no
//! adapter yet: [`record`] answers [`MicError::Unavailable`] there.
//!
//! What to do with the frames (when the person has finished talking, say) is the app's: this
//! crate only records.
//!
//! ```ignore
//! // On a worker thread, never the UI thread: it blocks until `on_frame` says stop.
//! let cancel = AtomicBool::new(false);
//! let mut endpointer = Endpointer::new();
//! let recording = twinui_microphone::record_until(MicOptions::default(), &cancel, |frame| endpointer.on_frame(frame))?;
//! let text = stt.transcribe(&recording.to_f32(), &Default::default())?;
//! ```
//!
//! Or pull events yourself: [`record`] returns a [`MicStream`]; dropping it stops the recorder.
//!
//! **Permission.** Recording needs `RECORD_AUDIO`, asked by [`request_permission`] (Rule 2: from
//! the app's action, never at launch). Android also *silences* a recorder the system won't let
//! hear (an app in the background without a foreground service, assistant session or visible
//! activity): the recorder runs and reads zeros. [`MicEvent::Silenced`] and [`Recording::silenced`]
//! say so, as Android's `AudioRecordingConfiguration.isClientSilenced` does.
//!
//! **Lifecycle.** A recording lives in the process: backgrounding may silence it (above), and
//! process death ends it with nothing delivered.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::{Arc, Mutex, PoisonError, RwLock};
use std::time::Duration;

uniffi::setup_scaffolding!();

/// The rate speech-to-text models want (whisper's): 16 kHz.
pub const SPEECH_RATE: u32 = 16_000;

/// How to record.
#[derive(uniffi::Record, Clone, Debug, PartialEq)]
pub struct MicOptions {
    /// Samples a second. Android guarantees 44100 Hz only, but every phone records 16000.
    pub sample_rate: u32,
    /// How long each frame is, in ms: what arrives in one [`MicEvent::Frame`].
    pub frame_ms: u32,
    /// Record from a Bluetooth SCO or LE Audio headset when one is connected (Android's
    /// communication device, put back when the recording ends). Off: the phone's own mic.
    pub prefer_headset: bool,
}

impl Default for MicOptions {
    /// 16 kHz, 30 ms frames, a headset when there is one.
    fn default() -> Self {
        MicOptions { sample_rate: SPEECH_RATE, frame_ms: 30, prefer_headset: true }
    }
}

impl MicOptions {
    /// Samples in one frame.
    pub fn frame_samples(&self) -> u32 {
        (self.sample_rate as u64 * self.frame_ms as u64 / 1000).max(1) as u32
    }
}

/// Which microphone is recording.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicRoute {
    /// The phone's own (or a wired headset's, which Android routes the same way).
    BuiltIn,
    /// A Bluetooth headset over SCO (the classic hands-free profile).
    BluetoothSco,
    /// A Bluetooth LE Audio headset.
    BleHeadset,
}

/// Whether the app may record.
#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MicPermission {
    Granted,
    /// Asked and refused (or refused by policy). [`request_permission`] answers this again at
    /// once, without a prompt, after Android stops showing it.
    Denied,
    /// Not asked yet.
    Undetermined,
}

/// Why a recording couldn't start, or stopped early.
#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq)]
pub enum MicError {
    /// The app may not record ([`permission`] isn't Granted).
    Denied,
    /// No microphone, no platform installed (a host test, iOS for now), or the recorder wouldn't
    /// start.
    Unavailable,
    /// A recording is running already: one at a time.
    Busy,
    /// Anything else, with the platform's words for the log.
    Failed { message: String },
}

impl std::fmt::Display for MicError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            MicError::Denied => f.write_str("the app may not record"),
            MicError::Unavailable => f.write_str("there's no microphone to record from"),
            MicError::Busy => f.write_str("a recording is running already"),
            MicError::Failed { message } => write!(f, "recording failed: {message}"),
        }
    }
}

impl std::error::Error for MicError {}

/// What a recording sends, in order: `Started`, then frames (with `Silenced` whenever that
/// changes), then `Ended` once.
#[derive(Clone, Debug, PartialEq)]
pub enum MicEvent {
    Started { route: MicRoute },
    /// One frame of samples, `frame_samples()` long (the last may be shorter).
    Frame(Vec<i16>),
    /// Whether the system silences this recorder (it reads zeros): see the crate's docs.
    Silenced(bool),
    /// The recording is over: `None` when it was stopped, the error when it couldn't go on.
    Ended(Option<MicError>),
}

/// The native side: twinui-microphone's Kotlin implements it, and installs it at startup.
#[uniffi::export(with_foreign)]
pub trait MicrophonePlatform: Send + Sync {
    /// The permission now; never prompts.
    fn permission(&self) -> MicPermission;
    /// The system's prompt; the answer comes back through [`microphone_permission_answered`].
    fn request_permission(&self);
    /// Starts recording on a thread of the adapter's: [`microphone_started`], then
    /// [`microphone_frame`] per frame until it answers false, then [`microphone_ended`].
    fn start(&self, session: u64, sample_rate: u32, frame_samples: u32, prefer_headset: bool);
    /// Asks the recording to end soon (it ends with [`microphone_ended`]).
    fn stop(&self, session: u64);
}

static PLATFORM: RwLock<Option<Arc<dyn MicrophonePlatform>>> = RwLock::new(None);
type PermissionAnswer = Box<dyn FnOnce(MicPermission) + Send>;
static PERMISSION_ANSWER: Mutex<Option<PermissionAnswer>> = Mutex::new(None);
static NEXT_SESSION: AtomicU64 = AtomicU64::new(1);

/// The running recording, if any: its events go to `events`.
struct Session {
    id: u64,
    events: Sender<MicEvent>,
    stop: Arc<AtomicBool>,
}

static SESSION: Mutex<Option<Session>> = Mutex::new(None);

fn platform() -> Option<Arc<dyn MicrophonePlatform>> {
    PLATFORM.read().unwrap_or_else(PoisonError::into_inner).clone()
}

/// Called by the native adapter at startup, and by tests with a fake.
#[uniffi::export]
pub fn install_microphone_platform(platform: Arc<dyn MicrophonePlatform>) {
    *PLATFORM.write().unwrap_or_else(PoisonError::into_inner) = Some(platform);
}

/// Whether the app may record now. Never prompts. Undetermined with no platform installed.
pub fn permission() -> MicPermission {
    platform().map_or(MicPermission::Undetermined, |p| p.permission())
}

/// Asks for the microphone (the system's prompt) when it hasn't been answered; `answer` gets the
/// permission after, on the UI thread and outside any action, never before this returns. When
/// it's granted already, or Android won't prompt again, it answers that without a prompt. One
/// prompt at a time: a second request while one is showing answers the permission now.
pub fn request_permission(answer: impl FnOnce(MicPermission) + Send + 'static) {
    let Some(platform) = platform() else {
        return twinui::task::on_main(move || answer(MicPermission::Denied));
    };
    let now = platform.permission();
    if now == MicPermission::Granted {
        return twinui::task::on_main(move || answer(now));
    }
    {
        let mut waiting = PERMISSION_ANSWER.lock().unwrap_or_else(PoisonError::into_inner);
        if waiting.is_some() {
            return twinui::task::on_main(move || answer(now));
        }
        *waiting = Some(Box::new(answer));
    }
    platform.request_permission();
}

/// The native adapter, with the permission after the prompt.
#[uniffi::export]
pub fn microphone_permission_answered(permission: MicPermission) {
    let answer = PERMISSION_ANSWER.lock().unwrap_or_else(PoisonError::into_inner).take();
    if let Some(answer) = answer {
        twinui::task::on_main(move || answer(permission));
    }
}

/// A recording in progress. Events arrive on the recorder's thread; read them from any thread
/// with [`MicStream::recv`]. Dropping it stops the recording.
pub struct MicStream {
    id: u64,
    events: Receiver<MicEvent>,
    stop: Arc<AtomicBool>,
    ended: bool,
}

/// Stops a recording from another thread (a press of the assistant button, a timeout).
#[derive(Clone)]
pub struct MicStop {
    id: u64,
    stop: Arc<AtomicBool>,
}

impl MicStop {
    /// The recorder stops within one frame; the stream then ends with `Ended(None)`.
    pub fn stop(&self) {
        if !self.stop.swap(true, Ordering::SeqCst) {
            if let Some(platform) = platform() {
                platform.stop(self.id);
            }
        }
    }
}

impl MicStream {
    /// The next event, waiting for it; `None` once the stream has ended.
    pub fn recv(&mut self) -> Option<MicEvent> {
        if self.ended {
            return None;
        }
        let event = self.events.recv().unwrap_or(MicEvent::Ended(Some(MicError::Failed { message: "the recorder went away".into() })));
        self.ended = matches!(event, MicEvent::Ended(_));
        Some(event)
    }

    /// The next event within `timeout`; `None` when none came (or the stream has ended).
    pub fn recv_timeout(&mut self, timeout: Duration) -> Option<MicEvent> {
        if self.ended {
            return None;
        }
        let event = match self.events.recv_timeout(timeout) {
            Ok(event) => event,
            Err(RecvTimeoutError::Timeout) => return None,
            Err(RecvTimeoutError::Disconnected) => MicEvent::Ended(Some(MicError::Failed { message: "the recorder went away".into() })),
        };
        self.ended = matches!(event, MicEvent::Ended(_));
        Some(event)
    }

    /// A handle that stops this recording from anywhere.
    pub fn stopper(&self) -> MicStop {
        MicStop { id: self.id, stop: self.stop.clone() }
    }

    /// Stops the recording: the remaining frames and `Ended(None)` still arrive.
    pub fn stop(&self) {
        self.stopper().stop();
    }
}

impl Drop for MicStream {
    fn drop(&mut self) {
        self.stop();
        // A recording nobody reads any more mustn't keep the next from starting.
        let mut session = SESSION.lock().unwrap_or_else(PoisonError::into_inner);
        if session.as_ref().is_some_and(|s| s.id == self.id) {
            *session = None;
        }
    }
}

/// Starts recording. The stream's first event is `Started`, or `Ended(Some(error))` when it
/// couldn't start: [`MicError::Denied`] without the permission (this never prompts),
/// [`MicError::Busy`] while another recording runs, [`MicError::Unavailable`] with no platform.
pub fn record(options: MicOptions) -> MicStream {
    let (events, receiver) = channel();
    let id = NEXT_SESSION.fetch_add(1, Ordering::SeqCst);
    let stop = Arc::new(AtomicBool::new(false));
    let stream = MicStream { id, events: receiver, stop: stop.clone(), ended: false };
    let refuse = |error| {
        let _ = events.send(MicEvent::Ended(Some(error)));
    };
    let Some(platform) = platform() else {
        log::warn!("twinui-microphone: no platform installed");
        refuse(MicError::Unavailable);
        return stream;
    };
    if platform.permission() != MicPermission::Granted {
        refuse(MicError::Denied);
        return stream;
    }
    {
        let mut session = SESSION.lock().unwrap_or_else(PoisonError::into_inner);
        if session.is_some() {
            refuse(MicError::Busy);
            return stream;
        }
        *session = Some(Session { id, events: events.clone(), stop });
    }
    platform.start(id, options.sample_rate, options.frame_samples(), options.prefer_headset);
    stream
}

fn send(session: u64, event: MicEvent) -> bool {
    let guard = SESSION.lock().unwrap_or_else(PoisonError::into_inner);
    match guard.as_ref() {
        Some(s) if s.id == session => s.events.send(event).is_ok() && !s.stop.load(Ordering::SeqCst),
        _ => false,
    }
}

/// The native adapter, once the recorder is running.
#[uniffi::export]
pub fn microphone_started(session: u64, route: MicRoute) {
    send(session, MicEvent::Started { route });
}

/// The native adapter, with one frame of little-endian 16-bit samples. Answers whether to keep
/// recording: false once the recording was stopped (or nobody reads it any more).
#[uniffi::export]
pub fn microphone_frame(session: u64, pcm: Vec<u8>) -> bool {
    let samples = pcm.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])).collect();
    send(session, MicEvent::Frame(samples))
}

/// The native adapter, when the system starts or stops silencing the recorder.
#[uniffi::export]
pub fn microphone_silenced(session: u64, silenced: bool) {
    send(session, MicEvent::Silenced(silenced));
}

/// The native adapter, once the recorder has stopped and released the route: `error` when it
/// stopped on its own.
#[uniffi::export]
pub fn microphone_ended(session: u64, error: Option<MicError>) {
    let ended = {
        let mut guard = SESSION.lock().unwrap_or_else(PoisonError::into_inner);
        if guard.as_ref().is_some_and(|s| s.id == session) { guard.take() } else { None }
    };
    if let Some(ended) = ended {
        let _ = ended.events.send(MicEvent::Ended(error));
    }
}

/// A finished recording from [`record_until`].
#[derive(Clone, Debug, PartialEq)]
pub struct Recording {
    pub samples: Vec<i16>,
    pub route: MicRoute,
    /// Whether the system silenced the recorder at any point (`None`: the platform never said).
    pub silenced: Option<bool>,
    /// Whether it ended because `on_frame` said so (false: cancelled, or the recorder stopped).
    pub finished: bool,
}

impl Recording {
    /// The samples as whisper wants them: f32 in [-1, 1).
    pub fn to_f32(&self) -> Vec<f32> {
        pcm16_to_f32(&self.samples)
    }
}

/// 16-bit samples as f32 in [-1, 1).
pub fn pcm16_to_f32(samples: &[i16]) -> Vec<f32> {
    samples.iter().map(|&s| s as f32 / 32768.0).collect()
}

/// Records until `on_frame` answers true (the person has finished talking) or `cancel` is set,
/// then stops and returns everything recorded. Blocks: call it on a worker thread, never the UI
/// thread. `cancel` is read between frames, so it stops within one frame.
pub fn record_until(options: MicOptions, cancel: &AtomicBool, mut on_frame: impl FnMut(&[i16]) -> bool) -> Result<Recording, MicError> {
    let mut stream = record(options.clone());
    let frame = Duration::from_millis(u64::from(options.frame_ms.max(1)));
    let mut recording = Recording { samples: Vec::new(), route: MicRoute::BuiltIn, silenced: None, finished: false };
    let mut stopping = false;
    loop {
        if cancel.load(Ordering::SeqCst) && !stopping {
            stopping = true;
            stream.stop();
        }
        // Wake at least once a frame to see the cancel flag.
        let Some(event) = stream.recv_timeout(frame * 2) else {
            if stream.ended {
                break;
            }
            continue;
        };
        match event {
            MicEvent::Started { route } => recording.route = route,
            MicEvent::Frame(samples) => {
                recording.samples.extend_from_slice(&samples);
                if !stopping && on_frame(&samples) {
                    recording.finished = true;
                    stopping = true;
                    stream.stop();
                }
            }
            MicEvent::Silenced(silenced) => recording.silenced = Some(recording.silenced.unwrap_or(false) || silenced),
            MicEvent::Ended(None) => break,
            MicEvent::Ended(Some(error)) if recording.samples.is_empty() => return Err(error),
            MicEvent::Ended(Some(error)) => {
                log::warn!("twinui-microphone: the recording stopped early: {error}");
                break;
            }
        }
    }
    Ok(recording)
}

/// Lets a test (an app's, or this crate's) see what a session's adapter was asked.
#[doc(hidden)]
pub fn __running_session() -> Option<u64> {
    SESSION.lock().unwrap_or_else(PoisonError::into_inner).as_ref().map(|s| s.id)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The platform is global: one test at a time.
    static SERIAL: Mutex<()> = Mutex::new(());

    /// Records `frames` frames of a rising ramp on a thread of its own, as the adapter does.
    struct Fake {
        permission: Mutex<MicPermission>,
        frames: usize,
        started: Mutex<Vec<(u32, u32, bool)>>,
        silenced_after: Option<usize>,
    }

    impl Fake {
        fn new(frames: usize) -> Arc<Fake> {
            Arc::new(Fake { permission: Mutex::new(MicPermission::Granted), frames, started: Mutex::new(Vec::new()), silenced_after: None })
        }
    }

    impl MicrophonePlatform for Fake {
        fn permission(&self) -> MicPermission {
            *self.permission.lock().unwrap()
        }
        fn request_permission(&self) {
            *self.permission.lock().unwrap() = MicPermission::Granted;
            std::thread::spawn(|| microphone_permission_answered(MicPermission::Granted));
        }
        fn start(&self, session: u64, rate: u32, frame: u32, headset: bool) {
            self.started.lock().unwrap().push((rate, frame, headset));
            let (frames, silenced_after) = (self.frames, self.silenced_after);
            std::thread::spawn(move || {
                microphone_started(session, MicRoute::BluetoothSco);
                for i in 0..frames {
                    if Some(i) == silenced_after {
                        microphone_silenced(session, true);
                    }
                    let pcm: Vec<u8> = (0..frame).flat_map(|s| ((i as u32 * frame + s) as i16).to_le_bytes()).collect();
                    if !microphone_frame(session, pcm) {
                        break;
                    }
                }
                microphone_ended(session, None);
            });
        }
        fn stop(&self, _session: u64) {}
    }

    #[test]
    fn frames_stream_in_order_and_end() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Fake::new(5);
        install_microphone_platform(fake.clone());
        let mut stream = record(MicOptions::default());
        let mut events = Vec::new();
        while let Some(event) = stream.recv() {
            events.push(event);
        }
        assert_eq!(events[0], MicEvent::Started { route: MicRoute::BluetoothSco });
        let samples: Vec<i16> = events.iter().filter_map(|e| if let MicEvent::Frame(f) = e { Some(f.clone()) } else { None }).flatten().collect();
        assert_eq!(samples.len(), 5 * 480);
        assert!(samples.iter().enumerate().all(|(i, &s)| s == i as i16), "little-endian and in order");
        assert_eq!(events.last(), Some(&MicEvent::Ended(None)));
        assert_eq!(*fake.started.lock().unwrap(), [(16_000, 480, true)]);
        assert_eq!(__running_session(), None, "the next recording may start");
    }

    #[test]
    fn record_until_stops_when_on_frame_says_so() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_microphone_platform(Fake::new(1000));
        let cancel = AtomicBool::new(false);
        let mut seen = 0;
        let recording = record_until(MicOptions::default(), &cancel, |_| {
            seen += 1;
            seen == 3
        })
        .unwrap();
        assert!(recording.finished);
        assert_eq!(seen, 3, "no frames reach on_frame after it said stop");
        assert!(recording.samples.len() >= 3 * 480 && recording.samples.len() < 1000 * 480, "the recorder stopped: {}", recording.samples.len());
        assert_eq!(recording.route, MicRoute::BluetoothSco);
        assert_eq!(recording.silenced, None);
        assert_eq!(recording.to_f32()[1], 1.0 / 32768.0);
    }

    #[test]
    fn the_cancel_flag_stops_it() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_microphone_platform(Fake::new(usize::MAX));
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = cancel.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(50));
            flag.store(true, Ordering::SeqCst);
        });
        let recording = record_until(MicOptions::default(), &cancel, |_| false).unwrap();
        assert!(!recording.finished);
        assert_eq!(__running_session(), None);
    }

    #[test]
    fn silencing_is_reported() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Arc::new(Fake { silenced_after: Some(2), ..Arc::into_inner(Fake::new(4)).unwrap() });
        install_microphone_platform(fake);
        let recording = record_until(MicOptions::default(), &AtomicBool::new(false), |_| false).unwrap();
        assert_eq!(recording.silenced, Some(true));
        assert_eq!(recording.samples.len(), 4 * 480);
    }

    #[test]
    fn one_recording_at_a_time() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        install_microphone_platform(Fake::new(usize::MAX));
        let mut first = record(MicOptions::default());
        assert_eq!(first.recv(), Some(MicEvent::Started { route: MicRoute::BluetoothSco }));
        let mut second = record(MicOptions::default());
        assert_eq!(second.recv(), Some(MicEvent::Ended(Some(MicError::Busy))));
        assert_eq!(second.recv(), None);
        drop(first);
        // Dropping the first freed the slot (its adapter thread ends on its own).
        let mut third = record(MicOptions::default());
        assert_eq!(third.recv(), Some(MicEvent::Started { route: MicRoute::BluetoothSco }));
        third.stop();
        while third.recv().is_some() {}
    }

    #[test]
    fn without_the_permission_it_doesnt_start_or_prompt() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        let fake = Fake::new(1);
        *fake.permission.lock().unwrap() = MicPermission::Undetermined;
        install_microphone_platform(fake.clone());
        assert_eq!(record_until(MicOptions::default(), &AtomicBool::new(false), |_| true), Err(MicError::Denied));
        assert!(fake.started.lock().unwrap().is_empty());
        assert_eq!(*fake.permission.lock().unwrap(), MicPermission::Undetermined, "recording never prompts");

        // The app's action asks; the answer comes on the UI thread, after the call returns.
        let got = Arc::new(Mutex::new(None));
        let seen = got.clone();
        request_permission(move |p| *seen.lock().unwrap() = Some(p));
        assert_eq!(*got.lock().unwrap(), None);
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        while got.lock().unwrap().is_none() && std::time::Instant::now() < deadline {
            twinui::task::settle();
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(*got.lock().unwrap(), Some(MicPermission::Granted));
        assert_eq!(permission(), MicPermission::Granted);
    }

    #[test]
    fn no_platform_is_unavailable() {
        let _serial = SERIAL.lock().unwrap_or_else(PoisonError::into_inner);
        *PLATFORM.write().unwrap() = None;
        assert_eq!(record_until(MicOptions::default(), &AtomicBool::new(false), |_| true), Err(MicError::Unavailable));
        assert_eq!(permission(), MicPermission::Undetermined);
    }

    #[test]
    fn frame_sizes() {
        assert_eq!(MicOptions::default().frame_samples(), 480);
        assert_eq!(MicOptions { sample_rate: 44_100, frame_ms: 20, prefer_headset: false }.frame_samples(), 882);
    }
}
