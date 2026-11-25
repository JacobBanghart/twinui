//! For the JNI bindings' scaffolding (`[android] bindings = "jni"`; twinui-cli's jni.rs), which
//! the CLI points here instead of at two parts of the generator's runtime:
//!
//! - [`CachedStaticMethod`]: the Kotlin functions Rust calls (a record's lift, a callback's
//!   dispatch), found once and kept. The runtime's finds the class with `FindClass` on whichever
//!   thread first calls it, and on a thread Rust started (a capability's answer, an HTTP
//!   response) Android's `FindClass` searches the system class loader, which hasn't the app's
//!   classes: the call panics with "Class not found". This one asks the app's class loader then.
//! - [`on_load`]: the scaffolding's `JNI_OnLoad` calls it, on `System.loadLibrary`'s thread, to
//!   keep that class loader.

use std::ffi::{CStr, CString, c_void};
use std::ptr::null_mut;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicPtr, Ordering};

use uniffi_bindgen_kotlin_jni_runtime::{
    _jmethodID, _jobject, JNI_OK, JNI_VERSION_1_6, JNIEnv, JavaVM, jboolean, jbyte, jclass, jdouble, jfloat, jint, jlong, jmethodID, jobject,
    jshort, jthrowable, jvalue,
};

/// The app's class loader (a global reference) and its `loadClass`.
static LOADER: AtomicPtr<_jobject> = AtomicPtr::new(null_mut());
static LOAD_CLASS: AtomicPtr<_jmethodID> = AtomicPtr::new(null_mut());

/// Keeps the class loader of the bindings' shared class (`uniffi.UniffiKt`): the app's.
///
/// # Safety
///
/// `vm` is the JavaVM `JNI_OnLoad` was given, on the thread that loads the library.
pub unsafe fn on_load(vm: *mut JavaVM) {
    unsafe {
        let mut env: *mut JNIEnv = null_mut();
        if ((**vm).v1_4.GetEnv)(vm, &mut env as *mut *mut JNIEnv as *mut *mut c_void, JNI_VERSION_1_6) != JNI_OK || env.is_null() {
            return;
        }
        let e = &(**env).v1_4;
        let shared = (e.FindClass)(env, c"uniffi/UniffiKt".as_ptr());
        if shared.is_null() {
            (e.ExceptionClear)(env);
            return;
        }
        let class_class = (e.GetObjectClass)(env, shared);
        let get_loader = (e.GetMethodID)(env, class_class, c"getClassLoader".as_ptr(), c"()Ljava/lang/ClassLoader;".as_ptr());
        let loader_class = (e.FindClass)(env, c"java/lang/ClassLoader".as_ptr());
        if get_loader.is_null() || loader_class.is_null() {
            (e.ExceptionClear)(env);
            return;
        }
        let load_class = (e.GetMethodID)(env, loader_class, c"loadClass".as_ptr(), c"(Ljava/lang/String;)Ljava/lang/Class;".as_ptr());
        let loader = (e.CallObjectMethodA)(env, shared, get_loader, [].as_ptr());
        if (e.ExceptionCheck)(env) || loader.is_null() || load_class.is_null() {
            (e.ExceptionClear)(env);
            return;
        }
        LOAD_CLASS.store(load_class, Ordering::Release);
        LOADER.store((e.NewGlobalRef)(env, loader), Ordering::Release);
        for local in [shared, class_class, loader_class, loader] {
            (e.DeleteLocalRef)(env, local);
        }
    }
}

/// `FindClass`, then the app's class loader (a thread Rust started); null with no exception
/// pending if neither has it.
unsafe fn find_class(env: *mut JNIEnv, name: &CStr) -> jclass {
    unsafe {
        let e = &(**env).v1_4;
        let class = (e.FindClass)(env, name.as_ptr());
        if !class.is_null() {
            return class;
        }
        (e.ExceptionClear)(env);
        let (loader, load_class) = (LOADER.load(Ordering::Acquire), LOAD_CLASS.load(Ordering::Acquire));
        if loader.is_null() || load_class.is_null() {
            return null_mut();
        }
        let Ok(dotted) = CString::new(name.to_string_lossy().replace('/', ".")) else { return null_mut() };
        let string = (e.NewStringUTF)(env, dotted.as_ptr());
        let class = (e.CallObjectMethodA)(env, loader, load_class, [jvalue { l: string }].as_ptr());
        (e.DeleteLocalRef)(env, string);
        if (e.ExceptionCheck)(env) {
            (e.ExceptionClear)(env);
            return null_mut();
        }
        class
    }
}

/// A static Kotlin method Rust calls, found on first use (see the module's doc); the same calls
/// as the runtime's.
pub struct CachedStaticMethod {
    found: OnceLock<(jclass, jmethodID)>,
    class: &'static CStr,
    method: &'static CStr,
    signature: &'static CStr,
}

// A global reference and a method ID are good on any thread.
unsafe impl Sync for CachedStaticMethod {}
unsafe impl Send for CachedStaticMethod {}

impl CachedStaticMethod {
    pub const fn new(class: &'static CStr, method: &'static CStr, signature: &'static CStr) -> Self {
        Self { found: OnceLock::new(), class, method, signature }
    }

    /// The class (a global reference) and the method.
    ///
    /// # Safety
    ///
    /// `env` is the current thread's.
    pub unsafe fn get(&self, env: *mut JNIEnv) -> (jclass, jmethodID) {
        unsafe {
            *self.found.get_or_init(|| {
                let e = &(**env).v1_4;
                let class = find_class(env, self.class);
                if class.is_null() {
                    panic!("Class not found: {}", self.class.to_string_lossy());
                }
                let method = (e.GetStaticMethodID)(env, class, self.method.as_ptr(), self.signature.as_ptr());
                if method.is_null() {
                    panic!("Static method not found: {} {}", self.class.to_string_lossy(), self.method.to_string_lossy());
                }
                let global = (e.NewGlobalRef)(env, class);
                (e.DeleteLocalRef)(env, class);
                (global, method)
            })
        }
    }
}

macro_rules! calls {
    ($($name:ident $call:ident -> $ty:ty;)*) => {
        impl CachedStaticMethod {
            $(
                /// Calls the method; its exception, if it threw one.
                ///
                /// # Safety
                ///
                /// `env` is the current thread's, and the method returns this type and takes
                /// these arguments.
                pub unsafe fn $name<const N: usize>(&self, env: *mut JNIEnv, args: [jvalue; N]) -> Result<$ty, jthrowable> {
                    unsafe {
                        let (class, method) = self.get(env);
                        let value = ((**env).v1_4.$call)(env, class, method, args.as_ptr());
                        let thrown = ((**env).v1_4.ExceptionOccurred)(env);
                        if thrown.is_null() { Ok(value) } else { Err(thrown) }
                    }
                }
            )*
        }
    };
}

calls! {
    call_void CallStaticVoidMethodA -> ();
    call_object CallStaticObjectMethodA -> jobject;
    call_boolean CallStaticBooleanMethodA -> jboolean;
    call_byte CallStaticByteMethodA -> jbyte;
    call_short CallStaticShortMethodA -> jshort;
    call_int CallStaticIntMethodA -> jint;
    call_long CallStaticLongMethodA -> jlong;
    call_float CallStaticFloatMethodA -> jfloat;
    call_double CallStaticDoubleMethodA -> jdouble;
}
