#!/usr/bin/env bash
# The arm64 Android library's size with each candidate, against the baseline (no catalog).
# The release profile as asked: opt-level z, fat LTO, one codegen unit, symbols stripped, panic=abort.
# From the repo root: CATALOG_JSON=<locales> CATALOG_FTL=<ftl> docs/spikes/translations/measure/measure.sh
set -euo pipefail
here="$(cd "$(dirname "$0")" && pwd)"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-/tmp/i18n-spike/target-android}"
export CARGO_PROFILE_RELEASE_OPT_LEVEL=z CARGO_PROFILE_RELEASE_LTO=fat CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
export ANDROID_NDK_HOME="${ANDROID_NDK_HOME:-$(ls -d ~/.local/share/mise/installs/android-sdk/23.0/ndk/* | tail -1)}"
so="$CARGO_TARGET_DIR/aarch64-linux-android/release/libi18n_size.so"
base=0
for features in "" json fluent json,fluent intl-pluralrules icu-plurals icu-mf icu-decimal; do
  cargo ndk -t arm64-v8a --platform 26 build --release --quiet --manifest-path "$here/Cargo.toml" --lib ${features:+--features "$features"} 2>/dev/null
  size=$(stat -c %s "$so")
  [ -z "$features" ] && base=$size
  printf '%-18s %9d bytes  +%7.1f KB\n' "${features:-baseline}" "$size" "$(awk "BEGIN{print ($size-$base)/1024}")"
done
