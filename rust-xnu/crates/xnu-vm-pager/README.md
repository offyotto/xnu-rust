# XNU compressor pager control-flow migration

`no_std`, allocator-free Rust pager get/put/presence-query control flow with an
**opt-in adapter at the actual C entrypoints**. This is a connected migration
checkpoint, not a full VM replacement or a native Rust pager implementation.
The default kernel build still runs the original C. No Apple SDK/KDK link or
boot is claimed. Pinned source: `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.

`source-map.tsv` records symbol-level associations. `domain-ledger.tsv` enumerates
**all 106 pinned osfmk/vm paths**, with original-active, Rust counterpart,
production-callsite candidate and verified-replacement states kept separate.
It is not an exclusion list. Other VM units and all unfinished work remain in
scope. See `NOTICE` and the repository `APPLE_LICENSE` for licensing.

## What changes on the actual path

The source adapter in `osfmk/vm/vm_compressor_pager.c` is selected only with
`XNU_USE_RUST_VM_PAGER=1`. Its default is zero. It preserves the original public
signatures and entry guards, then forwards to three private Rust C exports:

- `vm_fault.c` slow/fast/KDP paths -> `vm_compressor_pager_get` -> Rust `get` ->
  opaque C `vm_compressor_get` -> original compressor/slot storage.
- `vm_pageout_compress_page` -> `vm_compressor_pager_put` -> Rust `put` -> opaque
  C `vm_compressor_free`/`vm_compressor_put` -> original compressor/slot storage.
- `compressor_memory_object_data_request` -> Rust `query` -> original
  `compressor_pager_slot_lookup`; the original only supports a presence query.

The private header `osfmk/vm/vm_compressor_pager_rust.h` defines a nine-function
hook table. Rust never interprets `compressor_pager`, `vm_object`, `vm_page`,
`c_segment` or packed slot layouts. Even slot occupancy is read by C. It has no
mutable globals, hidden allocator or new lock. Kernel diagnostics and the
configuration-dependent need-block assertion remain C operations.

The gate is a **source-level production-callsite candidate**, not a supported
kernel build option yet. Enabling it also requires linking exactly one `ffi`
implementation of this crate, kernel panic/abort and compiler support,
architecture ABI checks and final Apple build/boot validation. The existing
Makefiles are not silently changed to turn it on or pretend these gates passed.
Missing symbols intentionally fail a link rather than fall back unnoticed.
The original branches remain available as the known-good implementation.

## Preserved behavior

- Offset/page conversion keeps original overflow guards and panic strings in C.
  Get/put do not acquire a new alignment requirement. Presence queries retain
  original alignment and zero-length constraints.
- Lookup precedes range/presence discrimination. Out-of-range get returns
  `KERN_MEMORY_FAILURE`; a missing page returns `KERN_MEMORY_ERROR`. Query maps
  both cases to `KERN_FAILURE`.
- Fault type is initialized before the backend read. Swapin sets the swapin
  fault type; need-block is retriable `KERN_FAILURE`, with no failure trace.
  All defined permanent decode failures produce the original trace/result.
- `C_PAGE_UNMODIFIED` is derived from the slot when needed. All caller flags,
  including C_KEEP, KDP and unrecognized bits, are forwarded intact.
- Occupancy delta is decremented only after successful consuming reads. A
  successful C_KEEP read retains the original slot and returns zero delta.
- Put drops a pre-existing slot before replacement, decrements its delta even
  if new compression fails, and increments only for successful replacement.
  The original ignored old-free return is preserved, not silently redesigned.
- Original statistics entry increments, triage arguments, checks and output
  initialization are kept. Original no-failure-boundary return values are
  interpreted as the C source does, rather than inventing a new validation rule.

## Ownership, locks and ABI dependencies

The Rust mutable backend borrow is **not** a substitute for VM synchronization.
The C caller must preserve pager/slot/page lifetime exactly as before:

- The slow `vm_fault.c` call has a busy placeholder page plus
  `paging_in_progress` reference and drops/reacquires the object lock. The fast
  call holds the relevant object lock, uses `C_DONT_BLOCK`, and may request
  C_KEEP for shadow-object copy-on-write. Kernel-map lock avoidance remains C.
- `vm_pageout_compress_page` holds the activity reference/page ownership while
  compressing; it reacquires the object lock for accounting and page removal.
  `vm_compressor_pager_count` and object-owner ledgers are unchanged C.
- Slot lookup keeps restricted-VA zone allocation, embedded/direct/indirect
  storage, allocation outside the pager lock, double-check publication and its
  original release fence. This checkpoint does not certify its weak-memory
  semantics or replace those operations.
- Segment locks, page replacement restrictions, memory-tag checks, checksums,
  population checks, compressor scratch ownership, pmap/WIMG disconnect,
  cache-attribute synchronization, KDP nonblocking rules and swap remain C.
- C output integers must be distinct, aligned and not reachable by callbacks
  while borrowed by Rust. The existing audited get/put callers use distinct
  local integers. The C hook table is immutable and all callbacks must obey
  the target function-pointer ABI, may not unwind through Rust and may not
  retain operation-local pointers. No Rust reference to C shared VM state is
  created. These requirements are documented on every unsafe export.

C compile-time assertions cover return/flag/fault values and argument widths.
C and Rust compile-time layout checks cover every hook-table offset. This is
not evidence for arm64e pointer authentication, the Apple kernel calling
convention, hardware memory ordering or a final target link.

## Verification and reproducible commands

Run from the worktree root using the shared Rust 1.97.0/LLVM toolchain:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-vm-pager --no-default-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-vm-pager --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-vm-pager --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-vm-pager --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-vm-pager --check
../../with-rust cargo doc --manifest-path rust-xnu/Cargo.toml -p xnu-vm-pager --features ffi --no-deps
```

The four portable tests include **1,440 full page lifecycles** using the existing
Rust compressor/WKdm/LZ4 crates for all three page profiles and all four modes.
They exercise pageout, presence queries, copy-on-write keep, blocked swapin,
consuming swapin, replacement failures and unmodified-page flags. Uniform,
encoded and incompressible payloads are actually restored and compared.
This is a test storage model, not a port of kernel segment allocation, uniform
hash storage or swap. The prior ARM LZ4 encoder-profile distinction still
applies: byte-identical ARM combined codec/policy behavior is not claimed.

The `reference-tests` feature compiles original function bodies directly from
the pinned git blob, then the **actual changed C bodies and private bridge**
with the gate on and off. No rewritten control-flow oracle substitutes for
these bodies. Twelve native objects cover 4K/16K pages and assertions on/off,
with C dependency hooks for slot storage/backend return values/diagnostics.
The enabled objects call the actual exported Rust functions. Three suites
compare return values, fault type, delta, slot state, entry statistics and full
backend/diagnostic event order:

- 120,000 seeded scenarios with boundaries, flags, outcomes and ownership states.
- 6,912 defined read-result/slot/C_KEEP/C_DONT_BLOCK/other-flag combinations.
- 2,880 exhaustive entry offset/length/range/null-slot guard combinations.

Every scenario also compares the default-disabled changed C against upstream.
Original C panic guards use a host jump only before Rust entry or after it
returns. Need-block assertions are recorded as events, not unwound through
Rust. This verifies the assertion predicate/configuration, not a kernel panic
implementation. The original allocation/locks/slot lookup and compressor
backend are explicit test shims, not native kernel execution.

C shim ASan/UBSan test (GCC host runtimes; Rust is not sanitizer-instrumented):

```sh
CARGO_TARGET_DIR=/tmp/xnu18-asan CC=gcc \
  XNU_PAGER_CFLAGS='-fsanitize=address,undefined -fno-omit-frame-pointer' \
  RUSTFLAGS='-C linker=gcc -C link-arg=-lasan -C link-arg=-lubsan' \
  ../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml \
  -p xnu-vm-pager --all-features --test reference --no-run
ASAN_OPTIONS=detect_leaks=0 LD_PRELOAD="$(gcc -print-file-name=libasan.so)" \
  /tmp/xnu18-asan/debug/deps/reference-<hash>
```

Preload is necessary for runtime ordering. LeakSanitizer is disabled because
this execution environment cannot run its ptrace check; no leak-check claim.
Initial runtime-order/leak-check failures were corrected before the final run.

Optimized `ffi` library codegen and layout assertions are checked on four
Rust targets with the available bundled core/compiler_builtins source:

```sh
for target in aarch64-unknown-none-softfloat x86_64-unknown-none \
              aarch64-apple-darwin x86_64-apple-darwin; do
  CARGO_HOME=/tmp/xnu09-cargo-home RUSTC_BOOTSTRAP=1 ../../with-rust cargo build \
    --release --manifest-path rust-xnu/Cargo.toml -p xnu-vm-pager --features ffi \
    --target "$target" -Z build-std=core,compiler_builtins --offline
done
```

Compile `tests/abi_layout.c` with `clang -target TARGET -ffreestanding -std=c11
-Wall -Wextra -Werror -Iosfmk/vm -c` for `aarch64-none-elf`,
`x86_64-unknown-none`, `aarch64-apple-darwin`, `x86_64-apple-darwin` to reproduce
C header layout checks. These archives/objects are not a kernel link or boot.
The toolchain's softfloat `core` reports its existing future-compatibility notice.

## Open gates and next connected work

No complete changed kernel translation unit or Apple SDK/KDK/kernel link,
boot, hardware runtime, concurrency/weak-memory stress, Miri, performance,
stack budget, authenticated arm64e ABI or kernel instrumentation validation.

The rest of `vm_compressor_pager.c` remains C: pager lifecycle/reference count,
slot allocation/lookup/transfer/reap/state enumeration, object count ledgers,
relocation, diagnostics. `vm_compressor.c` remains C even behind this gate;
its dispatch/global synchronization/per-CPU scratch/storage must be connected
to `xnu-vm-compressor` separately without reusing the old aliased scratch size.

`vm_map*`, `vm_object*`, `vm_resident`, full `vm_fault`, page queues/pageout,
other memory-object pagers, UPL, reclaim/purgeable, sanitization, tagging,
sharing, boot, pmap interfaces and build files remain open in the domain
ledger. Cross-worker contracts currently preserve BSD/IOKit/IPC map/object/page
ABI and ARM64 pmap mutation/lock/TLB/PPL/SPTM boundaries. Next coherent gate is
pager slot ownership/publication and object accounting, then actual compressor
storage/dispatch integration, with original locks and target validation retained.
