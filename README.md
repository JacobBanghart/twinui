# twinui

Write a mobile screen once in Rust (its state, its actions and its layout) and ship it as
**SwiftUI on iOS** and **Jetpack Compose on Android**, with **wgpu canvases** wherever the UI
wants custom GPU drawing. The widgets are the platform's own, so text input, accessibility,
scroll physics and the design language come from the OS instead of being re-implemented.

A prototype: one example screen, a small widget set.

```rust
twinui::screen! {
    pub struct Notes { draft: String, notes: Vec<String>, paused: bool }

    impl Notes {
        fn add(&mut self) { … }
        fn remove(&mut self, index: u32) { … }
        fn summary(&self) -> String { … }
        pub fn orbit_uniforms(&self) -> [f32; 4] { … }
    }

    view {
        Column(spacing: 12, padding: 16) {
            Row(spacing: 8) {
                TextField(draft, placeholder: "New note", on_submit: add)
                Button("Add", action: add)
            }
            Canvas(shader: "shaders/orbits.wgsl", uniforms: orbit_uniforms, height: 200,
                   label: "Orbit visualization", value: summary)
            Toggle("Pause orbits", bind: paused)
            List(notes) |note, index| {
                Text(note)
                Button("✕", action: remove(index), style: plain, label: "Delete note")
            }
        }
    }
}
```

## How it works

```
examples/notes/core/src/lib.rs ── screen! { struct, impl, view }
        │
        ├─ cargo build ── twinui-macros (proc macro, compile time)
        │      checks names, types, actions and the WGSL shader (naga), then expands to:
        │      • the struct + impl as written
        │      • NotesModel: a UniFFI object that owns the state behind a mutex, with getters,
        │        setters for bound inputs, the actions, and an observer it notifies after
        │        every change
        │      • NotesCanvas0: a UniFFI object wrapping twinui::canvas::ShaderCanvas (wgpu)
        │
        ├─ uniffi-bindgen ── Kotlin (JNA) and Swift bindings for those objects
        │
        └─ twinui-gen ── the same checker, then:
               • NotesScreen.kt: a NotesStore (Compose snapshot state) + @Composable NotesScreen
               • NotesScreen.swift: an @Observable NotesStore + SwiftUI NotesScreen
               • TwinRuntime.kt / .swift: TwinCanvas (TextureView / CAMetalLayer view) that
                 hands its native surface to Rust and drives a frame per display refresh
```

Rust owns the state. The native store mirrors it: an input calls the setter, Rust mutates and
notifies, and the store re-reads, all synchronously on the UI thread, so a TextField keeps its
IME composition. Because the state lives in Rust and not in an Activity or a View, it
survives Android's Activity recreation (rotation) unchanged.

The parser and checker live in one crate (`twinui-dsl`), used by both the proc macro and
`twinui-gen`, so the Rust, Swift and Kotlin always come from the same checked tree.

### Compile-time checks

Mistakes are rustc errors at the right span:

```
error: no field `drfat` on the screen's struct (available: draft)
51 |                 TextField(drfat, placeholder: "New note", on_submit: add)
   |                           ^^^^^
error: shaders/orbits.wgsl: error: invalid field accessor `usr`
error: Canvas needs `label: "…"`: it's what VoiceOver and TalkBack read
```

The checker also covers type mismatches, actions that don't take `&mut self`, indexed actions
used outside a List, unknown elements and arguments, and generated-name collisions.

### Elements

| Element | Arguments | SwiftUI | Compose |
|---|---|---|---|
| `Column` | `spacing`, `padding` | `VStack` | `Column` |
| `Row` | `spacing` | `HStack` | `Row` |
| `Text` | `"literal"` or a String binding; `style: title\|headline\|body\|caption` | `Text` | `Text` |
| `TextField` | String field; `placeholder`, `on_submit: action` | `TextField` | `OutlinedTextField` |
| `Button` | `"title"`; `action: f` or `f(index)`; `style: prominent\|plain\|destructive`; `label` | `Button` | `Button` / `TextButton` |
| `Toggle` | `"title"`; `bind: bool_field` | `Toggle` | toggleable `Row` + `Switch` |
| `List` | `Vec<String>` field; `\|item, index\|`; a row | `List` + `ForEach` | `LazyColumn` |
| `Canvas` | `shader`, `uniforms`, `height`, `label` (required), `value` | `TwinCanvas` | `TwinCanvas` |
| `Spacer` | | `Spacer` | `Spacer` |

A binding is a field, a `&self -> String` method, or a List item. Actions are
`fn(&mut self)` or `fn(&mut self, index: u32)`.

Canvas shaders get a prelude (`crates/twinui-dsl/src/prelude.wgsl`) with
`twin.resolution`, `twin.time` and `twin.user` (the `uniforms` method's `[f32; 4]`, read every
frame), and supply `fs_main`.

## Layout

| Path | What |
|---|---|
| `crates/twinui-dsl` | parser, checker, Rust/Swift/Kotlin emitters; golden and error tests |
| `crates/twinui-macros` | the `screen!` proc macro |
| `crates/twinui` | runtime: `ShaderCanvas` (wgpu: Vulkan → GLES on Android, Metal on iOS) and the Android JNI surface hook |
| `crates/twinui-gen` | CLI that writes the SwiftUI/Compose; `runtime/` holds the native runtime files |
| `crates/uniffi-bindgen` | UniFFI's bindings generator |
| `examples/notes/core` | the Notes screen (Rust) and its tests |
| `examples/notes/android` | Gradle app; builds the crate with cargo-ndk and generates the Kotlin |
| `examples/notes/ios` | XcodeGen app; `build-rust.sh` builds the staticlib and generates the Swift |

## Running

Tools come from `mise.toml` (Rust with the mobile targets, Java 17, Android SDK, cargo-ndk).

```sh
mise exec -- cargo test --workspace     # DSL goldens, compile-error cases, model behaviour
TWINUI_BLESS=1 mise exec -- cargo test -p twinui-dsl   # accept an intended codegen change

cd examples/notes/android
mise exec -- ./gradlew :app:assembleDebug -Ptwinui.abis=x86_64   # emulator-only; default adds arm64-v8a

cd examples/notes/ios            # on a Mac
./build-rust.sh && xcodegen generate && open TwinuiNotes.xcodeproj
```

## Status (2026-10-30)

Verified on an Android 16 (API 36) emulator: the generated Compose screen runs; typing, adding,
deleting, Clear and Pause all go through Rust; the wgpu canvas renders over Vulkan, clipped to
rounded corners; the TalkBack tree has the canvas label, the row "Delete note" labels and the
switch state; state survives rotation, and the canvas detaches and re-attaches cleanly; nothing
renders in the background.

Not yet:

- **iOS is unbuilt.** The Swift is generated and checked against UniFFI's generated API, but has
  not been compiled: the Mac was offline.
- The root Column doesn't scroll: in landscape the list gets no space.
- Canvases render every frame, even when paused and unchanged; they should render on demand.
- A change re-reads every bound value; per-field notifications would scale better.
- A canvas is one accessibility node (label + value); interactive canvases would need
  AccessKit-style virtual nodes.
- Bindings are String, bool, i32, f64, `Vec<String>` only; no records, navigation, images or
  platform APIs (keychain etc.) yet.
- Debug builds only: release needs R8 keep rules for JNA.
