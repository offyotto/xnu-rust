#!/bin/sh
# Both Rust and all original/actual native source variants are instrumented.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
export RUSTC_BOOTSTRAP=1
export RUSTFLAGS='-Zsanitizer=address'
export CFLAGS='-fsanitize=address -fno-omit-frame-pointer'
export CC=clang
export ASAN_OPTIONS=detect_leaks=0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/rust-xnu/target/kext-version-asan}"
cargo test --manifest-path "$root/rust-xnu/Cargo.toml" -p xnu-libkern \
  --features kext-version-native-tests --target x86_64-unknown-linux-gnu
