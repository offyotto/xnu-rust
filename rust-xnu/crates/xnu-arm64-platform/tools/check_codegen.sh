#!/bin/sh
# Tools on PATH: pinned cargo/rustc, clang, llvm-nm/readobj/objdump, ld.lld.
# CARGO_HOME must have the already-fetched Rust build-std dependencies.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
target=${1:-aarch64-unknown-none-softfloat}
case "$target" in
    aarch64-unknown-none-softfloat) ctarget=aarch64-unknown-none ;;
    aarch64-apple-darwin) ctarget=arm64-apple-macos11 ;;
    *) echo 'Only audited candidate target triples are accepted' >&2; exit 2 ;;
esac
out="$root/rust-xnu/target/arm64-platform-codegen/$target"
mkdir -p "$out"
export RUSTC_BOOTSTRAP=1
# Reserve x18 consistently in core/compiler_builtins as well as the product.
export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }-Zfixed-x18 -C no-redzone=yes"
cargo rustc --offline --manifest-path "$root/rust-xnu/Cargo.toml" \
    --target-dir "$root/rust-xnu/target/arm64-platform-codegen" --release --target "$target" \
    -p xnu-arm64-platform --no-default-features -Z build-std=core,compiler_builtins -- \
    -C panic=abort -C opt-level=2 -C codegen-units=1 -C force-frame-pointers=yes \
    -C no-vectorize-loops -C no-vectorize-slp --emit="obj=$out/platform.o"
clang --target="$ctarget" -std=c11 -O2 -ffreestanding -fno-builtin -mgeneral-regs-only \
    -ffixed-x18 -fno-omit-frame-pointer -mno-red-zone -Wall -Wextra -Werror \
    -I"$root/osfmk" -DCONFIG_XNU_RUST_ARM64_PLATFORM=1 -c "$here/tests/abi_caller.c" -o "$out/abi_caller.o"
# C++ consumers get exactly the same extern-C names and layout assertions.
clang++ --target="$ctarget" -std=c++17 -O2 -ffreestanding -fno-builtin -mgeneral-regs-only \
    -ffixed-x18 -mno-red-zone -Wall -Wextra -Werror -x c++ \
    -I"$root/osfmk" -DCONFIG_XNU_RUST_ARM64_PLATFORM=1 -c "$here/tests/abi_caller.c" -o "$out/abi_caller_cpp.o"
llvm-nm --undefined-only "$out/platform.o" > "$out/undefined.txt"
test ! -s "$out/undefined.txt"
llvm-objdump --disassemble --no-show-raw-insn "$out/platform.o" > "$out/disassembly.txt"
llvm-readobj --file-headers --symbols --relocations "$out/platform.o" > "$out/object.txt"
python3 "$here/tools/audit_object.py" "$out"
# A protected configuration must fail closed rather than silently select Rust.
for flag in XNU_MONITOR CONFIG_SPTM; do
    if clang --target="$ctarget" -ffreestanding -I"$root/osfmk" -DCONFIG_XNU_RUST_ARM64_PLATFORM=1 \
        -D"$flag"=1 -c "$here/tests/abi_caller.c" -o "$out/rejected.o" > "$out/reject-$flag.log" 2>&1; then
        echo "ERROR: $flag unexpectedly enabled the unverified migration" >&2; exit 1
    fi
    grep -q 'integration is not verified' "$out/reject-$flag.log"
done
if clang --target=arm64e-apple-macos11 -ffreestanding -I"$root/osfmk" \
    -DCONFIG_XNU_RUST_ARM64_PLATFORM=1 -c "$here/tests/abi_caller.c" -o "$out/rejected-arm64e.o" \
    > "$out/reject-arm64e.log" 2>&1; then
    echo 'ERROR: arm64e unexpectedly enabled the unverified migration' >&2; exit 1
fi
grep -q 'integration is not verified' "$out/reject-arm64e.log"
if [ "$target" = aarch64-unknown-none-softfloat ]; then
    ld.lld -r "$out/platform.o" "$out/abi_caller.o" -o "$out/c-abi-linked.o"
    llvm-nm --undefined-only "$out/c-abi-linked.o" > "$out/linked-undefined.txt"
    test ! -s "$out/linked-undefined.txt"
fi
printf 'Concrete integer-only C ABI object checked: %s\n' "$out/platform.o"
