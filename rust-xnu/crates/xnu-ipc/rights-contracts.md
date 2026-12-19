# Selected native Mach rights and notification contracts

The follow-up [Worker D review](../../verification/vphase-d/contracts.md) adds
per-function contracts, a complete pinned-source line ledger, and a deterministic
mock-only lookup interleaving test. It does not change gates or certify native
SMR/concurrency/boot. The original assertion-configuration difference remains.

Pin: f6217f891ac0bb64f3d375211650a4c1ff8ca1ea. Public C signatures, Mach errors,
policy enums and native layouts are retained. The private Rust ABI uses opaque
handles/scalars only. Default original C is retained, not a claimed replacement.

| Actual ipc_right entry point | Locks, ownership and error/output behavior |
|---|---|
| lookup_read(space,name,bits*,object*) | No caller lock. Index zero gives INVALID_NAME and zero/null outputs before SMR/space checks. All other failures preserve outputs. Hazard-protected table/volatile object acquisition, native pre-lock barrier, native object lock, then table reload and entry identity/generation/type validation. Failure releases acquired lock before leaving SMR; success leaves SMR and returns the original held-object lock obligation. No reference is fabricated. |
| lookup_write(space,name,entry*) | Native write lock. Dead space INVALID_TASK; absent entry INVALID_NAME. Both failures unlock and preserve output. Success retains lock. Calls accepted native ipc_entry_lookup boundary. |
| lookup_two_write(space,name1,entry1*,name2,entry2*) | One space lock, first-name lookup before second. Dead space INVALID_TASK without guard. Name failure unlocks before the matching native INVALID_NAME guard, no partial output. Success writes outputs in original order (including aliasing). |
| reverse(space,port,name*,entry*) | Active locked space and active locked port remain locked. Receiver lookup preferred; otherwise original reverse hash. False preserves outputs. No right/ref change. |
| request_cancel(port,name,entry) | Space write-locked, active port locked. Clears entry request before native cancellation, returns existing send-once right. No request returns null. Does not mark entry modified itself. |
| inuse(entry) | Locked-space type-mask query only. |
| check(space,port,name,entry,reason) | Space remains write-locked. Locks port. False retains port lock, including exact inactive send-once KMSG-destination/no-request exception. True decrements send or send-once count, deletes pure-send reverse mapping, clears pinned bit, converts to dead name and saturates outstanding-notification uref, clears request/object, unlocks port, then marks entry modified. Dead port reference is deliberately left for caller. |
| terminate(space,name,entry) | Dead unlocked space, exclusive termination access. No freelist deallocation or reverse hash removal. Cancels live-port request, captures no-senders token, consumes pset/receive/send-once/send reference with native lock handoffs, emits no-senders then port-deleted, hollows object/type preserving generation/roll bits. Native strange-type unreachable remains. |
| destroy(space,name,entry) | Active write-locked space; always returns unlocked. Guarded receive with nonzero context returns INVALID_RIGHT before pinned check. Active pinned right returns INVALID_CAPABILITY. Both errors unlock port then space, invoke native guard, consume nothing. Successful request cancellation/hash deletion/entry deallocation occurs before space unlock; original send count, no-senders capture, object destruction/ref release, and notification order follow. |
| info(space,name,entry,type*,urefs*) | Active write-locked space; always unlocks. Receiving/active-send request bits are read under native port lock. Dead send conversion recaptures entry bits then releases caller-owned dead port ref after space unlock. Returns SUCCESS with native type/request flags and urefs, preserving ordered output writes. |

Rust invariant assertions remain unconditional; mandatory native release/policy
checks and guard exceptions are not replaced by a host model or omitted.

## Notification bodies and retained dependencies

- dead_name, send_possible, port_deleted, no_senders_mqueue: original unlocked
  active-port eligibility optimization. Active uses the corresponding native
  MIG constructor; dead releases the send-once. Either path consumes one right
  and ref; the intentionally ignored native return value stays ignored.
- port_destroyed: unconditional native MIG transfer of notification send-once
  and receive-right refs. No invented active-port optimization.
- no_senders_prepare: type read and held-port assertion; live permitted kobjects
  get an extra ordinary ref plus make-send snapshot. Ordinary stored requests
  require the native release-policy assertion and transfer their send-once
  token, clearing the stored request. Empty result remains entirely zero.
- no_senders_emit: null no-op, otherwise dispatch by token reference kind.
  no_senders_kobject conditionally invokes native callback then always releases
  its ordinary ref. The ordinary token consumes send-once via mqueue routing.
- send_once_and_unlock: clears reply context first; dead, kernel-space and
  kernel-full decisions remain ordered. Native release or kobject service
  consumes and unlocks, otherwise unlock precedes native MIG send-once.

Native services not ported here: SMR publication/retirement and real concurrent
loads, waitq/zone/object lifecycle, port-set destruction, policy implementation,
port counters/refcount backend, reverse hash kernel integration, entry growth,
MIG-generated constructors/delivery, kernel-object implementations, native Mach
trap/copyin/copyout and all remaining task/thread/host paths. Accepted entry,
kmsg and scheduler candidates are reused via their existing unchanged boundary.
Host differential fixtures model those services, not their real execution.

Per-path states are in domain-inventory.tsv and mach-domain-inventory.tsv.
Native SDK/KDK translation/link, ARM64e PAC, SMP hazard/lock lifetime, actual IPC,
interrupt-observable order, performance and hardware boot remain unverified.
