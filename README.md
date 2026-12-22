# xnu-rust 🦀🍎

> ~~i vibed this using 31 gpt 6 astra max subagents and i dont even know if it works plz ask claude~~

## 🚀 UPDATE: IT ACTUALLY FUCKING BOOTS LIVE IN A MACOS 26.0 APPLE SILICON VM!!

This repo builds and boots a real, stripped `DEVELOPMENT_ARM64_VMAPPLE` XNU Mach-O kernel (`xnu-12377.1.9` / Darwin 25.0.0 / macOS 26.0 Tahoe) natively on Apple Silicon (`UTM` / `Virtualization.framework`) with **three hot `#![no_std]` Rust subsystems running live in Ring 0 (`__TEXT_EXEC`)**:

- **`xnu-utfconv`** — VFS UTF-8 validation, decoding, encoding, and Unicode NFD/NFC normalization (`-DXNU_RUST_UTFCONV=1` + PAC-free C `kalloc_data`/`kfree_data` shims)
- **`xnu-lz4`** — Kernel VM/VFS LZ4 compression & decompression (completely replaces C + ARM64 assembly `lz4.o`, `lz4_decode_arm64.o`, `lz4_encode_arm64.o`)
- **`xnu-wkdm`** — Kernel VM 16 KB / 4 KB page compressor & decompressor (completely replaces ARM64 assembly `WKdmCompress_{4k,16k}.o`, `WKdmDecompress_{4k,16k}.o`, `WKdmData.o`)

All kernel Rust code compiles `#![no_std]` for `arm64e-apple-xnu` with:
- **0 FP/NEON instructions** (`-neon`, softfloat ABI — zero kernel SIMD state corruption)
- **ARM64e PAC + BTI return protection** (`pacibsp` / `retab` via `-Z branch-protection=bti,pac-ret,leaf,b-key`)
- **0 LLVM bitcode mismatch** (`-C embed-bitcode=no` — links cleanly with Apple's `ld`)
- **0 new `unsafe` / `unwrap()` / `panic!`** and **241 / 241** workspace tests passing with bit-exact C parity

---

### 🖥️ Live Boot Proof (macOS 26.0 Tahoe on Apple Silicon M1 Pro, UTM / Virtualization.framework)

```text
Darwin rusts-Virtual-Machine.local 25.0.0 Darwin Kernel Version 25.0.0:
Mon Dec 21 17:51:15 EST 2026; offyotto:xnu-rust(utfconv+lz4+wkdm)/DEVELOPMENT_ARM64_VMAPPLE arm64
```

![Live macOS 26.0 desktop booted on xnu-rust](docs/images/boot-uname.jpg)

---

### ⚡ Live Ring-0 Benchmark Results (Inside Booted macOS 26.0 VM)

Run via [`rust-xnu/kernel/vmapple-boot/xnu_vm_bench.c`](rust-xnu/kernel/vmapple-boot/xnu_vm_bench.c) directly inside the live `xnu-rust` VM (6 vCPUs, 6 GB RAM):

![Live Ring-0 VFS UTF-8 and VM compressor benchmark](docs/images/ring0-benchmark.jpg)

| Live Ring-0 Subsystem | Workload | Measured Live Result | Integrity |
|---|---|---:|---|
| **`xnu-utfconv`** (VFS) | 100,000× ASCII long-path `stat()` | **456,509 ops/sec** (`2,190.5 ns/op`) | 100% pass |
| **`xnu-utfconv`** (VFS) | 100,000× Unicode NFC + CJK + emoji `stat()` | **476,939 ops/sec** (`2,096.7 ns/op`) | 100% pass |
| **`xnu-utfconv`** (VFS) | 100,000× Unicode NFD combining-mark `stat()` | **498,145 ops/sec** (`2,007.4 ns/op`) | 100% pass |
| **`xnu-utfconv`** (VFS) | 3,000× Unicode `open()` + `unlink()` | **16,502 ops/sec** (`60.6 µs/op`) | 100% pass |
| **`xnu-wkdm` + `xnu-lz4`** (VM) | 5,038 MB (`322,432 × 16 KB` pages) fill + compress | **2,210 MB/s** (`+588,452` Ring-0 compressions) | **0 / 322,432 errors** |
| **`xnu-wkdm` + `xnu-lz4`** (VM) | 5,038 MB read-back + decompress fault-in | **1,108 MB/s** (`+323,636` Ring-0 decompressions) | **100% BIT-EXACT PASS** |

---

### 🔥 Crate Microbenchmarks vs. Stock XNU C (Apple M1 Pro, Release)

| Crate | Operation | `xnu-rust` | Stock XNU C | Speedup |
|---|---|---:|---:|---:|
| **`xnu-utfconv`** | UTF-8 validate (SWAR 8-byte ASCII fast-path) | **13,815 MB/s** | 1,890 MB/s | **7.3× faster** |
| **`xnu-utfconv`** | UTF-8 → UTF-16 decode | **4,167 MB/s** | 1,435 MB/s | **2.9× faster** |
| **`xnu-lz4`** | LZ4 raw decode | **2,123 MB/s** | 708 MB/s | **3.0× faster** |
| **`xnu-wkdm`** | WKdm 16 KB decompress | **2,508 MB/s** | 1,370 MB/s | **1.83× faster** |
| **`xnu-mpsc-ring`** | 4P1C lock-free ring throughput | — | — | **+16–25%** |

---

### 🛠️ Reproducing the Live VMAPPLE Kernel Build & Boot

All boot artifacts and helper sources are under [`rust-xnu/kernel/`](rust-xnu/kernel/):
- **`rust-xnu/kernel/vmapple-klib/`** — `#![no_std]` `arm64e-apple-xnu` staticlib exporting `xnu-utfconv`, `xnu-lz4`, and `xnu-wkdm` C ABI symbols.
- **`rust-xnu/kernel/vmapple-boot/vfs_utfconv_rust_wrap.c`** — PAC-free C bridge wrapper (`-DXNU_RUST_UTFCONV=1` + `kalloc_data`/`kfree_data` shims).
- **`rust-xnu/kernel/vmapple-boot/build_vmapple_rust.sh`** — Build script for `libxnu_rust_vmapple.a` (`arm64e-apple-xnu`, PAC+BTI, zero FP/NEON, zero LLVM bitcode).
- **`rust-xnu/kernel/vmapple-boot/xnu_vm_bench.c`** — Native Ring-0 VFS UTF-8 + VM compressor benchmark.

#### Key macOS 26.0 `VMAPPLE` Boot Requirements (Verified)
1. **Disable BTI for `VMAPPLE`:** set `BTI_ENFORCED 0` in `pexpert/pexpert/arm64/VMAPPLE.h` and pass `BTI_BUILD=0` to XNU `make`.
2. **Use real KDK headers:** match `KDK_26.0_25A353.kdk` (never shadow KDK `TrustCache` / `CoreEntitlements` / `CodeSignature` headers with stubs), link `libVMAPPLE.os.DEVELOPMENT.a` with `-rdynamic -Wl,-force_load`, and build `libfirehose_kernel.a` with `KERNEL=1 OS_FIREHOSE_SPI=1 DISPATCH_USE_DTRACE=0 OS_ATOMIC_CONFIG_MEMORY_ORDER_DEPENDENCY=1 OS_ATOMIC_CONFIG_STARVATION_FREE_ONLY=0`.
3. **Strip with XNU's exact `strip -S`** (preserving local symbols for `kmutil`).
4. **Build the Boot Kernel Collection natively on macOS 26.0** (matching the VM's `Preboot` `arm64e` kext list), unlock boot policy in Recovery (`bputil -n -a -s -k -c` + `csrutil disable`), set `sudo nvram boot-args="-unsafe_kernel_text -v"` in normal macOS, then install via `kmutil configure-boot -c <custom.kc> -v "/Volumes/Macintosh HD"` in Recovery.

---

### ✅ Running Host Parity Tests

```bash
cd rust-xnu
cargo test -p xnu-utfconv -p xnu-lz4 -p xnu-wkdm -p xnu-mpsc-ring
```
