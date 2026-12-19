# XNU priority queues in Rust

Allocation-free, `no_std` implementation of the complete pairing-heap mechanism
in pinned XNU `libkern/c++/priority_queue.cpp` and its public interface in
`osfmk/kern/priority_queue.h`. It is one integration unit of the full XNU rewrite,
not a bootable kernel or evidence that the overall rewrite is complete. Original
sources remain unchanged and no production kernel build is redirected yet.

## Implemented

- Generic, unsigned-deadline, scheduler, and stable scheduler queues, both min
  and max: all eight variants use the same real two-pass pairing-heap engine.
- Initialization, empty/peek, insertion, arbitrary/root removal, priority
  increase/decrease, destruction, and container recovery.
- Original operation return contracts, exact tie behavior, stable timestamp
  direction, preemption modifiers, signed LP64 key behavior, and iterative
  breadth-first destruction callbacks.
- Original `repr(C)` entry layouts: three-pointer-sized links, packed 16-bit
  key/48-bit child on LP64; separate scheduler key on 32-bit.
- `kernel-tagging`: 16-bit key, 4-bit tag, 44-bit sign-extended child, with the
  pointer tag restored in bits 56..59.
- `c-abi`: all 48 pinned Clang-overloadable symbols, including borrowed global
  and capturing stack Blocks for generic comparison and destruction. Existing
  C header initialization, getters, peeking, and container macros remain usable.

There are no third-party Rust dependencies, allocation calls, recursion, source
placeholders, `todo!` bodies, or `unimplemented!` bodies in the implementation.

## Rust interface and ownership

`Queue<E, Comparator, MIN>` stores only a root and comparator. Built-in
comparators are zero-sized. Aliases are `GenericMin/Max`, `DeadlineMin/Max`,
`SchedulerMin/Max`, and `StableMin/Max`. Entry types are `GenericEntry`,
`DeadlineEntry`, `SchedulerEntry`, and `StableEntry`.

```rust
use xnu_priority_queue::{Modifier, SchedulerEntry, SchedulerMax};

let mut entry = SchedulerEntry::new();
entry.set_priority(42, Modifier::None);
let mut queue = SchedulerMax::default();
// Keep entry at the same live address until it is removed. Serialize access.
unsafe {
    assert!(queue.insert(&mut entry));
    assert_eq!(queue.pop().unwrap().as_ptr(), &mut entry as *mut _);
}
assert!(queue.is_empty());
```

This is a raw intrusive kernel interface. The caller owns storage, pinning,
lifetimes, lock/interrupt policy and reclamation. Each link belongs to at most
one queue. Unsafe mutating methods document their complete contracts; safe
queue methods do not dereference stored pointers. No `Send`/`Sync` promise is
made. Ordinary non-atomic root reads do **not** become legal concurrent Rust
access just because the original source discussed unsynchronized emptiness.
Existing callers that peek concurrently need a reviewed atomic/locking boundary
before production substitution; symbol and functional parity do not satisfy
that integration gate.

Comparators use XNU's sign convention: positive means the second argument sorts
higher. Generic comparators recover external data with `container_of` and
`core::mem::offset_of!`; they must not mutate, free, unwind or re-enter the heap.
LP64 scheduler keys really are signed 16-bit bitfields in the source. Keys with
bit 15 set preserve that behavior; the port does not silently reinterpret them
as unsigned. Deadline equality also deliberately preserves the source's `-1`
result rather than normalizing it to `0`.

## C integration

Enable `c-abi` and remove the original `priority_queue.cpp` object from the
chosen link. Do not link both implementations. Match `kernel-tagging` to the
C kernel's `CONFIG_KERNEL_TAGGING`. The ABI module is explicitly LP64; its
symbol spellings are verified against the pinned declarations, not promised
for unrelated versions. Raw ABI functions borrow live Blocks and use the
`Block_layout` prefix from `libkern/libkern/Block_private.h`; they never copy
or release them. The final kernel supplies panic/runtime policy.

The differential harness can compile a real caller using the **unchanged C
header**, omit the C++ implementation entirely, and link that caller to Rust's
48 exported definitions. It checks captured-block invocation as well as queue
layout, getters, setters and all mutating operations through the original ABI.

## Verification commands

Run from the repository root with Cargo/Clang/Python on PATH, or prefix each
command with the shared `../../with-rust` helper from a worker checkout:

```sh
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-priority-queue --all-targets
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-priority-queue --all-targets --features c-abi
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-priority-queue --all-targets --all-features
cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-priority-queue --all-targets --all-features -- -D warnings
cargo fmt --manifest-path rust-xnu/Cargo.toml --all -- --check
python3 rust-xnu/crates/xnu-priority-queue/tests/differential.py
python3 rust-xnu/crates/xnu-priority-queue/tests/differential.py --c-abi
ASAN_OPTIONS=detect_leaks=0 python3 rust-xnu/crates/xnu-priority-queue/tests/differential.py --sanitize
```

The first two test runs include 384,000 deterministic reference-model steps
across all eight variants, upstream example cases, ties, boundary keys,
reinsertion, moving queue heads, panic-state handling and 20,000-entry
allocation-free destruction. The all-feature run uses a Linux/x86_64 low-address
`mmap` test to execute 96,000 more steps through all tagged-encoding variants;
normal ASLR allocations cannot fit the 44-bit encoding. Nonzero-tag address
round trips are tested separately without dereferencing synthetic addresses.

Each default differential invocation checks 548,404 exact operation results
against the unchanged upstream header and implementation. Tests compare return
booleans, root and pop identities, and complete destruction callback order,
not just sorted values. The host adapter supplies only portability definitions
and borrowed Block class markers matching XNU's `libclosuredata.c`; it does not
copy, transform or substitute the C++ heap algorithm. `--sanitize` instruments
the **C++ oracle only**, not Rust. LeakSanitizer is disabled in the example
command because it cannot run under this environment's ptrace supervision.

Cross-target checks can use bundled Rust sources and a writable Cargo cache:

```sh
CARGO_HOME=<writable-cache> RUSTC_BOOTSTRAP=1 cargo build \
  --manifest-path rust-xnu/Cargo.toml -p xnu-priority-queue --lib --release \
  --features c-abi --target x86_64-unknown-none -Zbuild-std=core,compiler_builtins
CARGO_HOME=<writable-cache> RUSTC_BOOTSTRAP=1 cargo build \
  --manifest-path rust-xnu/Cargo.toml -p xnu-priority-queue --lib --release \
  --features c-abi,kernel-tagging --target aarch64-unknown-none-softfloat \
  -Zbuild-std=core,compiler_builtins
```

Cross-target evidence obtained for this implementation: optimized no_std
archives built for `x86_64-unknown-none` (`c-abi`) and
`aarch64-unknown-none-softfloat` (`c-abi,kernel-tagging`); compiler/type checks
passed for `x86_64-apple-darwin`, `aarch64-apple-darwin` (tagged), and the non-ABI
32-bit `i686-unknown-linux-gnu` path. The toolchain reported a future-compatibility
notice in its own `core` source on softfloat; the crate compiled successfully.

## Intentional differences and remaining gates

- Empty Rust `pop` and ABI root removal return null/`None` instead of invoking
  the original undefined dereference. Nonrepresentable insertion addresses
  panic before mutation instead of being truncated. These are outside original
  valid-input contracts; the valid-input differential behavior is preserved.
- Destruction poisons the queue before callbacks rather than after them, so a
  Rust callback unwind cannot leave a live dangling root. Callbacks must not
  inspect or re-enter the queue. Entries still need resetting before reuse;
  insertion resets all links while retaining the key/deadline/timestamp.
- Native nonzero MTE tags, ARM64e authenticated Block/function pointers,
  hardware stress, final symbol visibility/panic/runtime selection, kernel concurrency, maximum
  stack use and performance parity are not verified.
- LP64 Linux host ABI parity is not an Apple SDK/KDK kernel link, kernelcache,
  boot or proof of complete source migration. Cross-target compiler/build
  evidence is likewise not execution evidence.
- The 32-bit non-ABI Rust path follows the header layout and unsigned key rules;
  runtime execution and cross-language 32-bit ABI parity are not claimed.
- Big-endian targets are explicitly unsupported because the C bitfield ABI
  interpretation would differ.
- No Miri run or Rust sanitizer run is claimed.

Next integration: select this implementation instead of the C++ object in one
real kernel build, audit scheduler/timer/turnstile caller locking and lifetime
contracts, validate Apple-target symbols and authenticated invocation where
applicable, then run the existing scheduler/turnstile/timer tests on target.

## Native assertion configuration

`MACH_ASSERT=0/1` controls `cfg(xnu_mach_assert)` through the build script;
unset means `0`, independently of Cargo debug/release. The source assertions
for a destruction callback and a linked node's previous pointer follow this
setting. New Rust API guards (destroyed queue, invalid entry, packed-pointer
representability, nonempty reinitialization) remain unconditional, as recorded
in `rust-xnu/audit/E-panic-ledger.md`. This is not a claim of a native kernel
link, runtime assertion-toggle equivalence, or boot verification.
