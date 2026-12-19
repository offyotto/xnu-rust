# Native logging allocator candidate

This checkpoint connects the **existing production** `logmem_alloc[_locked]`
and `logmem_free[_locked]` entries to the accepted Rust buddy algorithm, under
`XNU_RUST_LOGMEM=1`. Default is 0. Native `logmem_t`, initialization, maximum,
readiness, emptiness and required-size functions stay original. Existing
`log.c`/`log_queue.c` callers keep their public API. No source deletion, no
claim that the logging subsystem or all support code has been rewritten.

## Contracts

- The shared `xnu-logmem::BuddyTree` is also used by the original checked-owner
  Rust API. There is one tree algorithm, not a divergent native copy.
- The ephemeral `View` contains pointers to native data, metadata and each of
  five counters. It is not a Rust recreation of `logmem_t` or `lck_spin_t`.
- Native initialization owns/clears backing memory and initializes the actual
  spinlock. Rust holds an exclusive slice **only over bitmap metadata** while
  the actual lock or caller's external serialization is held. Outstanding live
  payloads are never covered by a newly manufactured exclusive whole-arena slice.
- Attempts and disabled/size failure counters precede any lock acquisition;
  bitmap mutation is locked; full-failure accounting and free-byte subtraction
  follow unlock. Free-byte increment also follows unlock. All Rust counter
  accesses are naturally aligned 32-bit relaxed atomics, including wrapping.
- Failure does not modify the requested size. Free requires exactly the returned
  pointer and rounded size, with no outstanding payload accesses or double free.
  Metadata and counters are live for the call; init/destroy cannot race.
- Candidate geometry is `min <= max < cap < 31`; equal-root/one-leaf safe Rust
  semantics remain unverified against upstream C and are not activated. Header
  rejects 32-bit, arm64e/authenticated-call, SPTM, monitor and explicitly protected ABIs.
  No sanitization/preemption/locking behavior is disabled to make this compile.

## Reproduce (from XNU root, Rust/LLVM tools on PATH)

```
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-logmem -p xnu-logmem-abi --all-features
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-logmem -p xnu-logmem-abi --all-features --release
cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-logmem -p xnu-logmem-abi --all-targets --all-features -- -D warnings
python3 rust-xnu/crates/xnu-logmem-abi/tools/check-ledger.py
python3 rust-xnu/crates/xnu-logmem-abi/tools/check-targets.py
sh rust-xnu/crates/xnu-logmem-abi/tools/check-asan.sh
```

The parent workspace's `../../with-rust` supplies its pinned tools. `CARGO_HOME`
may name a writable build-std cache (default `/tmp/xnu-04-cargo` for codegen).
The host c-reference feature extracts immutable originals via `git show` at
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`; fails if absent. It separately builds
actual changed native source gate-off and gate-on. Only includes and symbol
prefixes are adapted. No reference tree algorithm is rewritten by the harness.
Default/cross product builds never compile or link the host oracle.

Four native suites cover 80,000 three-way allocation/free operations, every map
byte/five counters/lock snapshots, disabled state, size/full errors, entire
initialization including surplus padding, exact private view layout, explicit
counter-before/after-lock ordering and 32,000 concurrent allocation attempts
with live payload contents and an independent nonoverlap occupancy check.
Host synchronization is a declared spinlock double, not the native kernel lock.
The existing safe crate adds its independent occupancy model/ownership tests.

## Build handoff (worker31)

Component crate `xnu-logmem-abi`, no features. Native source
`libkern/os/log_mem.c`; gate `XNU_RUST_LOGMEM`; LP64 candidate only.
Exports: `xnu_logmem_allocate`, `xnu_logmem_release`.
Required actual native hooks: `xnu_logmem_native_lock`,
`xnu_logmem_native_unlock`, defined by the gated source, calling real
`lck_spin_lock/unlock`. One aggregate panic boundary only. No Rust global
allocator is used. `tools/check-targets.py` reuses the aggregate generator and
reachable-object auditor without editing shared build ownership.

Bare x86_64/AArch64-softfloat target checks link all nine native public functions
plus both Rust exports into an ELF relocatable. The audit includes reachable
core/compiler-builtins and rejects extra services, FP/SIMD/x18/red-zone/unwind/
TLS/allocator runtime. Native kernel services remain unresolved, not replaced
with stubs. Apple targets are Mach-O codegen/private-C/C++-ABI evidence only.

The cross native lock/SDK declarations are explicit shims, **not** native XNU
layout or full TU verification. Full Apple SDK/KDK source compilation, native
aggregate selection/link, kernelcache, arm64e/PAC/protected architectures,
real spinlock/interrupt/preemption behavior, sanitizer variants, live logging,
hardware memory ordering, performance and boot are OPEN. `domain-ledger.tsv`
retains all pinned support paths, including libsa/san and core kalloc/zalloc;
unchanged paths are neither silently omitted nor marked migrated.
