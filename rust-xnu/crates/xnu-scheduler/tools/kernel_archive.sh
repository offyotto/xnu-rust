#!/bin/sh
# Build only an opt-in static archive; do not edit Apple configuration or link.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
target=${1:?usage: kernel_archive.sh TARGET [tagged|untagged]}
mode=${2:-untagged}
case "$target" in
    aarch64-unknown-none-softfloat|x86_64-unknown-none|aarch64-apple-darwin|x86_64-apple-darwin) ;;
    *) echo "Unverified target: $target" >&2; exit 2 ;;
esac
case "$mode" in
    tagged) features="--features kernel-tagging" ;;
    untagged) features="" ;;
    *) echo "mode must be tagged or untagged" >&2; exit 2 ;;
esac
# The supplied toolchain has Rust source but may lack precompiled target core.
# CARGO_HOME must be writable and contain the build-std dependencies offline.
export RUSTC_BOOTSTRAP=1
# These do not certify an Apple kernel ABI. They prevent a few known hazards:
# red-zone use, unwinding, vectorization and use of the reserved ARM64 x18.
RUSTFLAGS="${RUSTFLAGS:-} -C no-redzone=yes -C panic=abort -C force-frame-pointers=yes -C codegen-units=1 -C no-vectorize-loops -C no-vectorize-slp"
case "$target" in aarch64-*) RUSTFLAGS="$RUSTFLAGS -Zfixed-x18" ;; esac
export RUSTFLAGS
cargo build --manifest-path "$here/kernel-static/Cargo.toml" --release \
    --target "$target" -Zbuild-std=core,compiler_builtins --offline $features
