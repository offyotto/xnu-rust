#!/bin/sh
# Instrument both Rust and the actual native source variants, not a mock allocator.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
export RUSTC_BOOTSTRAP=1
export RUSTFLAGS='-Zsanitizer=address'
export CFLAGS='-fsanitize=address -fno-omit-frame-pointer'
export CC=clang
export ASAN_OPTIONS=detect_leaks=0
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$root/rust-xnu/target/logmem-asan}"
cargo test --manifest-path "$root/rust-xnu/Cargo.toml" -p xnu-logmem-abi \
  --features c-reference --target x86_64-unknown-linux-gnu
