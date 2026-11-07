//! The app's `log` lines on iOS: NSLog, so they're in Xcode's console and the phone's log, as
//! logcat has them under "twinui" on Android. A panic's one line (decision D10b) goes the same way.

use std::ffi::c_void;
use std::sync::Once;

type CFStringRef = *const c_void;
const UTF8: u32 = 0x0800_0100;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFStringCreateWithBytes(allocator: *const c_void, bytes: *const u8, length: isize, encoding: u32, external: u8) -> CFStringRef;
    fn CFRelease(string: CFStringRef);
}

#[link(name = "Foundation", kind = "framework")]
unsafe extern "C" {
    fn NSLog(format: CFStringRef, ...);
}

fn string(text: &str) -> CFStringRef {
    unsafe { CFStringCreateWithBytes(std::ptr::null(), text.as_ptr(), text.len() as isize, UTF8, 0) }
}

struct Logger;

impl log::Log for Logger {
    fn enabled(&self, metadata: &log::Metadata) -> bool {
        metadata.level() <= log::Level::Info
    }

    fn log(&self, record: &log::Record) {
        if !self.enabled(record.metadata()) {
            return;
        }
        let (format, line) = (string("%@"), string(&format!("twinui: {}", record.args())));
        unsafe {
            NSLog(format, line);
            CFRelease(line);
            CFRelease(format);
        }
    }

    fn flush(&self) {}
}

pub fn install() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        if log::set_logger(&Logger).is_ok() {
            log::set_max_level(log::LevelFilter::Info);
        }
    });
}
