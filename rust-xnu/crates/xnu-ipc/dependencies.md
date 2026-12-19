# Mach IPC source / dependency ledger

All paths below remain in the complete rewrite scope. "Original active" is not
"excluded", "Rust covered", or "verified replaced". Global inventory remains
in the coordination notes. Headers continue to define the real kernel ABI.

| Paths under osfmk/ipc | Status / next dependency |
|---|---|
| ipc_entry.c / ipc_entry.h | This checkpoint ports ten bodies with an opt-in native caller bridge. Count/size allocator, grower sleep/wakeup, unlocked snapshots, rescan, SMR publication/retirement remain C. |
| ipc_hash.c / ipc_hash.h | Earlier xnu-ipc-hash reverse table reused by model and constants. Real C hash calls in rights/growth remain native; no whole-table PAC overlay. |
| ipc_space.c / ipc_space.h | Original active. Create/special spaces, refs, terminate/cleanup, lock/sleep, PRNG free-list shuffle, table retirement and resource limits still need migration. |
| ipc_right.c / ipc_right.h | Original active by default. Independent CONFIG_XNU_RUST_IPC_RIGHT gate covers read/write/two-name lookup, reverse, request_cancel, inuse, check, terminate, destroy, info. Allocation/deallocation/delta/destruct, copyin/out, guard/reply and copyin cleanup remain C. Native guards/pinned exception/SMR/refs retained. |
| ipc_object.c / ipc_object.h | Original active, unchanged entry callers now eligible for opt-in bridge. Object refs/state/labels, allocation, copyin/copyout and right-policy checks need Rust port. |
| ipc_port.c / ipc_port.h / port.h | Original active. Port state, waitq/turnstile, ownership, references, destruction, requests and special rights remain native. |
| ipc_pset.c / ipc_pset.h | Original active. Port-set membership, waitq links and prepost concurrency depend on scheduler. |
| ipc_kmsg.c / ipc_kmsg.h | Original active by default. Separate opt-in Rust circle enqueue/remove/concat and QoS propagation now connect existing mqueue and deferred-reaper callers. Allocation, message ownership, descriptors, OOL, trailer/validation, signatures and right cleanup remain native. Real waitq/concurrent operation remains unverified. |
| ipc_mqueue.c / ipc_mqueue.h | Original active. Send/receive ordering, limits, wakeups, sequence numbers, QoS and turnstile contracts require connected message-path work. |
| mach_msg.c / mach_port.c / mach_kernelrpc.c | Original active. Userspace Mach syscall/trap errors, guards/policies, copyin/out and capabilities remain unchanged. Coordinate BSD and ARM64 trap owners. |
| ipc_notify.c / ipc_notify.h | Original active by default. All nine C bodies plus no_senders_emit inline have an independent CONFIG_XNU_RUST_IPC_NOTIFY candidate. Native MIG message construction, actual port/queue operations and kobject service callbacks remain dependencies. |
| ipc_importance.c / ipc_importance.h | Original active. Task/message importance inheritance, boosts and port interactions need scheduler coordination. |
| ipc_voucher.c / ipc_voucher.h | Original active. Voucher managers, attribute controls, references, recipes and message semantics remain native. |
| ipc_eventlink.c / ipc_eventlink.h | Original active. Pair lifecycle, wait/signal handoffs, timeouts and scheduler integration remain native. |
| ipc_policy.c / ipc_policy.h | Original active. All authorization/filter/guard/service policies and current validation behavior must be preserved. |
| ipc_service_port.c / ipc_service_port.h | Original active. Service/connection port state and policy/labels remain native. |
| ipc_init.c / ipc_machdep.h / ipc_types.h | Original active. Boot initialization, platform contracts, allocations and public/private types remain native. |
| mach_debug.c / mig_log.c / Makefile | Original active. Debug/introspection, MIG logging and native build/export rules remain native. |

Outside this directory: Mach/MIG message and port headers; kernel task/thread/
waitq/turnstile/queue/refcount/SMR/allocator code; BSD policy/notifications;
VM map-copy/pager/OOL ownership; arch trap/atomic/PAC support; SDK/KDK toolchains.
These are dependencies, not implementations supplied by the host shim.

The VM and scheduler workers confirmed no interface changes at this checkpoint.
The BSD worker confirmed unchanged IPC entry/right callers. Sleep/wakeup with
inheritor, priority donation and waitq ordering are never approximated in the
production adapter. Queue contribution reuse now explicitly distinguishes `queue.h`'s sentinel
head from kmsg's `circle_queue_t`; the latter reuses common links/validation
through its own head adapter. BSD queue variants and MPSC publication remain
different data structures, not substitutes.
