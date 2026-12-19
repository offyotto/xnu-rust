# XNU BSD intrusive queues in Rust

Allocation-free, dependency-free `no_std` counterparts of **all five** queue
families in the pinned `bsd/sys/queue.h`, plus its historical `NOTFB31`
`quehead`/`insque`/`remque` helpers. This is a reusable piece of the shared full
XNU rewrite, **not a complete kernel, a bootable image, or migrated call sites**.

Source baseline: `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`. The original header's
Apple and BSD notices are in `NOTICE`; see the repository's `APPLE_LICENSE`.

## Interfaces and ownership

- `slist`: single pointer head, head/after insertion, head/after/arbitrary removal,
  forward deletion-tolerant cursor, and pointer-to-previous-slot traversal.
- `stailq`: singly-linked FIFO, all insertion/removal modes including inclusive
  `remove_head_until`, tail recovery, concatenation and head swap.
- `list`: previous-slot links, head/before/after insertion, constant-time removal,
  head swap, structural checks, and deletion-tolerant cursor.
- `tailq`: doubly-linked FIFO, all insertion/removal modes, previous/last node,
  concatenation, head swap, zero-initialized-head setup, forward/reverse cursors.
- `circleq`: deprecated but preserved sentinel-head family, all original
  insertions, removal and structural checks. Forward/reverse deletion-tolerant
  traversal is also supplied (reverse/safe are extensions to the original).
- `legacy`: C `quehead` layout, neighbor checks, `insert_after` (= `insque`) and
  `remove` (= `remque`, which clears **only previous**, retaining stale next).

A separately implemented unsafe adapter names each embedded link's actual
`offset_of!`. This supports multiple independent memberships in one node, without
allocating wrappers or assuming link offset zero. The entry is initialized before
use and exclusively owned while detached. No function grants ownership or extends
storage lifetime. No locks, atomics, pinning or reference counting are invented.
Every operation reading/changing a pointer chain is unsafe, including each cursor
advance. The caller must ensure stationary, live, correctly aligned storage and
serialized access, and honor membership/initialization contracts.

STAILQ/TAILQ/CIRCLEQ heads contain pointers into themselves. Allocate/place them
**first**, then call `init` at their final address. Moving an initialized head is
invalid. SLIST/LIST have constant empty constructors but a populated LIST head
also must not move. Reset does not free or clean up previous nodes.

`Cursor` caches the next pointer before yielding the current node, allowing the
current node to be removed/freed. Other cached nodes and the head must stay live.
These are intentionally **not safe Rust Iterators**. Ordinary noncached C
`FOREACH`/`FOREACH_REVERSE` is expressed as a direct first/next or last/previous
loop, reading the next link **after** the body, so insertions made in the body
are visited. SLIST `PrevCursor` instead
matches `FOREACH_PREVPTR`, exposes the owning slot, and requires the current node
still alive when advancing.

## Exact semantics and deliberate boundary differences

- Entries point to **containing nodes**, not link objects. LIST/TAILQ previous
  values point to the slot holding the node, not to its predecessor node.
- CIRCLEQ's empty/end value is the head address cast to a node pointer, never
  null. It must not be dereferenced as a node.
- Concatenation empties and rebases the source; swapping fixes first-node
  backpointers and empty last slots. Nondebug removals preserve stale link values.
- Debug poisoning mirrors the precise C operations: explicit SLIST/STAILQ
  `remove` poisons next, LIST/TAILQ `remove` poisons next and previous. Head,
  after, until and CIRCLEQ removals do **not** poison. Poison is address `usize::MAX`
  with no provenance and is never dereferenced by the implementation.
- C KERNEL_PRIVATE checks become `Result<(), LinkError>` before mutation instead
  of a machine fatal trap. They are always enabled, not compiled away outside a
  kernel build. A kernel adapter must map these errors to its chosen trap policy.
  These checks detect inconsistent live links, not invalid addresses. Missing
  singly-linked nodes report `NotFound`; empty head/after removals return null.
  The original macros assume these cases never occur.
- Same-head concat reports `SameHead`; same-head swap is a no-op. C same-head
  concatenation's destructive invalid behavior is not recreated.
- TAILQ previous accepts an explicit head instead of C's head *type name*.
  Container recovery uses the actual entry offset rather than aliasing a link
  as a fictitious head. The resulting pointers match the original macros.
- `queue-debug` records two Rust caller `Location`s at exactly the original
  TAILQ trace events, including two source-head events during concat and no
  events during swap or `init_after_zero`. Rust locations replace C source file
  strings. **Debug trace metadata is not ABI-compatible with C `qm_trace`.**
  The nondebug entries/heads have `repr(C)` pointer-field layouts. Default tests
  validate their host sizes/offsets against the actual pinned header.
- Compiler warning/nullability macros have no runtime algorithm; Rust generic
  structs/adapters replace C field-generating macros. No C symbols/header or
  automatically substituted original macro call sites are supplied.

## Reproduce verification

From this worker checkout, use the shared Rust toolchain helper:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-queue
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-queue --features c-oracle
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-queue --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-queue --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-queue --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-queue -- --check
../../with-rust cargo doc --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-queue --all-features --no-deps
```

The independent Vec model executes 20,000 operations for each of six families
(the five current families and legacy), verifying full forward/backward linkage,
tail slots and reverse traversal after every operation. Focused tests cover all
cursor directions with in-loop deletion, two memberships per object, previous
slots, empty/missing/same-head extensions, live-address consistency errors, legacy
detach cleanup, and debug caller tracing/poisoning.

The opt-in `c-oracle` compiles the **actual pinned header**, including its
KERNEL_PRIVATE checks and NOTFB31 helpers. Only platform trap/declaration includes
and `__offsetof`/`__improbable` spellings are shimmed. Host fatal traps call abort;
**all oracle inputs are valid queue operations**. C strict-alias optimization is
disabled for its fictitious-head traversal macros. No test algorithm replaces
an upstream macro. Each feature configuration executes 30,000 additional
operations per family and compares both heads and every node's raw link identity,
including stale/poisoned detached links. Default product builds compile no C.
C oracle is explicitly host-only and rejects cross-target builds. Native
FOREACH/PREVPTR/reverse/safe-drain macros are exercised separately as well.

An AddressSanitizer build instruments both Rust and the C oracle. This container
prevents LeakSanitizer's ptrace-based process inspection, so leak detection must
be disabled; this is not evidence of a successful leak check. For example:

```sh
# /tmp/xnu10-cc-asan is an executable shell wrapper that runs:
# exec cc -fsanitize=address -fno-omit-frame-pointer "$@"
ASAN_OPTIONS=detect_leaks=0 CC=/tmp/xnu10-cc-asan \
CARGO_TARGET_DIR=/tmp/xnu10-asan-target RUSTC_BOOTSTRAP=1 \
RUSTFLAGS='-Zsanitizer=address -Cforce-frame-pointers=yes' \
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml \
  -p xnu-bsd-queue --all-features --target x86_64-unknown-linux-gnu
```

Bare-metal / Apple target builds can use the installed Rust source and a writable
Cargo cache, without a C oracle:

```sh
CARGO_HOME=/tmp/xnu-04-cargo RUSTC_BOOTSTRAP=1 ../../with-rust cargo build \
  --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-queue --release \
  --target aarch64-apple-darwin -Z build-std=core --offline
```

Use `x86_64-apple-darwin`, `aarch64-unknown-none`, and `x86_64-unknown-none` likewise.
These builds require no runtime allocation; they do **not** link or boot XNU.
The same four targets can compile the separate fixture manifest at
`rust-xnu/crates/xnu-bsd-queue/tests/target-consumer/Cargo.toml`. Its exported
`xnu_bsd_queue_target_consumer` calls all six families, forcing real generic
monomorphization and target code generation. It is a verification fixture, not
a kernel replacement symbol. The same fixture is executed 100 times by a host
test. LLVM symbol inspection verifies it exists in each target archive; those
target instructions themselves have not been executed here.

## Remaining full-rewrite integration

No original source is removed, original kernel caller is redirected, or Apple
build file changed. Remaining work includes typed caller migration, allocator and
object-lifetime policy, locking/preemption ownership, trap adaptation, static
head initialization at kernel link locations, actual Apple SDK/KDK build/link,
ARM64e behavior review, hardware boot/concurrency stress, and performance parity.
Host reference tests, debug sanitizer checks and target compilation do not prove
that arbitrary unsafe callers satisfy the documented contracts. Miri and target
execution are not claimed. Keep original `bsd/sys/queue.h` marked as an implemented
Rust algorithm counterpart awaiting integration, not a fully replaced source.
