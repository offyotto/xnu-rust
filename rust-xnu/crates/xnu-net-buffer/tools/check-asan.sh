#!/bin/sh
# Actual C entry excerpts/native adapters and Rust both instrumented.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
root=$(CDPATH= cd -- "$here/../../.." && pwd)
export CC=clang
export CFLAGS='-fsanitize=address -fno-omit-frame-pointer'
export RUSTC_BOOTSTRAP=1
export RUSTFLAGS='-Z sanitizer=address -C force-frame-pointers=yes'
export CARGO_TARGET_DIR="${XNU24_ASAN_TARGET:-/tmp/xnu24-asan-target}"
# LeakSanitizer requires ptrace unavailable in this container. No leak claim.
export ASAN_OPTIONS=detect_leaks=0
for cf in 0 1; do
    XNU_NET_TEST_CONTENT_FILTER=$cf cargo test --manifest-path "$root/rust-xnu/Cargo.toml" -p xnu-net-buffer --all-features --target x86_64-unknown-linux-gnu
done
