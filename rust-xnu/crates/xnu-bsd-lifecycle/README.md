# Connected BSD process transitions and fork orchestration

This is an opt-in **candidate**, not a completed BSD rewrite or bootable kernel.
Pinned oracle: `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`. Original C remains the
default and is not removed. `NOTICE` preserves the source notices.

## Actual production entry points

`XNU_RUST_PROC_TRANS=1` selects Rust at `proc_transstart`, `proc_transcommit`,
`proc_transend`, `proc_transwait` in **bsd/kern/kern_proc.c**.
`XNU_RUST_FORK=1` selects Rust at `fork1` and the `fork` syscall in
**bsd/kern/kern_fork.c**. A successful gated `fork` calls the actual `fork1`
entry and then the actual `proc_transend` entry, so independently selectable
migration gates compose on the production call path, not just in a helper test.

Existing exec/spawn and exit consumers still call these unchanged symbols.
In particular, `posix_spawn` invokes `fork1(..., PROC_CREATE_SPAWN, ...)` and
exec/exit call the process transition interface. Their entire calling routines
have **not** been translated or compiled as full translation units in this test.

Rust owns the transition/fork decision and operation sequence. The C private
headers provide immutable typed service tables, keeping all actual kernel
structure access and native service calls on their original side of the ABI.
No new proc/task/thread layout, lifetime, reference owner, allocator, global
mutable Rust reference, lock, scheduling primitive or user-pointer access is
invented. The callbacks are native trusted code, not caller-selectable syscall
input. No security check is omitted to make a build pass.

### Preserved boundaries

- Process mutex ownership for both `locked==0` and any nonzero value; transition
  flags/holder; sleep on `&p_lflag` using the native process mutex; recheck after
  every wake; same-process committed-transition EDEADLK; clear-before-wakeup.
- Native assertions remain in C with the kernel's assertion configuration.
  Committing validates in-transit state and current thread ownership as before.
- Global process limit under the proc-list mutex; last slot reserved for root;
  per-UID charge/rollback and current RLIMIT_NPROC; development non-OSX panics.
- MAC advisory fork check, child credential-label association, security token,
  audit PID, DTrace hooks and configuration guards stay in the original order.
- Spawn does not duplicate thread state or initialize a fork bank context; fork
  does. Coalition and clone flags come from native definitions, not Rust guesses.
- Successful fork copies out the task control port, sets up its VM map and
  enables IPC **before** dropping signal and transition locks. Native knote and
  tracing precede the dead-parent check. Native termination/DEADPARENT marking
  precede clearing return-wait, and creation references are dropped last.
- Failed `fork1` leaves the caller output untouched and rolls back a taken UID
  charge exactly once. `fork` sets `retval[1]=0` even on failure; `retval[0]`
  remains untouched on failure. No error translation is added.

## Reproduce checks

From the worktree root (use the shared installed Rust/Clang/LLVM toolchain):

```sh
ulimit -c 0  # fatal-path subprocess tests intentionally invoke native abort
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-lifecycle --all-features --offline
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-lifecycle --all-features --release --offline
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-lifecycle --all-targets --all-features --offline -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-lifecycle -- --check
../../with-rust sh rust-xnu/crates/xnu-bsd-lifecycle/tools/check-asan.sh
../../with-rust python3 rust-xnu/crates/xnu-bsd-lifecycle/tools/check-targets.py
```

No optional features are needed for the runtime exports. `c-integration` is
host-only: it extracts and compiles the **actual six original pinned function
bodies**, the actual current gated bodies/bridge headers and the actual current
bodies with both gates disabled. Full giant kernel translation units are not
compiled. `proc_internal.h` equality and consumed constant definitions are
checked against the pin. Native object/service declaration and execution shims
are explicit in `tests/`, not a fabricated replacement C oracle algorithm.

Four configuration groups cover MAC/DTrace on and off, assertions on and off,
development OSX and development non-OSX behavior. Deterministic scripts compare
entire event order plus flags, holder, outputs, lock ownership, charge counts,
reference releases and sleep/wakeup observations. They exercise the real gated
fork→fork1→proc_transend chain. More than 50,000 fork/spawn/error combinations,
20,000 seeded sleep-recheck cases, a transition flag/ownership cross-product,
ABI table sizes/offsets, and subprocess fatal-policy parity are checked.
Fatal probes compare actual native abort signals and panic/assertion messages;
there is no longjmp across a Rust frame. Host fixture lock state and sleep
scripts are **not** concurrent kernel scheduling or proof of freedom from races.
ASan instruments C and Rust together. Leak checking is disabled because of
container ptrace restrictions and is not claimed.

The target tool builds a standalone staticlib for ARM64 softfloat ELF, x86_64
bare-metal ELF, ARM64 Darwin and x86_64 Darwin, with no red zone, frame pointers,
no loop/SLP vectorization and reserved x18 on ARM64. For each target it compiles
actual extracted gated/default entries plus private bridges with declaration
shims, with MAC/DTrace on/off, and checks required Rust references/exports.
ELF relocatable C→Rust links must resolve every `xnu_rust_*` reference; remaining
native services are printed. Darwin is codegen/symbol verification only.
`kernel/` is a **standalone test fixture**, not the production aggregate archive.
The common build owner supplies one panic runtime for the production aggregate.

## Explicitly open gates and remaining scope

Native Apple SDK/KDK translation-unit compilation, real proc/task layouts,
ARM64e/PAC authenticated function-pointer ABI, full Mach-O kernel link,
interrupt/preemption/stack constraints, hardware boot, runtime race/stress and
performance remain unverified. A declaration-shim target object does not prove
these properties. 32-bit/big-endian variants have no evidence here.

All code not enumerated in `source-map.tsv` remains original-active: complete
exec image activation and replacement, wait4/waitid/reaping, cloneproc/forkproc,
fork_create_child, uthread allocation/teardown, proc refcount/SMR/hash lifetime,
credentials, syscall tables/traps, descriptors and the rest of BSD. The existing
global source inventory remains the coverage ledger; this package does not mark
a source file or subsystem fully replaced. No original code has been deleted to
inflate coverage. No native link or boot is inferred from test counts.
