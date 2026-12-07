//! What one crossing between Kotlin/Swift and Rust costs, apart from what it carries
//! (docs/spikes/ffi-cost.md). The native side (`FfiBench` in android/kotlin and ios/) times loops
//! of these calls; this side does as little as it can, so the time is the crossing's:
//!
//! - Kotlin/Swift → Rust: an empty call, two ints, a String out, a String in, one record, a list of
//!   n records, a method on an object, and (Android) the same int call through raw JNI.
//! - Rust → Kotlin/Swift: a foreign trait's method called n times from the calling thread, from a
//!   Rust thread of its own, and once each from n new Rust threads.
//!
//! Rows come from a table made once, so a call clones (as `model.rows()` does) but never formats.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

use crate::Row;

const MAX_ROWS: u32 = 10_000;
/// 32 ASCII characters: a short label's worth.
const LABEL: &str = "a label of exactly 32 characters";

fn table() -> &'static [Row] {
    static TABLE: OnceLock<Vec<Row>> = OnceLock::new();
    TABLE.get_or_init(|| crate::bench::rows(0, MAX_ROWS))
}

/// Builds the row table, so the first timed call doesn't.
#[uniffi::export]
pub fn ffi_prepare() -> u32 {
    table().len() as u32
}

#[uniffi::export]
pub fn ffi_noop() {}

#[uniffi::export]
pub fn ffi_add(a: u32, b: u32) -> u32 {
    a.wrapping_add(b)
}

#[uniffi::export]
pub fn ffi_label() -> String {
    LABEL.to_owned()
}

#[uniffi::export]
pub fn ffi_take_label(label: String) -> u32 {
    label.len() as u32
}

/// One row (five ~30-character strings and a bool), cloned.
#[uniffi::export]
pub fn ffi_row(index: u32) -> Row {
    table()[(index % MAX_ROWS) as usize].clone()
}

/// The first `n` rows, cloned: what a store's `model.rows()` re-read costs.
#[uniffi::export]
pub fn ffi_rows(n: u32) -> Vec<Row> {
    table()[..n.min(MAX_ROWS) as usize].to_vec()
}

/// The Rust half of `ffi_rows(n)` alone, `reps` times: clone + UniFFI-lower, buffer freed, no
/// crossing. Returns the median nanoseconds, so the native side can subtract it.
#[uniffi::export]
pub fn ffi_rows_rust_ns(n: u32, reps: u32) -> u64 {
    let mut samples: Vec<u64> = (0..reps.max(1))
        .map(|_| {
            let start = Instant::now();
            let buffer = <Vec<Row> as uniffi::Lower<crate::UniFfiTag>>::lower(ffi_rows(n));
            let elapsed = start.elapsed().as_nanos() as u64;
            drop(buffer.destroy_into_vec());
            elapsed
        })
        .collect();
    samples.sort_unstable();
    samples[samples.len() / 2]
}

/// An object, for what a method call costs (the handle is cloned for each call).
#[derive(uniffi::Object, Default)]
pub struct FfiCounter {
    count: AtomicU32,
}

#[uniffi::export]
impl FfiCounter {
    #[uniffi::constructor]
    pub fn new() -> Arc<Self> {
        Arc::default()
    }

    pub fn bump(&self) -> u32 {
        self.count.fetch_add(1, Ordering::Relaxed) + 1
    }
}

/// The native side's end of a callback: what Rust calling into Kotlin or Swift costs.
#[uniffi::export(with_foreign)]
pub trait FfiSink: Send + Sync {
    fn ping(&self, n: u32);
    fn label(&self, label: String);
}

/// Calls `sink.ping` `n` times on this (the caller's) thread; returns the nanoseconds it took.
#[uniffi::export]
pub fn ffi_drive(sink: Arc<dyn FfiSink>, n: u32) -> u64 {
    let start = Instant::now();
    for i in 0..n {
        sink.ping(i);
    }
    start.elapsed().as_nanos() as u64
}

/// Calls `sink.label` `n` times on this thread; returns the nanoseconds it took.
#[uniffi::export]
pub fn ffi_drive_label(sink: Arc<dyn FfiSink>, n: u32) -> u64 {
    let start = Instant::now();
    for _ in 0..n {
        sink.label(LABEL.to_owned());
    }
    start.elapsed().as_nanos() as u64
}

/// Calls `sink.ping` `n` times from one Rust thread of its own (not the JVM's); returns the
/// nanoseconds the calls took on that thread.
#[uniffi::export]
pub fn ffi_drive_thread(sink: Arc<dyn FfiSink>, n: u32) -> u64 {
    std::thread::spawn(move || ffi_drive(sink, n)).join().unwrap_or(0)
}

/// A capability's shape (twinui-links, twinui-http): Rust asks the platform through a foreign
/// trait, and the platform answers by calling back into Rust (`ffi_answer`), as an adapter's
/// `…Finished` call does.
#[uniffi::export(with_foreign)]
pub trait FfiAsker: Send + Sync {
    fn ask(&self, id: u32);
}

static ANSWERED: AtomicU32 = AtomicU32::new(0);

/// The platform's answer to `FfiAsker::ask`.
#[uniffi::export]
pub fn ffi_answer(id: u32) {
    ANSWERED.store(id, Ordering::Release);
}

/// `n` round trips from a Rust thread of its own: ask, and the answer back in Rust; returns the
/// nanoseconds they took on that thread.
#[uniffi::export]
pub fn ffi_round_trips(asker: Arc<dyn FfiAsker>, n: u32) -> u64 {
    std::thread::spawn(move || {
        let start = Instant::now();
        for i in 1..=n {
            asker.ask(i);
            assert_eq!(ANSWERED.load(Ordering::Acquire), i, "the platform didn't answer");
        }
        start.elapsed().as_nanos() as u64
    })
    .join()
    .unwrap_or(0)
}

/// `n` new Rust threads in turn, each calling `sink.ping` once; returns the median nanoseconds
/// of that one call (a thread's first call into the JVM).
#[uniffi::export]
pub fn ffi_drive_new_threads(sink: Arc<dyn FfiSink>, n: u32) -> u64 {
    let mut samples: Vec<u64> = (0..n.max(1))
        .map(|i| {
            let sink = sink.clone();
            std::thread::spawn(move || {
                let start = Instant::now();
                sink.ping(i);
                start.elapsed().as_nanos() as u64
            })
            .join()
            .unwrap_or(0)
        })
        .collect();
    samples.sort_unstable();
    samples[samples.len() / 2]
}

/// The floor: the same work as `ffi_add` through a hand-written JNI native method, which is what
/// a JNI-based binding would do instead of JNA (`FfiJni.add` in android/kotlin).
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "system" fn Java_dev_twinui_biglist_FfiJni_add(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    a: i32,
    b: i32,
) -> i32 {
    a.wrapping_add(b)
}

/// Hand-written JNI floors for calls that carry data: a String out, a String in, and a row's five
/// Strings (an `Object[]` the Kotlin side makes a `Row` from). A JNI-based binding can't beat these.
#[cfg(target_os = "android")]
mod jni_floor {
    use jni_sys::{jboolean, jclass, jint, jlong, jmethodID, jobject, jobjectArray, jsize, jstring, jvalue, JNIEnv, JavaVM};
    use std::ffi::CString;
    use std::sync::OnceLock;

    fn label_c() -> &'static CString {
        static LABEL_C: OnceLock<CString> = OnceLock::new();
        LABEL_C.get_or_init(|| CString::new(super::LABEL).unwrap())
    }

    fn string_class(env: *mut JNIEnv) -> jclass {
        static CLASS: OnceLock<usize> = OnceLock::new();
        *CLASS.get_or_init(|| unsafe {
            let local = ((**env).v1_1.FindClass)(env, c"java/lang/String".as_ptr());
            ((**env).v1_1.NewGlobalRef)(env, local) as usize
        }) as jclass
    }

    fn new_string(env: *mut JNIEnv, s: &str) -> jstring {
        // Modified UTF-8 equals UTF-8 for these rows (no NULs, no characters outside the BMP).
        let c = CString::new(s).unwrap();
        unsafe { ((**env).v1_1.NewStringUTF)(env, c.as_ptr()) }
    }

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_dev_twinui_biglist_FfiJni_label(env: *mut JNIEnv, _class: jclass) -> jstring {
        unsafe { ((**env).v1_1.NewStringUTF)(env, label_c().as_ptr()) }
    }

    /// Copies the String into Rust (as a UniFFI String argument does) and returns its length.
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_dev_twinui_biglist_FfiJni_takeLabel(env: *mut JNIEnv, _class: jclass, s: jstring) -> jint {
        unsafe {
            let chars = ((**env).v1_1.GetStringLength)(env, s);
            let bytes = ((**env).v1_1.GetStringUTFLength)(env, s);
            let mut buf = vec![0u8; bytes as usize + 1];
            ((**env).v1_2.GetStringUTFRegion)(env, s, 0, chars, buf.as_mut_ptr().cast());
            buf.truncate(bytes as usize);
            String::from_utf8_unchecked(buf).len() as jint
        }
    }

    /// Row `index`'s id, title, subtitle, author and stamp, and "1" when done.
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_dev_twinui_biglist_FfiJni_rowStrings(env: *mut JNIEnv, _class: jclass, index: jint) -> jobjectArray {
        let row = super::ffi_row(index as u32);
        let fields = [&row.id, &row.title, &row.subtitle, &row.author, &row.stamp];
        unsafe {
            let array = ((**env).v1_1.NewObjectArray)(env, 6 as jsize, string_class(env), std::ptr::null_mut());
            for (i, field) in fields.iter().enumerate() {
                let s = new_string(env, field);
                ((**env).v1_1.SetObjectArrayElement)(env, array, i as jsize, s);
                ((**env).v1_1.DeleteLocalRef)(env, s);
            }
            let done = new_string(env, if row.done { "1" } else { "0" });
            ((**env).v1_1.SetObjectArrayElement)(env, array, 5, done);
            ((**env).v1_1.DeleteLocalRef)(env, done);
            array
        }
    }

    /// Rust calling `sink.ping(int)` `n` times through JNI: on this (the JVM's) thread, or on a
    /// Rust thread attached once (as a JNI binding would keep it). Returns the nanoseconds taken.
    #[unsafe(no_mangle)]
    pub extern "system" fn Java_dev_twinui_biglist_FfiJni_drive(env: *mut JNIEnv, _class: jclass, sink: jobject, n: jint, rust_thread: jboolean) -> jlong {
        unsafe {
            let class = ((**env).v1_1.GetObjectClass)(env, sink);
            let ping = ((**env).v1_1.GetMethodID)(env, class, c"ping".as_ptr(), c"(I)V".as_ptr());
            let run = move |env: *mut JNIEnv, sink: jobject, ping: jmethodID| {
                let start = std::time::Instant::now();
                for i in 0..n {
                    ((**env).v1_1.CallVoidMethodA)(env, sink, ping, &jvalue { i });
                }
                start.elapsed().as_nanos() as jlong
            };
            if !rust_thread {
                return run(env, sink, ping);
            }
            let mut vm: *mut JavaVM = std::ptr::null_mut();
            ((**env).v1_1.GetJavaVM)(env, &mut vm);
            let global = ((**env).v1_1.NewGlobalRef)(env, sink);
            let (vm_u, global_u, ping_u) = (vm as usize, global as usize, ping as usize);
            let elapsed = std::thread::spawn(move || {
                let vm = vm_u as *mut JavaVM;
                let mut thread_env: *mut std::ffi::c_void = std::ptr::null_mut();
                ((**vm).v1_1.AttachCurrentThread)(vm, &mut thread_env, std::ptr::null_mut());
                let elapsed = run(thread_env.cast(), global_u as jobject, ping_u as jmethodID);
                ((**vm).v1_1.DetachCurrentThread)(vm);
                elapsed
            })
            .join()
            .unwrap_or(0);
            ((**env).v1_1.DeleteGlobalRef)(env, global);
            elapsed
        }
    }
}
