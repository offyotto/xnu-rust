#!/bin/sh
# Shared rustc/cargo on PATH; writable CARGO_HOME with build-std dependencies.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
target=${1:?usage: check.sh RUST_TARGET_TRIPLE}
out="$root/rust-xnu/target"
export RUSTC_BOOTSTRAP=1
cargo build --offline --manifest-path "$root/rust-xnu/Cargo.toml" \
    --target-dir "$out" --release --target "$target" \
    -p xnu-mpsc-ring --no-default-features -Z build-std=core,compiler_builtins
mkdir -p "$out/$target/ring-codegen"
rustc --edition=2024 --crate-name xnu_ring_codegen --crate-type lib \
    --target "$target" --emit=obj -C panic=abort -C opt-level=2 -C no-redzone=yes \
    --extern "xnu_mpsc_ring=$out/$target/release/libxnu_mpsc_ring.rlib" \
    -L "all=$out/$target/release/deps" \
    "$here/fixture.rs" --out-dir "$out/$target/ring-codegen"
printf 'Concrete ring code generated: %s\n' "$out/$target/ring-codegen/xnu_ring_codegen.o"
