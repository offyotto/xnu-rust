# XNU MPSC queues in Rust

This crate is an integration unit in the **complete XNU Rust migration**. It is
not a replacement kernel or a statement that the daemon's scheduler/backend
has been migrated. Baseline: `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.

The default library is `no_std`, allocation-free, dependency-free, and contains
no C implementation. It ports the intrusive MPSC queue algorithm and the
portable daemon enqueue/drain/activation/cancellation state engine from
`osfmk/kern/mpsc_queue.h` and `osfmk/kern/mpsc_queue.c`.

## Implemented interfaces

| Upstream interface/behavior | Rust interface |
| --- | --- |
| `mpsc_queue_chain`, `mpsc_queue_head` | `Chain`, `Queue`, both `repr(C)` |
| `mpsc_queue_init` | `Queue::new`, pin, then `initialize` |
| `__mpsc_queue_append_update_tail` / `update_prev` / `was_empty` | `begin_append`, `PendingAppend::complete`, `was_empty` |
| `mpsc_queue_append`, `mpsc_queue_append_list` | `append`, `append_list` |
| `mpsc_queue_dequeue_batch` | `dequeue_batch`, `dequeue_batch_with_wait` |
| `mpsc_queue_batch_next`, `batch_foreach_safe` | `Batch::pop`, `Iterator`; successor saved before returning a node |
| `mpsc_queue_restore_batch` | `restore`, `restore_with_wait` |
| not-queued marker | `Chain::poisoned`, `poison`, `is_poisoned` |
| daemon kind values and all four state bits | `daemon::Kind`, `State`, constants |
| `_mpsc_daemon_queue_enqueue` state logic | `DaemonQueue::enqueue` returns `WakeAction` |
| `_mpsc_daemon_queue_drain` portable loop | `DaemonQueue::drain`, `DrainHooks`, `Event` |
| daemon activation | `activate` |
| daemon cancellation transition | `request_cancel`, `CancelAction`, final `DrainResult::Canceled` |
| batch-end callback | `Event::BatchEnd`, without an invalid pointer sentinel |
| enqueue/drain lost-wakeup suppression | begin/finish transitions, repeated draining, wait installation/clear hooks |
| cancellation-only wakeup correction | `State::begin_drain` preserves cancellation without leaving `WAKEUP` set |

`Queue` retains the two-pointer upstream core layout, verified against C on
the Linux LP64 host. `DaemonQueue` intentionally **does not** claim the C daemon
structure's ABI: thread handles, target linkage and callback context belong
to the kernel backend wrapper that remains to be integrated.

## Safety and synchronization contract

- Initialize queues once **after pinning**. The empty tail points into the
  queue itself, so moving initialized storage is invalid.
- A producer owns every node in the list before appending. Nodes remain alive
  and address-stable until returned by `Batch::pop`. A node cannot be enqueued
  twice or placed in two queues simultaneously.
- Consumer queue operations are serialized. A detached batch can be processed
  without holding the queue's consumer lock. `Batch` deliberately does not
  assert `Send` for arbitrary user payloads.
- Save the successor before freeing or re-enqueueing a node. `Batch::pop` and
  the daemon drain do this. Callers of the raw C ABI must do it themselves.
- The algorithm is **not linearizable** across the tail-exchange/publication
  gap. The consumer can wait for a producer. Kernel integrations must disable
  preemption for the protected producer interval where upstream requires it.
  `PendingAppend` publishes on ordinary drop; deliberately forgetting it can
  leave the consumer blocked forever.
- Default waiting uses `core::hint::spin_loop`; explicit wait callbacks can
  implement an architecture-specific wait hint. This is not an implementation
  of XNU's `hw_wait_while_equals_long` machine behavior.
- The C dependency-token optimization is replaced by acquire operations.
  Producer exchange is strengthened from release to acquire-release, and
  predecessor publication from relaxed to release. This establishes Rust
  initialization/payload happens-before edges without relying on an implicit
  hardware dependency. The consumer's **SeqCst** tail exchange is retained.
- Daemon hooks must not unwind or recursively drain the same queue. Before
  cancellation, stop/join producers. Install the cancellation wait before
  requesting cancellation. A returned cancellation result is a signal for the
  backend, not proof that the worker has already exited.

## Optional C ABI

`--features c-abi` exports:

- `mpsc_queue_dequeue_batch`
- `mpsc_queue_batch_next`
- `mpsc_queue_restore_batch`
- `xnu_mpsc_queue_init`
- `xnu_mpsc_queue_append`
- `xnu_mpsc_queue_append_list`

The first three retain the upstream public C names. **Do not link them with
the original definitions.** The three prefixed helpers correspond to
header-only C operations. `DependencyToken` follows the actual
`os_atomic_dependency_t` one-`unsigned long` struct, not an invented pointer
parameter. A real C caller drives all six Rust exports in the host tests.
This feature does not edit XNU's Makefiles, replace call sites, link a kernel,
or implement the daemon C ABI.

## Verification

From the XNU checkout, with the shared toolchain available:

```sh
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-mpsc
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-mpsc --all-features
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-mpsc --all-features --release
cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-mpsc --all-targets --all-features -- -D warnings
```

`upstream-reference` is a **host-only test feature**. `build.rs` extracts the
actual upstream inline producer functions and unmodified core consumer
functions, compiles them through a small C11 atomics portability shim, and
links that reference only when requested. It is not a handwritten alternative
algorithm and is not part of the default product. It requires a host `cc` and
`ar`; it must not be enabled for cross-target builds.

Tests exercise:

- FIFO, empty transitions, append lists, partial/full restore and cross-queue
  batch transfer; initialization and C ABI layout;
- deliberately held head/interior publication gaps and the restore/enqueuer
  race, with callbacks that release the pending append;
- 160,000 independently allocated nodes from eight concurrent producers with
  immediate consumer freeing and payload verification;
- 72,000 nodes from six concurrent list producers, including list contiguity;
- 20,000 nodes restored in partial batches during concurrent production;
- 20,000 repeated queue hops of a mutable **non-atomic** payload, with the
  queues as the handoff synchronization;
- daemon inactivity/activation, normal/cancellation-only wakeups, callback
  re-enqueue, batch-end re-enqueue, wait/cancel race and invalid transitions;
- two actual host worker threads performing 20,000 daemon ping-pong deliveries,
  followed by cancellation acknowledgement and joined worker lifetimes;
- 200,000 deterministic operation steps over two queues against the actual C
  reference, with four seeds and a reusable 256-node pool; partial restore,
  cross-queue movement, return values and node identity are compared;
- a C caller initializing and operating the exported Rust ABI.

AddressSanitizer and ThreadSanitizer runs are recorded in the shared handoff.
Host tests and cross compilation are not kernel execution, nor a formal
proof of every weak-memory interleaving or target-specific ABI.

## Remaining migration, not omitted scope

The full XNU goal still requires the following work for these files:

1. Bind the drain engine to real `kernel_thread_create`, named thread startup
   in `assert_wait`, thread wake/block/continue/terminate, and critical-thread
   option transitions. Preserve scheduler priority/error propagation.
2. Implement thread-call allocation, scheduling, cancel-wait and free using
   the real thread-call subsystem, not host stand-ins.
3. Implement nested queue ownership/embedded linkage and target dispatch,
   including hierarchy cancellation. The state engine has nested semantics;
   it does not create the hierarchy or choose its adopter callbacks.
4. Install the deferred-deallocation global queue and registration API, then
   migrate turnstile, workqueue and thread adopters. These APIs must not be
   represented as no-op stubs.
5. Integrate preemption flags, machine waiting, kernel panic/error conventions,
   and the original C symbol/structure ABI as required by migrated callers.
6. Select Rust objects in the Apple build and remove duplicate core C symbols
   only after link-time coverage is reviewed. Validate arm64/arm64e and x86_64,
   any pointer instrumentation, and actual kernel execution.
7. Run the original in-kernel ping-pong/sysctl test, including its timing and
   timeout behavior, and the workload/device regressions of real adopters.

This crate leaves all upstream files intact as the reference baseline. These
remaining obligations are a handoff, not an assertion of complete parity.
