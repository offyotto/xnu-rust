#!/bin/sh
# Pinned toolchain on PATH; build-std cache must be available in CARGO_HOME.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
root=$(git -C "$here" rev-parse --show-toplevel)
target=${1:-aarch64-unknown-none-softfloat}
archflags=
rustflags=
case "$target" in
    aarch64-unknown-none-softfloat) ctarget=aarch64-unknown-none; archflags='-mgeneral-regs-only -ffixed-x18'; rustflags=-Zfixed-x18 ;;
    aarch64-apple-darwin) ctarget=arm64-apple-macos11; archflags='-mgeneral-regs-only -ffixed-x18'; rustflags=-Zfixed-x18 ;;
    x86_64-unknown-none) ctarget=x86_64-unknown-none; archflags='-mno-sse -mno-sse2 -mno-avx' ;;
    x86_64-apple-darwin) ctarget=x86_64-apple-macos11; archflags='-mno-sse -mno-sse2 -mno-avx' ;;
    *) echo 'Unsupported candidate target' >&2; exit 2 ;;
esac
out="$root/rust-xnu/target/iokit-memory-codegen/$target"
mkdir -p "$out"
export RUSTC_BOOTSTRAP=1
export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }$rustflags -C no-redzone=yes"
cargo rustc --offline --manifest-path "$root/rust-xnu/Cargo.toml" \
    --target-dir "$root/rust-xnu/target/iokit-memory-codegen" --release --target "$target" \
    -p xnu-iokit-memory --no-default-features -Z build-std=core,compiler_builtins -- \
    -C panic=abort -C opt-level=2 -C codegen-units=1 -C force-frame-pointers=yes \
    -C no-vectorize-loops -C no-vectorize-slp --emit="obj=$out/iokit_memory.o"
# Deliberate word splitting for the fixed compiler flag lists above.
clang --target="$ctarget" -std=c11 -O2 -ffreestanding -fno-builtin $archflags \
    -fno-omit-frame-pointer -mno-red-zone -Wall -Wextra -Werror \
    -I"$here/include" -DXNU_RUST_IOKIT_MEMORY=1 -c "$here/tests/abi_caller.c" -o "$out/abi_caller.o"
clang++ --target="$ctarget" -std=c++17 -O2 -ffreestanding -fno-builtin $archflags \
    -mno-red-zone -Wall -Wextra -Werror -x c++ -I"$here/include" \
    -DXNU_RUST_IOKIT_MEMORY=1 -c "$here/tests/abi_caller.c" -o "$out/abi_caller_cpp.o"
llvm-nm --undefined-only "$out/iokit_memory.o" > "$out/undefined.txt"
test ! -s "$out/undefined.txt"
llvm-objdump --disassemble --no-show-raw-insn "$out/iokit_memory.o" > "$out/disassembly.txt"
llvm-readobj --file-headers --symbols --relocations "$out/iokit_memory.o" > "$out/object.txt"
python3 "$here/tools/audit_object.py" "$out" "$target"
for flag in XNU_MONITOR CONFIG_SPTM; do
    if clang --target="$ctarget" -ffreestanding -I"$here/include" -DXNU_RUST_IOKIT_MEMORY=1 \
        -D"$flag"=1 -c "$here/tests/abi_caller.c" -o "$out/rejected.o" > "$out/reject-$flag.log" 2>&1; then
        echo "ERROR: $flag unexpectedly accepted" >&2; exit 1
    fi
    grep -q 'integration is not verified' "$out/reject-$flag.log"
    clang --target="$ctarget" -ffreestanding -I"$here/include" -DXNU_RUST_IOKIT_MEMORY=0 \
        -D"$flag"=1 -c "$here/tests/abi_caller.c" -o "$out/disabled-$flag.o"
done
if clang --target=arm64e-apple-macos11 -ffreestanding -I"$here/include" \
    -DXNU_RUST_IOKIT_MEMORY=1 -c "$here/tests/abi_caller.c" -o "$out/rejected-arm64e.o" \
    > "$out/reject-arm64e.log" 2>&1; then
    echo 'ERROR: arm64e unexpectedly accepted' >&2; exit 1
fi
grep -q 'integration is not verified' "$out/reject-arm64e.log"
clang --target=arm64e-apple-macos11 -ffreestanding -I"$here/include" \
    -DXNU_RUST_IOKIT_MEMORY=0 -c "$here/tests/abi_caller.c" -o "$out/disabled-arm64e.o"
# Unsupported 32-bit candidate must not break a default-disabled C consumer.
printf '#include "xnu_iokit_memory.h"\n' > "$out/header-only.c"
clang --target=armv7-unknown-none -ffreestanding -I"$here/include" \
    -DXNU_RUST_IOKIT_MEMORY=0 -c "$out/header-only.c" -o "$out/disabled-32bit.o"
if clang --target=armv7-unknown-none -ffreestanding -I"$here/include" \
    -DXNU_RUST_IOKIT_MEMORY=1 -c "$out/header-only.c" -o "$out/rejected-32bit.o" \
    > "$out/reject-32bit.log" 2>&1; then
    echo 'ERROR: 32-bit candidate unexpectedly accepted' >&2; exit 1
fi
grep -q 'requires 64-bit ABI' "$out/reject-32bit.log"
case "$target" in
    *unknown-none*)
        ld.lld -r "$out/iokit_memory.o" "$out/abi_caller.o" -o "$out/c-abi-linked.o"
        llvm-nm --undefined-only "$out/c-abi-linked.o" > "$out/linked-undefined.txt"
        test ! -s "$out/linked-undefined.txt" ;;
esac
printf 'Integer-only C ABI candidate object checked: %s\n' "$out/iokit_memory.o"
