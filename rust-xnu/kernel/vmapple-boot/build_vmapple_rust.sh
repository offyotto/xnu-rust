#!/usr/bin/env bash
# Reproducible arm64e-apple-xnu Rust kernel staticlib + VMAPPLE link helper.
# Verified booting live on macOS 26.0 (25A354) in UTM / Virtualization.framework
# against KDK_26.0_25A353.kdk (xnu-12377.1.9 / DEVELOPMENT_ARM64_VMAPPLE).
#
# Prerequisites:
#   - rustup toolchain: nightly-aarch64-apple-darwin with rust-src
#   - KDK_26.0_25A353.kdk installed in /Library/Developer/KDKs/
#   - Stock DEVELOPMENT_ARM64_VMAPPLE XNU built with:
#       * BTI_ENFORCED=0 in pexpert/pexpert/arm64/VMAPPLE.h (disable_bti_vmapple)
#       * BTI_BUILD=0 on make command line
#       * -rdynamic -Wl,-force_load,$(KDKROOT)/System/Library/KernelSupport/libVMAPPLE.os.DEVELOPMENT.a
#       * Real KDK headers (CoreEntitlements, TrustCache, CodeSignature) unshadowed
#       * libfirehose_kernel.a compiled with KERNEL=1 OS_FIREHOSE_SPI=1 DISPATCH_USE_DTRACE=0
#         OS_ATOMIC_CONFIG_MEMORY_ORDER_DEPENDENCY=1 OS_ATOMIC_CONFIG_STARVATION_FREE_ONLY=0
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
KLIB_DIR="$REPO_ROOT/rust-xnu/kernel/vmapple-klib"
TARGET_JSON="$REPO_ROOT/rust-xnu/kernel/targets/arm64e-apple-xnu.json"

echo ">>> [1/2] Building #![no_std] arm64e PAC kernel staticlib (0 FP/NEON, 0 LLVM bitcode)..."
cd "$KLIB_DIR"
# The shared target forbids unaligned loads, which splits every 8-byte read into
# byte loads. This library only touches normal memory, and XNU leaves alignment
# checking off (SCTLR_EL1_DEFAULT has no SCTLR_A_ENABLED), as its own LZ4 assembly
# requires, so lift the restriction here and leave the shared target alone.
RUSTFLAGS="-C embed-bitcode=no -C target-feature=-strict-align -Z branch-protection=bti,pac-ret,leaf,b-key" \
  cargo +nightly build --release \
    --target "$TARGET_JSON" \
    -Z json-target-spec \
    -Z build-std=core,compiler_builtins

KLIB="$KLIB_DIR/target/arm64e-apple-xnu/release/libxnu_rust_vmapple.a"
echo ">>> Built: $KLIB ($(ls -lh "$KLIB" | awk '{print $5}'))"
echo ">>> Verifying Apple nm compatibility (zero bitcode errors)..."
xcrun nm -g "$KLIB" >/dev/null

echo ">>> [2/2] Staticlib ready!"
echo "To link into a clean BTI_BUILD=0 DEVELOPMENT_ARM64_VMAPPLE OBJROOT:"
echo "  1. Compile vfs_utfconv_rust_wrap.c with the exact flags from bsd/DEVELOPMENT/vfs_utfconv.o.json"
echo "  2. Filter out vfs_utfconv.o, lz4.o, lz4_*_arm64.o, WKdm*.o from link.filelist and append vfs_utfconv_rust.o"
echo "  3. Link with XNU's .LDFLAGS + $KLIB (after -lcc_kext) and strip with: xcrun strip -S"
echo "  4. Inside macOS 26.0 VM Recovery:"
echo "       bputil -n -a -s -k -c && csrutil disable"
echo "       (in normal macOS) sudo nvram boot-args=\"-unsafe_kernel_text -v\""
echo "       (in Recovery)     kmutil create -z -n boot -a arm64e -V development ... -k kernel.development.vmapple.rust"
echo "                         kmutil configure-boot -c <custom.kc> -v \"/Volumes/Macintosh HD\""
