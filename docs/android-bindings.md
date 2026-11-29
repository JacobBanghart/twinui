# Android bindings: JNA or JNI

Kotlin reaches an app's Rust through UniFFI's generated bindings. twinui generates one of two
kinds, per app:

```toml
# twinui.toml
[android]
bindings = "jni"   # or "jna", the default
```

`TWINUI_ANDROID_BINDINGS=jna|jni` in the environment overrides it for one command (to try an app,
or every example, on the other kind without editing it). iOS is the same either way.

| | `jna` (default) | `jni` |
|---|---|---|
| Generator | UniFFI's Kotlin bindings, from the built library's metadata | `uniffi-bindgen-kotlin-jni` (experimental upstream), from the crates' Rust sources |
| A call into Rust | through JNA: a `Native.register` of every function of a component the first time the app uses it | an `external` function bound by `System.loadLibrary`, nothing registered at launch |
| Rust calling Kotlin (a capability's platform, an observer) | JNA callbacks; a Rust thread is attached and detached on every call | JNI, with the class and method found once and kept |
| What the APK carries | JNA (`libjnidispatch.so` and its classes), R8 rules for its reflection | neither; R8 keeps the classes Rust finds by name |
| The app's library | the app crate's cdylib | the same cdylib, with the JNI scaffolding (`Java_…` functions) compiled into it |

What each costs (per call, startup, size, memory) was measured on the `uniffi-jni` branch
(docs/spikes/uniffi-jni.md there): JNI starts ~16 ms sooner and its string calls and callbacks are
30–150× cheaper; lists of 100+ records cross ~25% slower.

## What JNI asks of an app

The JNI generator parses the crates' sources rather than reading the compiled library, so:

- **Exports are written out, or come from `screen!`.** An item a macro or a build script makes
  (`include!(concat!(env!("OUT_DIR"), …))`, a `macro_rules!` that writes a `#[uniffi::export]`)
  isn't seen; the build fails naming the type it couldn't find. `screen!` is the exception: the
  CLI expands every `screen!` for the generator (target/twinui/<app>/jni/expanded/). A build script
  that generates a UniFFI type writes it into `src/` instead (ignored by git) and the crate declares
  it as a module.
- **The app crate depends on every UniFFI crate in it directly**: the scaffolding names their
  types, and it's compiled in the app crate. Capability crates the app uses are direct
  dependencies already; the CLI names any that isn't.
- **Each exported item is `pub`.** Modules may be private (`mod contacts;`): the scaffolding is
  inside the crate.

## How it's built

`twinui build android` with JNI bindings:

1. builds the host library, as always;
2. runs the JNI generator on the app crate (with its `screen!`s expanded) and every UniFFI crate
   under it, writing the Kotlin bindings into the `:bindings` module and the Rust scaffolding to
   target/twinui/<app>/jni/scaffolding.rs. Every crate's bindings load the app's library,
   whatever its uniffi.toml's `cdylib_name`;
3. builds the app's library with `TWINUI_JNI_SCAFFOLDING` naming that file; the app's root
   `screen!` (twinui.toml's `root`) includes it. The scaffolding's runtime comes through `twinui`,
   which also finds the app's classes from threads Rust started (the generator's runtime 0.33.0
   can't: a capability answering from a Rust thread would panic);
4. writes the Gradle project without JNA, with R8 rules for what Rust finds by name.
