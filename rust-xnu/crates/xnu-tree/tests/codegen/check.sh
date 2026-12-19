#!/bin/sh
# Invoked with cargo/rustc from the shared pinned toolchain on PATH.
# CARGO_HOME must contain writable, already-fetched build-std support.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
target=${1:?usage: check.sh RUST_TARGET_TRIPLE}
out="$root/rust-xnu/target"
export RUSTC_BOOTSTRAP=1
cargo build --offline --manifest-path "$root/rust-xnu/Cargo.toml" \
    --target-dir "$out" --release --target "$target" \
    -p xnu-tree --no-default-features -Z build-std=core,compiler_builtins
mkdir -p "$out/$target/tree-codegen"
rustc --edition=2024 --crate-name xnu_tree_codegen --crate-type lib \
    --target "$target" --emit=obj -C panic=abort -C opt-level=2 -C no-redzone=yes \
    --extern "xnu_tree=$out/$target/release/libxnu_tree.rlib" \
    -L "all=$out/$target/release/deps" \
    "$here/adapter.rs" --out-dir "$out/$target/tree-codegen"
printf 'Concrete tree code generated: %s\n' "$out/$target/tree-codegen/xnu_tree_codegen.o"
