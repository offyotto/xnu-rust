# xnu-refcnt

A no-std, allocation-free Rust implementation of the mechanisms in pinned XNU
`libkern/os/refcnt.c`, `refcnt.h`, and `refcnt_internal.h`. This is an integration
unit of the complete XNU Rust rewrite, **not a replacement kernel or a claim of
completed production integration**. Original upstream sources are untouched.

## Interfaces and contracts

- `RefCount`: atomic initialization/retain/release, floor and conditional
  retention, release/acquire final-reference synchronization, relaxed/explicit
  release, last/live assertions, and exclusive-borrow locked operations.
- `MaskedRefCount<B>`: all masked APIs for 0 through 26 reserved low bits,
  raw/count/flag access, acquire retention, reject masks, raw versus normalized
  release results, and a bounded atomic flag updater. Both count types have the
  exact size/alignment of the native `os_ref_atomic_t` in host C verification.
- `group::{Group, Tracker, TrackedRefCount, TrackedMaskedRefCount, Log}`:
  recursive ancestor statistics, enable/always-enabled checks, first-child log
  installation, inherited logging, final-count erasure and explicit log teardown.
  An explicit identity stays stable even when the Rust wrapper is moved.
- `percpu::{PerCpu, Wait}`: caller-backed CPU slots, live-mode deltas, conditional
  live retention, cross-CPU positive/negative balances, kill consolidation,
  racing-delta rollback and CPU-zero fallback, exact dead-mode reference counts,
  destruction checks and the single-waiter prepare/block/cancel/wake handshake.

The types are low-level reference-count mechanisms, not `Arc` equivalents. They
neither own nor free the objects they describe. The owner must maintain storage
liveness through every operation, including failed tries and the final release.
The safe interfaces use Rust borrows to keep their counter/slice/group storage
alive; a future raw FFI adapter must re-establish these lifetime guarantees.

Atomic orderings follow the pinned source: relaxed retention and failed CAS,
optional acquire retention, release decrements and final acquire load, relaxed
per-CPU exchanges, acquire-release kill consolidation, and dead-release acquire
fences. Locked APIs require `&mut` and cannot be safely mixed with concurrently
borrowed atomic calls. Count observations are not synchronization guarantees.

Explicit C `panic()` paths remain unconditional. The C `assert(init_bits <
(1U << b))` translation instead follows `MACH_ASSERT=0/1` via
`cfg(xnu_mach_assert)`, independent of Cargo debug/release (unset is `0`).
**Use an aborting kernel panic handler
for production.** Fetch-add/sub invariant checks intentionally occur after the
RMW, matching XNU; do not catch a panic and reuse the damaged counter. The test
suite catches independent, discarded counters only.

### Non-obvious source behavior deliberately retained

- The retain guard checks the *old raw word* against `0x0fffffff`; retaining a
  value just below the boundary can produce a value at/above it.
- Initialization checks nonzero, not the guard ceiling. Mask initialization has
  the source's defined unsigned 32-bit shift truncation behavior.
- Masked final release acquires even when low flags remain. Debug group
  membership is dropped only for raw zero, not for zero normalized count.
- Per-CPU `retain_try` fails after the selected CPU's live bit is cleared, not
  merely when the consolidated count reaches zero. During kill different CPU
  slots can have different live-bit states.
- Live per-CPU counts/releases report the sentinel `MAX_COUNT`, not an exact
  sum. Secondary balances may wrap to represent negative deltas; consolidation
  uses modular arithmetic and exact rollback of racing local modifications.
- The pinned per-CPU debug initializer performs retain accounting without a
  child attach, while final death performs child drop. The resulting wrapping
  child statistic is preserved and explicitly tested, not silently corrected.

## Kernel boundaries still requiring integration

1. No C ABI symbol exports, symbol aliases, migrated callsites or XNU make/link
   changes. Rust `RefCount` matches the raw counter, not debug `os_refcnt` or
   `os_refgrp` pointer layouts. There is no claim of C++/Mach-O ABI compatibility.
2. `PerCpu` borrows actual caller-supplied atomic slots and takes a sampled CPU
   index. Platform code must bridge `zalloc_percpu`, `zfree_percpu`, CPU topology,
   and current-CPU/preemption rules. `destroy` validates reclaimability; it does
   not free or null a kernel allocation handle.
3. `Wait` is a required real scheduler bridge for an outstanding wait. `prepare`
   must enroll before publishing WAITER; `block` must consume a wake occurring
   before it blocks and must not spuriously return. A missing bridge panics
   rather than pretending a wait completed. Zero-count waits need no bridge.
4. Groups have explicit immutable parent references rather than lazily mutating
   null parents to a global group, and identities are caller-supplied stable
   tokens rather than changing wrapper addresses. Callsite-created static groups
   and Mach-O refgroup sections remain the kernel adapter's responsibility.
5. `Log` hooks supply actual backtrace/btlog operations. The platform must select
   eligible logs from boot arguments, update its shared enable flag when rlog is
   present, and implement kernel allocation and capture. Only installed active
   logs receive events. Log init/fini must be serialized by the caller; teardown
   must not race record/erase callbacks. No boot-argument parser or btlog engine
   is substituted here. Enable changes mid-lifetime have the source's potential
   accounting imbalance and should be coordinated by the platform.
6. Invalid reserved-bit widths and zero floors get Rust assertions rather than
   Clang compile-time diagnostics. Explicit invalid final-load orderings panic
   before mutation instead of invoking invalid C atomic behavior. Other panic
   diagnostics retain meaning, not exact address-bearing kernel strings.

## Reproduce verification

From the worktree, using the shared toolchain helper:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-refcnt
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-refcnt --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-refcnt --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-refcnt --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-refcnt -- --check
../../with-rust cargo doc --manifest-path rust-xnu/Cargo.toml -p xnu-refcnt --no-deps
```

Default builds compile no C. `c-reference` is explicitly host-only: it compiles
all three pinned original files, stripping platform include lines and changing
only the Mach-O group section name for the host. `reference-prelude.h` supplies
standard C11 atomic adapters, host CPU storage/indexing, a recording logger and
platform annotations. Oracle inputs are valid count operations, not crash or
vulnerability reproduction. Its unimplemented scheduler `thread_block` aborts;
no native blocking wait is passed to that stub.

- 15 independent behavior/concurrency tests: boundaries/floors/flags, group
  gating, 240,000 contended reference pairs, 80,000 masked reference pairs with
  concurrent flag mutations, 50 final-release publication rounds, 300
  try-versus-final-release races, and 25 eight-thread kill rounds with 40,000
  reference pairs each. Hosted condvars/barriers test wake and enrollment cancel.
- 4 private deterministic race tests explicitly place kill between a live load
  and the RMW on CPU zero and secondary slots, invoking the same production
  slow paths, and between secondary clearing and root consolidation.
- 5 C differential suites: native layout; 150,000 ordinary operations; 108,000
  operations across every supported mask width; 420,000 per-CPU operations in
  280 lifecycles across 1/2/3/4/7/16/31 CPUs, comparing every slot after every
  operation; and 96 group/log configurations, comparing all ancestor statistics
  and ordered logger events after each action. Final drains add more operations.

Cross-target builds and sanitizer results are recorded in the shared worker
handoff. Host tests and cross-codegen are not Apple SDK/KDK links, boots, weak
memory proofs, hardware scheduler tests, performance parity or production
validation. No external push was made.
