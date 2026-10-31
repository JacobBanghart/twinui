#!/usr/bin/env bash
# Builds the Notes crate for iOS (device and simulator) and writes the Swift the app compiles
# into Generated/: UniFFI's bindings (Swift/, include/) and twinui-gen's screens and runtime.
# Run it once before `xcodegen generate`; the Xcode build runs it again, so Rust changes are
# always picked up. macOS only.
set -euo pipefail
[ "$(uname -s)" = Darwin ] || { echo "iOS builds need macOS" >&2; exit 2; }
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/../../.." && pwd)"
# Matches the deployment target in project.yml.
export IPHONEOS_DEPLOYMENT_TARGET=17.0
# Xcode runs build phases with its own SDK and toolchain variables; cargo must see the host's.
unset SDKROOT TOOLCHAINS LD_LIBRARY_PATH DYLD_LIBRARY_PATH
cd "$root"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
for target in aarch64-apple-ios aarch64-apple-ios-sim; do
  # --crate-type here, so the package's cdylib (for Android) isn't built for iOS.
  cargo rustc -p notes-core --lib --release --target "$target" --crate-type staticlib >&2
done
cargo build -p uniffi-bindgen -p twinui-gen >&2

tmp="$(mktemp -d "${TMPDIR:-/tmp}/twinui-ios.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
mkdir -p "$tmp/out/Swift" "$tmp/out/include"
# Library mode: the bindings come from the metadata UniFFI's macros left in the library.
(cd examples/notes/core && "$target_dir/debug/uniffi-bindgen" generate --language swift \
  --library "$target_dir/aarch64-apple-ios-sim/release/libnotes_core.a" --out-dir "$tmp/uniffi" >&2)
cp "$tmp"/uniffi/*.swift "$tmp/out/Swift/"
cp "$tmp"/uniffi/*.h "$tmp/out/include/"
# Clang only reads a module map under this name.
cp "$tmp"/uniffi/*.modulemap "$tmp/out/include/module.modulemap"
"$target_dir/debug/twinui-gen" --src examples/notes/core/src --swift "$tmp/out/Swift"
# Only what changed, so a build that changed no Rust doesn't recompile the Swift.
mkdir -p "$here/Generated"
rsync -a --checksum --delete "$tmp/out/" "$here/Generated/"
