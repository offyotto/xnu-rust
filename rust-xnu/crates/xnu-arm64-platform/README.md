# ARM64 platform: connected, gated Rust checkpoint

This `no_std`, allocation-free crate ports **18 selected function bodies** from
pinned XNU `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea` and connects them to their
actual C production callsites behind `CONFIG_XNU_RUST_ARM64_PLATFORM`.
The full ARM64 domain and full XNU rewrite are **not complete**. Original C and
assembly remain the default implementation. There is no Apple SDK/KDK kernel
link, privileged execution, arm64e validation or hardware boot claim.

## What runs through Rust when selected

1. `sleh_synchronous` → `handle_abort` → instruction/data inspectors: C still
   increments the same per-CPU counter, then Rust returns the original FSC and
   Mach protection bits. The original abort handler, state validation, PAN/PAC,
   exception triage and VM fault paths remain in C. Seven classification
   predicates use Rust flags, with the exact T6020 erratum behavior.
2. `pmap_ttne` and its `pmap_pte`/`pmap_tte` callers retain the original C walk,
   bounds, asserts, table loads and locking. `ttn_index` and five descriptor
   predicates now call the Rust geometry implementation. No page table is
   modified by Rust; access/execute permissions are not reinterpreted.
3. That same C walker calls `phystokv`, whose entire table search, fallback
   address computation and bounds decision execute in Rust. `phystokv_range`
   and `ml_static_vtop` are similarly routed. The original C panic remains on
   invalid addresses, with unchanged diagnostics and range-length update order.
   `start.s` and `arm_vm_init.c` still own the boot sequence/table creation.

See `source-map.tsv` for an explicit path ledger, including unported files,
and `DEPENDENCIES.md` for architecture, VM and scheduler boundaries.

## Exact contracts

- Seven prefixed integer-only C exports are declared in
  `osfmk/arm64/rust_platform.h`. It is an internal exported build header, not a
  public Kernel.framework ABI. C and C++ callers use the same extern-C symbols.
- `uint32_t` inputs/outputs avoid enum or C/Rust boolean ABI ambiguity. Abort
  decode packs FSC in bits 0..31 and protection in 32..63 of `uint64_t`.
- Only two new `repr(C)` types cross FFI: three-u64 aperture entries `(pa,va,len)`
  and linear maps `(physical_base,virtual_base,size)`. Each is size 24,
  alignment 8, offsets 0/8/16. Pointer and count width is 64. C and Rust assert
  layouts, and the real target C caller exercises every export.
- The existing eight-entry `SECURITY_READ_ONLY_LATE` table retains its storage
  and read-only transition. Entry order and the first zero-length terminator
  remain significant. VA/PA arithmetic wraps at u64 exactly as upstream; a
  wrapping table upper bound is **not** silently repaired into a different range.
- PA fallback uses `real_phys_size`, VA fallback uses `gPhysSize`. Invalid
  translation returns an internal zero status, **not an allowed address**;
  the production C adapter always panics. Output remains untouched on failure.
- The range query caps by the remaining matching table extent, or otherwise
  the configured 4K/16K page remainder. It changes `max_len` before an invalid
  fallback address panics, including the zero-length input case.
- Original geometry guarantees shift < 64. Safe Rust uses a wrapping shift for
  other inputs rather than UB, but no bad-geometry compatibility is claimed.
- FFI pointers must be aligned/live/nonnull, array length valid, and immutable
  inputs disjoint from exclusive outputs for the call. The actual C adapters
  use the static eight-entry table and local scalars. Rust does not borrow a
  whole `pmap_t`, saved state, thread or per-CPU object.

## Selection and fail-closed constraints

The gate is unset by default and no configuration profile enables it. Original
bodies remain under `#else`. An integrator would need both the explicit C macro
and the audited Rust object in the final link; **the XNU make/link wiring is
still pending**. Header export in `osfmk/arm64/Makefile` is implemented.

The header deliberately rejects selection for `ptrauth_calls`/arm64e,
`XNU_MONITOR`/PPL or `CONFIG_SPTM`. Those targets need authenticated-call ABI,
protected code placement and SPTM boundary validation not available here.
**Never disable a protection to enable this candidate.** Leave the migration
off and retain the original code for those configurations. Refusal is a missing
verification gate, not exclusion from the full rewrite.

The actual Darwin object is a useful Mach-O/C-ABI check, not a certified kernel
Rust target. Kernel section placement, early boot reachability, code signing,
ABI instrumentation, linker/export policy, cache/TLB and performance gates are
unverified. No production defaults, page permissions or security checks change.

## Reproducible checks

From a worker worktree, the existing `../../with-rust` helper selects the pinned
Rust 1.97.0 / Clang 22.1.8 toolchain. Product code has no registry dependencies.

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-arm64-platform --no-default-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-arm64-platform --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-arm64-platform --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-arm64-platform --all-features --all-targets -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-arm64-platform --check
```

- **6 behavior + 5 differential suites** pass debug/release. Reference feature
  extracts actual function bodies and constants from the exact upstream commit
  using Git, as well as current gate-off and gate-on bodies. Generated C is built
  for T6020 and other boards, for six independent C fixture variants. SHA-256
  source/fixture metadata is emitted with the generated tests.
- 100,000 fault status cases, 100,000 ISS cases with both instruction/data paths
  and exact counter wrapping, 100,000 descriptor/index cases with shifts 0..63,
  plus actual 4K/16K index boundaries.
- 20,000 randomized eight-entry aperture tables, plus ordered overlap, zero
  terminator, inclusive/exclusive bound, page-size, unsigned-wrap and panic
  fixtures. All three translations compare status/address/length side effects.
- The scaffold substitutes only platform objects, declarations and panic capture.
  It does not replace the selected original decision code with a second model.
  This is **not a compile of the entire sleh/boot translation unit**.

Concrete object checks (set CARGO_HOME to an already-fetched build-std cache):

```sh
CARGO_HOME="$PWD/../../cargo-home" ../../with-rust sh rust-xnu/crates/xnu-arm64-platform/tools/check_codegen.sh aarch64-unknown-none-softfloat
CARGO_HOME="$PWD/../../cargo-home" ../../with-rust sh rust-xnu/crates/xnu-arm64-platform/tools/check_codegen.sh aarch64-apple-darwin
```

The script rebuilds `core`/`compiler_builtins` with **the same** `-Zfixed-x18`
ABI as the product, and no-redzone. It emits the actual crate object with
panic=abort, frame pointers, one codegen unit and vectorization off. It checks
all seven exports, zero undefined symbols and no FP/SIMD/SVE/SME/x18 operands.
A C and C++ caller compile for each target; the bare-metal C+Rust objects link
relocatably without unresolved symbols. arm64e/PPL/SPTM selections fail at the
intended guard. Apple SDK linking is not involved.

Earlier toolchain probes showed deprecated `+reserve-x18`, then mismatched
fixed-x18 core metadata. These were fixed, not suppressed: `cargo rustc` carries
the flags through build-std and avoids ambiguous stale metadata. The stock
softfloat core still emits its own future-compatibility notice.

Target execution uses the already-installed Unicorn 2.1.4 (or install it in an
isolated test environment). In this shared workspace:

```sh
PYTHONPATH=/tmp/xnu05-emulator ../../with-rust python3 rust-xnu/crates/xnu-arm64-platform/tools/run_arm64.py
```

**16,537 concrete ARM64 calls**, including **2,877 expected C panic BRKs**, agree
between pinned C, current fallback C and current C→Rust adapters. The target C
caller exercises all seven exports. FP/SIMD is disabled, and x18, x19..x29 and SP
are checked after every normal return. ELF text/data/stack are test fixtures;
there are no MMU updates, privileged traps, actual CPU contexts or hardware
fault injections. This is functional ABI/integer-instruction evidence, **not
kernel runtime/boot certification**.
