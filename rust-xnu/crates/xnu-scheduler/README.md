# Connected scheduler checkpoint

This is part of the **complete XNU Rust rewrite**, not a completed scheduler or
kernel. Runqueue base was `5a345532d834a502421400b895854bfd1a501e9d`;
wait/wake/quantum continuation starts from integrated `1fe031b`; original
behavior is pinned at `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.

`CONFIG_RUST_SCHEDULER=1` selects Rust from the **existing production C entry
points**. No shipping configuration defines it. The disabled paths retain the
original implementations. Host tests compile the actual enabled C wrapper
bodies, not alternate examples. Apple kernel link/boot remains an open gate.

## Implemented chain

- `sched_prim.c`: ordinary 96-priority `run_queue_init`, `enqueue`, `dequeue`,
  `remove`, `peek`; highest-priority bitmap, head/tail tie order, count/urgency,
  statistics callback ordering and runq ownership release.
- `sched_clutch.c`: the three-link insertion/removal transaction inside the
  real `sched_clutch_thread_insert/remove` path. Stable scheduler runqueue,
  promoted/base-priority heap and timesharing linkage. All surrounding clutch,
  edge, counter, hierarchy and CPU policy stays C. This is not a new policy.
- `timer.c`: all four LP64 accounting functions. Start does not reset elapsed
  time; stop does not change timestamp; update advances then changes timestamp.
  Unsigned differences and accumulation wrap modulo 2^64.
- `sched_stats_handle_runq_change`: old-count integral with original clock
  acquisition and unsigned C conversion, even for a negative test count.
- `timer.h` + resource-info copy in `thread.c`: matching relaxed atomic timer
  reader/snapshot protocol under the gate. The original layout is unchanged.

Reuses **xnu-libkern** queue linkage/checks/cleanup, **xnu-bitmap**, and
**xnu-priority-queue**. It does not replace a circle queue with a heap. Earlier
**xnu-refcnt** implements reference ownership, not run counts; its mechanisms
are not duplicated or misused. Its prepare/block/wake/cancel backend and the
MPSC daemon scheduler hooks remain future connected work.

## Connected wait/wake, handoff and quantum transactions (xnu28)

Nine more **existing sched_prim.c entry bodies** select `src/wait.rs` under the
same disabled global gate:

- `thread_mark_wait_locked` and `thread_interrupt_level`: interruption-mask
  clamping, sticky vs safe abort semantics, user/kernel no-report bits,
  safe-point publication, and pending/block hints.
- `thread_unblock` and `thread_go`: wait-result and timer-cancel ordering,
  TH_RUN/TH_WAIT/TH_WAKING transition, exactly-once native runnable count,
  scheduler notification and work-interval propagation, RT deadline wrapping,
  interrupt/callout wake statistics and native ledger/KPERF/tracing callbacks.
- `thread_timer_expire`: original assertion and lock boundary, armed clearing
  **before** `clear_wait_internal`, and active-count reread **after** its possible
  lock drop/reacquire; no borrowed/snapshotted thread fields span that callback.
- `thread_allowed_for_handoff`, `thread_run_queue_remove_for_handoff`, and
  `thread_prepare_for_handoff`: RT direct-handoff allowance, native thread
  reference then handoff publication and chosen_processor, bound-CPU/SMT/AMP
  restrictions, and unchanged native queue-removal/setrun policy calls.
- `thread_quantum_init`: all scheduler modes, policy-provided initial quantum,
  RT/fixed caps, native CPU-limit callback, and zero-remaining ledger behavior.

`rust_sched_wait_adapter.inc` is included in the **production sched_prim.c TU**,
not compiled as a second scheduler or selected only by host tests. Its header
and operation selectors are private ABI. C reads/writes the actual thread
fields, preserves bitfield/narrowing semantics, assertions and native primitive
configuration. Rust owns each complete decision/state transaction, but **does
not claim those leaf primitives are ported**. Neither Rust `&mut Thread` nor a
layout clone is introduced. Five native adapter exports are new unresolved
kernel-link requirements. All abort behavior still reaches original C panic
or assertion paths; failing-assert executions are not in this host corpus.

The new exact-source oracle compiles pinned original, current gate-disabled,
and current gate-enabled bodies for every combination of AUTO_JOIN, KPERF,
SCHED_TRACE_THREAD_WAKEUPS, SMT and AMP (32 configs). Three seeds × 2,048
scenarios × 32 configurations = 196,608 original transactions, each compared
to both current variants (589,824 executions). It compares final full fake
thread/processor state, return values, lock state, callback sequence and state
snapshots at every observable native callback. Cases include wait→wake chains,
TH_RUN racing wake, timer cancel success/failure, expiry lock drop/reacquire with
rearm, 16/32-bit counter wrapping, 64-bit deadline overflow, callout self-alias,
all four mode values, CPU limits, and no-report/interruption masks. Power-state
values are transported without normalizing the value delivered to KPERF.

This is not real waitq/SMP/timer-interrupt/weak-memory proof or a native scheduler
latency/stack measurement. Actual policy algorithms, lock implementations,
CPU/ASM switching, quantum expiry and waitq/inheritor callbacks remain native.
The source ledger names every scheduler policy file and keeps those gates open.

## Ownership, locking and ABI

C owns `struct thread`, processor/pset, lifetime, queue-union membership,
assertions, interrupt state and policy dispatch. Rust never guesses thread
field offsets. Small C accessors compiled against the native definition map
thread/link pointers and preserve the original `thread_clear_runq` publication
API. The selected-thread dequeue deliberately never reads its scheduling fields
**after** clearing runq; the differential hook changes priority immediately to
check this. Arbitrary removal clears runq last, as in the original.

Callers hold the original pset/runqueue lock at `splsched`; enqueue and specific
thread removal retain the source's thread-lock requirements. No callback may
unwind, reenter the affected queue or free live nodes. Shared C views cannot
race Rust exclusive heap access. `sched_clutch.h` annotates both heaps and
ordinary queue storage `(P)`; the surrounding existing hierarchy-lock checks
are unchanged. This is not a machine-checked audit of every debugger/NMI reader.
The reused linkage implementation inserts compiler fences and can differ in
intermediate neighbor-write order while locked; on-device stackshot/interrupt
observation still needs verification.

Run queue, stats, timer, intrusive-entry and heap sizes/offsets are asserted by
both Rust and native C. The bridge supports **little-endian LP64 only**. C/Rust
kernel-tagging configurations have distinct clutch export names, so a mismatch
fails link. ARM64e PAC and MTE hardware execution are not certified. Original
32-bit timer high/low/check-word implementation and assembly remain C/ASM.

Runnable timers have one scheduler writer but readers outside that lock
(`thread_read_times`, kperf). The foreign timer API uses scoped atomic field
views, never `&mut Timer`. `timer_grab` and resource-copy use corresponding C
relaxed atomics. These preserve single-word snapshots, not a consistent pair.
Initialization precedes publication; the destination of resource copy must not
have a second concurrent writer. **The gate must be global to every C consumer,
not set only for timer.c**. All `runnable_timer` direct accesses in the pinned
public source were searched; the one aggregate resource copy is adapted.
Further external/proprietary clients are unavailable, not silently verified.

ARM64 handoff remains native: cswitch/locore/pcb preserve x19–x29, SP/LR,
d8–d15/FPCR and conditional SSBS/DIT/UAO/PAC. x18 stays reserved for platform/
vector use, not a Rust per-CPU pointer. Native register setup retains
TPIDR_EL1=current thread, CPU_ACTIVE_THREAD, TPIDR_EL0=encoded CPU information,
TPIDRRO_EL0=cthread self and CONTEXTIDR_EL1=low thread-ID bits. BSD sleep/wakeup
and IPC waitq/inheritor/space-lock growth contracts are unchanged.

## Reproduce

From the worktree, use `../../with-rust` if the shared compiler is not on PATH.

```sh
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler --features c-reference
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler --release --features c-reference
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler --all-features
cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler --all-targets --all-features -- -D warnings
cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler -- --check
python3 rust-xnu/crates/xnu-scheduler/tools/check_target_abi.py
```

The single serialized C fixture performs five seeds of:
- 200,000 ordinary queue operations across three queues, all priorities and
  option bits, arbitrary removal, empty peek, detach/reinsert, priority mutation
  at clear, stats on/off, and wraparound clocks. Compare results, every queue's
  full order/backlinks/bitmap/count/urgency/stats and callback event sequence.
- 100,000 timer operations, accumulation reads, resource snapshots and statistics
  steps against the pinned original C arithmetic.
- 100,000 actual clutch three-link transactions plus final highest-priority
  drains against unchanged C++ pairing heaps. Compare the complete reachable
  heap link structure/keys/stamps and timeshare order, not merely root priority.
- Nine focused Rust invariant/option/error tests, including 32,000 externally
  mutex-serialized runqueue mutations across four host threads.
- A concurrent C atomic reader vs 100,000 Rust timer updates.

`c-reference` uses Python/Clang/Clang++/ar, reads original source with `git show`
from the pinned commit and compiles the current production gate slices. It
rejects cross targets. Headers, opaque fake threads and clock/lockless reader
fixture are explicit; this is **not compilation of all of sched_prim.c against
an Apple SDK**. All-features tagged host tests skip actual clutch pointer
execution because ordinary ASLR addresses exceed the packed 44-bit format.
The earlier priority-queue crate has a separate low-address tagged corpus.

Sanitizers:

```sh
RUSTC_BOOTSTRAP=1 RUSTFLAGS=-Zsanitizer=address ASAN_OPTIONS=detect_leaks=0 \
  CARGO_TARGET_DIR=$PWD/rust-xnu/target/sched-asan \
  cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler \
  --target x86_64-unknown-linux-gnu --features c-reference --tests --offline
XNU_REFERENCE_SANITIZE=1 ASAN_OPTIONS=detect_leaks=0 \
  CARGO_TARGET_DIR=$PWD/rust-xnu/target/sched-c-asan \
  cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler \
  --features c-reference --test differential --offline
RUSTC_BOOTSTRAP=1 RUSTFLAGS=-Zsanitizer=thread XNU_REFERENCE_SANITIZE=thread \
  CARGO_HOME=$PWD/../../cargo-home CARGO_BUILD_JOBS=2 \
  CARGO_TARGET_DIR=$PWD/rust-xnu/target/sched-tsan \
  cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler \
  --target x86_64-unknown-linux-gnu -Zbuild-std=std,panic_unwind,test \
  --features c-reference --test differential --test state --offline
```

ASan Rust and C/UBSan runs are separate. LeakSanitizer is disabled explicitly
because this execution environment runs under ptrace. TSan rebuilds Rust std
and instruments the C/C++ fixture too. Passing tests are not an SMP/weak-memory
proof. The handoff note records commands actually passed, not just recipes.

## Kernel candidate artifact, not final kernel integration

```sh
export CARGO_HOME=$PWD/../../cargo-home
export CARGO_TARGET_DIR=$PWD/rust-xnu/target/sched-cross
rust-xnu/crates/xnu-scheduler/tools/kernel_archive.sh aarch64-unknown-none-softfloat tagged
rust-xnu/crates/xnu-scheduler/tools/kernel_archive.sh x86_64-unknown-none untagged
python3 rust-xnu/crates/xnu-scheduler/tools/audit_archive.py \
  "$CARGO_TARGET_DIR/aarch64-unknown-none-softfloat/release/libxnu_scheduler_kernel_static.a"
```

The helper builds actual freestanding archives with core/compiler_builtins,
panic=abort, no red zone, frame pointers, disabled auto-vectorization and, on
ARM64, `-Zfixed-x18` applied to **core and dependencies too**. Its panic handler
calls the original nonreturning C panic boundary. The product-object audit
checks all 21 exports and rejects FP/SIMD/SVE/SME/x18 operands; it reports
unresolved references. It does not certify all core/compiler_builtins functions
or the final kernel's reachable call graph. C callbacks, memory primitives,
final symbol/panic ownership and kernel-link runtime remain explicit dependencies.

To enable a real Apple candidate, compile the existing C files/consumers with
the **global** gate, match CONFIG_KERNEL_TAGGING, and add one reviewed Rust
archive to the platform's kernel link without duplicate core/panic ownership.
No Apple Makefile is automatically modified and no unsupported target is
implicitly enabled. Darwin checks demonstrate type/codegen compatibility only.
No SDK/KDK final link, kernelcache generation, boot or hardware stress was run.

## Remaining domain, not waived

`source-map.tsv` identifies the implemented slices and open adjacent source
paths. The authoritative whole-tree inventory is outside this crate. Everything
outside the named slices remains original active, including:

- Dualq/AMP/Clutch/Edge/RT selection, affinity, stealing, deadlines, fairness,
  priority aging/boost/demotion, realtime constraints, SMT/performance policy.
- Thread lifecycle/context switching, waitq/turnstile donation, assert-wait /
  block / wake / cancellation races, preemption/AST/IPIs, CPU hotplug/sleep.
- Thread groups, ledgers/cpulimits/recount, timer-call and Mach timer lifecycle,
  periodic load averages/counters, debug and developmental diagnostics.
- Architecture/configuration-specific ABI, build graphs, target tests, native
  execution, boot, performance/latency/stack bounds and external drivers.

Next: integrate this disabled candidate and keep its differential suite. The
next dependency-linked entry is quantum expiry in priority.c, then native RT
runqueue/Clutch hierarchy transactions. Preserve policy-specific dispatch,
lockless atomic readers and original lock boundaries. Apple link/boot and
latency/stack evidence remain required before enabling globally.
