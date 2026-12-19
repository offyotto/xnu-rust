# Worker D: concurrency parity contracts

Scope: ten `ipc_right` bodies, nine scheduler wait/wake/handoff/quantum bodies,
and three compressor-pager entrypoints. Pin:
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea` (`upstream-baseline`). Reviewed integration
base: `681ecdb1a52b5e9dd364fac897e257c7237c84f2`.

**Disposition: HOLD.** Slice 1 has no boot evidence. These hooks have not been
handed to Worker A, enabled, merged, or pushed. No production source or gate is
changed by this review. Host parity is not native SMP, SMR, PAC, waitq, pager
backend, target-link, or boot verification.

## Evidence and meaning of parity

`line-audit.tsv` records every one of the 1,238 source lines (including comments
and declarations) in these 22 pinned functions, the corresponding Rust/native
adapter locations, and the review result. `review_map.py --check` checks complete
coverage, provenance, and that 13 production/adapter files remain byte-identical
to the integration base. The semantic findings are manual review, **not** a
generated equivalence proof. C primitive contracts remain assumptions.

Tests compile actual pinned C, actual current gate-off C, and actual gate-on
C/Rust, not a hand-rewritten lookup algorithm. The line review includes the
native adapters and public output marshalling. Values and public ABI widths are
checked by existing adapter static assertions. Native macro configurations and
fatal execution are not fully reproduced by the host fixtures.

Findings that prevent an unconditional "identical" claim:

1. `right_ffi.rs` uses 35 unconditional Rust assertion macros. The corresponding
   ordinary C assertions can be configured out. Valid-state predicate parity is
   established; disabled-C-assert fatal-path parity is **not**. One duplicated
   C positive-uref assertion in `ipc_right_check` is represented by the earlier
   equivalent Rust assertion, not a second diagnostic site.
2. Pager get's final C `assert(slot_p != NULL)` is represented by the already
   established `Some(slot)` control-flow invariant, not an assertion call.
   The need-block assertion remains a native, configuration-sensitive callback.
3. Pager outputs must be distinct/exclusively writable and inaccessible through
   callbacks while borrowed by Rust. The inspected fault/pageout callers use
   distinct local integers. Unavailable/proprietary callers are not certified.
4. Native callbacks preserve the public probes and policy/lock/ref primitives,
   but host traces are observations of a mock backend, not interrupts or
   lockless observers on hardware. The scheduler's no-op configuration adapters
   introduce private ABI calls with no corresponding public probe, not extra
   scheduling actions.

`S` means a space lock; `O` an IPC object/port message-queue lock; `T` a scheduler
thread lock. "Unchanged" means obligations held by the caller are retained.
References below distinguish object lifetime references from Mach user/right
counts and scheduler runnable counts. "No probes" means no direct trace probe
in the selected body; called native services may have their own instrumentation.

## IPC rights

### ipc_right_lookup_read

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry | None. Native space lifetime and valid writable outputs required. |
| Locks on exit | Success transfers one held, active `O` lock; no `S`. Failure leaves no newly acquired lock. Post-lock failures unlock `O` **before** SMR leave. |
| SMR | Index zero: no enter. Every other path: one enter and one leave. Initial table/object acquisition, table reload, entry identity/bits validation all occur while entered. Success leaves before publishing outputs. |
| References | No reference/right-count increment or decrement. A held object lock is an obligation, not a newly fabricated reference. |
| Return/output paths | Index zero: `KERN_INVALID_NAME`, writes `bits=0`, `object=NULL`. First or second table null: `KERN_INVALID_TASK`, outputs untouched. Initial index absent, null object, failed allow-invalid lock, reloaded object mismatch, generation mismatch, or no right type: `KERN_INVALID_NAME`, outputs untouched. Success: `KERN_SUCCESS`, bits then object outputs, object stays locked. |
| Asserts/panics | No explicit body assertions/panics. Native SMR/table/lock preconditions remain. The second unchecked index relies on tables never shrinking. |
| Probes/ordering | No direct probes. Native pre-lock ordering barrier remains between volatile object load and object-lock attempt. Table reload after lock is retained. |

### ipc_right_lookup_write

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | None on entry. Acquires `S` write lock. Success retains it; every failure unlocks it. |
| SMR | None. |
| References | No changes. |
| Return/output paths | Dead space: `KERN_INVALID_TASK`; absent/generation-invalid entry: `KERN_INVALID_NAME`. Both preserve `entryp`. Success writes entry and returns `KERN_SUCCESS`. |
| Asserts/panics | `space != IS_NULL`; same predicate, unconditional in Rust. Native entry lookup preconditions retained. |
| Probes | None; no invalid-name guard in this single-name function. |

### ipc_right_lookup_two_write

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | None on entry; one `S` write lock covers both lookups. Success retains it; failure unlocks before guard notification. |
| SMR | None. |
| References | No changes. |
| Return/output paths | Dead space: `KERN_INVALID_TASK`, no guard. First/second lookup miss: `KERN_INVALID_NAME`, guard for the corresponding name only. Every failure preserves **both** outputs. Success writes first then second, preserving valid alias semantics, returns `KERN_SUCCESS`. |
| Asserts/panics | Nonnull space, unconditional in Rust. |
| Probes | No direct trace probe. Native `mach_port_guard_exception(name,0,kGUARD_EXC_INVALID_NAME)` after `S` unlock on a name miss. |

### ipc_right_reverse

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Active `S`, read or write, plus active locked port `O`; both retained on every return. |
| SMR | None. |
| References | No changes. |
| Return/output paths | Receiver-in-space path has priority; publishes receiver name then entry and returns true. Otherwise native reverse hash may publish send entry and returns true. Hash miss returns false and preserves outputs. No Mach error code. |
| Asserts/panics | Active space; native `require_ip_active` and `ip_mq_lock_held`. Receiver name nonzero, entry nonnull, receive bit present, port identity. Hash result entry nonnull, pure-send type, port identity. Ordinary predicate checks become unconditional Rust assertions; native required checks remain native. |
| Probes | None. |

### ipc_right_request_cancel

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Active space write-locked and active port locked; both retained. |
| SMR | None. |
| References | Transfers existing notification send-once right/reference from native request cancellation to caller; does not manufacture or release one. |
| Return/output paths | No request: returns `IP_NULL`. Request: clears entry request before native cancel, returns its token. No status failure or output-pointer arguments. Entry request is zero afterward. |
| Asserts/panics | No direct assertions. Retains native cancellation invariants. Does not call `ipc_entry_modified` itself. |
| Probes | None. |

### ipc_right_inuse

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Active space write-locked; unchanged. |
| SMR | None. |
| References | No changes. |
| Return/output paths | Returns whether the entry type mask is nonzero. No failure or output mutation. |
| Asserts/panics | None directly. |
| Probes | None. |

### ipc_right_check

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Active `S` write lock, port initially unlocked. Acquires `O`. False retains `O`; true unlocks it before marking entry modified. `S` retained in both cases. |
| SMR | None. |
| References | True decrements send or send-once count, removes pure-send reverse mapping, but intentionally leaves the dead-port lifetime reference for caller. Outstanding notification adds one dead-name uref unless already pegged. False changes no counts. |
| Return/output paths | False for active port, or exact inactive send-once/KMSG-destination/no-request exception. Otherwise true with entry converted to dead-name, pinned/type bits cleared, object/request cleared, original generation/roll and saturated urefs preserved. No Mach errors or output pointers. |
| Asserts/panics | Active space, matching port; on conversion no receive bit and positive urefs; pure send or send-once (the latter exactly one uref). Same predicates; Rust unconditional; duplicated positive-uref assertion subsumed. |
| Probes | None. Native hash deletion is after right-count decrement; modified notification after object unlock. |

### ipc_right_terminate

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Dead, unlocked space with exclusive termination access. Port/pset lock acquired only for its branch and consumed/unlocked by native destruction/notification or explicit unlock. Space remains unlocked. |
| SMR | None. |
| References | Dead-name: none. Pset: destruction consumes entry ref. Send: decrement send count; ordinary send releases entry ref after unlock. Receive: native destroy consumes ref and receive ownership. Send-once: native notification consumes right/ref and unlocks. No-senders kobject capture temporarily adds one ref, emission releases it; ordinary no-senders transfers and consumes an existing send-once/ref. A canceled request's existing send-once/ref is consumed by port-deleted. |
| Return/output paths | Void, no normal failure. Cancels request only for active port. Does **not** remove entry from freelist/reverse hash. After branch, clears object and keeps only gen/roll bits. Dead-port request-index remnants follow pinned C; do not invent a cleanup. |
| Asserts/panics | Dead space. Dead-name null object/no request; pset no request; receive name/space match; plain send not in this receiver space. Unknown type calls native `ipc_unreachable("ipc_right_terminate: strange type")`. Ordinary assertions unconditional in Rust. |
| Probes | None directly. No-senders emission precedes port-deleted emission. |

### ipc_right_destroy

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Active `S` write lock. Returns with `S` unlocked on every normal path. Port/pset branch acquires `O`; errors unlock port then space; successful native consumption unlocks object. |
| SMR | None. |
| References | Errors consume none. Dead-name dealloc has no object ref. Pset consumes one. Port entries cancel active request, delete pure-send reverse mapping, deallocate under locks, unlock space, decrement send count if present, then consume original entry ref/right through destroy/send-once/send release. Kobject no-senders capture/emission adds then releases one temporary ref; ordinary no-senders and canceled port-deleted notifications consume their existing send-once/ref tokens. |
| Return/output paths | Guarded receive with nonzero context: `KERN_INVALID_RIGHT`, no mutation. Active pinned send: `KERN_INVALID_CAPABILITY`, no mutation. Guard check precedes pinned check. Every other defined branch returns `KERN_SUCCESS` after destruction. No output pointers. |
| Asserts/panics | Active space; dead-name null/request; pset nonnull/active/no request; dead port cannot own receive; native require-active receive and in-space check; plain send not in receiver space. Unknown type retains native strange-type unreachable. Rust ordinary asserts unconditional. |
| Probes | Native destroy/pinned guard exceptions after both unlocks; no direct trace probe. Request/hash/dealloc precede space unlock; no-senders precedes port-deleted. |

### ipc_right_info

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Active `S` write lock. Receive request path temporarily locks `O`. Send branch uses check, unlocking active `O` before `S`; converted dead case already has unlocked `O`. Always returns with `S` unlocked. |
| SMR | None. |
| References | Only converted-dead send/send-once path releases the caller-owned dead-port ref, after space unlock. Other paths no ref change. `check` may update right/uref counts as above. |
| Return/output paths | `KERN_SUCCESS` only. Outputs combined type/request flags, then urefs; dead conversion reloads bits first. Public C scalar-local marshalling preserves valid aliased type/urefs output order. No normal failure path. |
| Asserts/panics | Receive port valid; native require-active while locked; converted entry dead-name type; inherited check assertions. Ordinary Rust assertions unconditional. |
| Probes | None directly. |

## Scheduler wait, wake, handoff, quantum

These bodies neither enter SMR nor replace waitq, timer, pset, CPU switch,
work-interval, ledger, or scheduler-policy implementations. Native callback
lock/interrupt rules still apply. Raw handles do not create `&mut Thread` or
retain borrowed foreign fields across callbacks.

### thread_timer_expire

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Timer interrupt context, interrupts disabled, no thread lock held initially. Acquires `T`; clear-wait may drop/reacquire it; releases `T` on return. |
| SMR | None. |
| References/counts | No lifetime ref operation. `wait_timer_active--` occurs after callback using a fresh read, including possible rearm during lock drop. |
| Return/output paths | Void; no normal failure. If armed, clears armed **before** `clear_wait_internal(THREAD_TIMED_OUT)`. Unarmed still decrements active and unlocks. |
| Asserts/panics | Native thread magic and interrupts-disabled assertions before lock; unchanged macro behavior. |
| Probes | No direct body probe. Native clear-wait can emit its own callbacks. |

### thread_unblock

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | `T` held at splsched; retained. Current-thread stability and native callback contracts unchanged. |
| SMR | None. |
| References/counts | No thread lifetime ref. Armed timer cancel decrements active only if cancellation succeeds. Runnable count increments exactly when old state lacked `TH_RUN`; otherwise relaxed read only. Power wake ledgers/counters preserved. |
| Return/output paths | Returns true only when newly runnable; false when already running. Both store wait_result, clear wait/uninterruptible/wait-report/waking and set RUN, cancel armed state, update RT deadline if applicable, clear quantum/computation/reason/block hint, and perform source-ordered power accounting. No error output pointers. |
| Asserts/panics | Newly runnable: native monotonic-time check. Already RUN: native not-IDLE assert. Native counter narrowing retained; deadline addition wraps as C uint64. |
| Probes | RT `MACH_SET_RT_DEADLINE`; interrupt/noncallout `DTRACE iwakeup`; configured ready-only KPERF with original boolean_t value; final `MACH_MAKE_RUNNABLE` then `DTRACE wakeup`. Native AUTO_JOIN branch unchanged. |

### thread_allowed_for_handoff

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | `T` held, IPC locks may be held; unchanged. |
| SMR | None. |
| References | None. |
| Return/output paths | True iff global direct handoff enabled and both target/current threads realtime; otherwise false. No output mutation/failure code. |
| Asserts/panics | None directly. |
| Probes | None. |

### thread_go

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | `T` held, interrupts disabled/splsched, IPC locks may be held; waitq already removed and safe point cleared. Retains caller locks. |
| SMR | None. |
| References | Newly runnable allowed direct handoff adds one thread reference **before** publishing `self->handoff_thread`; chosen_processor set afterward. Other branches no lifetime ref change. Runnable/timer counts inherited from unblock. |
| Return/output paths | Void. If unblock false, no enqueue/handoff. If true: optional backtrace, then allowed/requested handoff or `thread_setrun(PREEMPT|TAILQ)`. No normal error. |
| Asserts/panics | Native magic, not safe point, no wait event/waitq, no terminate states, WAIT set, started implies WAKING, owned lock, disabled interrupts. Handoff asserts destination slot null after reference acquisition, as pinned C. |
| Probes | All unblock probes; configured wakeup backtrace only newly runnable. Native setrun instrumentation retained. |

### thread_mark_wait_locked

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | `T` held at splsched; retained. |
| SMR | None. |
| References | None; no runnable-count change here. |
| Return/output paths | Masks/clamps interruptibility against options. Waiting path sets WAIT and applicable UNINT/WAIT_REPORT, safe point, transfers pending block hint, clears pending hint, writes/returns `THREAD_WAITING`. Abort path selectively clears safe-abort flags, clears pending hint, writes/returns `THREAD_INTERRUPTED`; does not publish WAIT. No output pointers. |
| Asserts/panics | Original native idle-thread panic and invalid preexisting-state assert. Waiting path original block_hint==0 assertion. C macro configuration retained. |
| Probes | `DTRACE sleep` only when taking waiting branch and not terminating; exact placement before state publication. |

### thread_interrupt_level

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | No explicit lock acquisition; caller's current-thread interrupt-mask ownership unchanged. |
| SMR | None. |
| References | None. |
| Return/output paths | Replaces masked current options level, preserving other bits; returns old masked level. No failure. |
| Asserts/panics | None directly. |
| Probes | None. |

### thread_run_queue_remove_for_handoff

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Called at splsched with target initially unlocked. Locks `T` **before** current processor query; native remove may acquire/release pset lock per original API; always unlocks `T`. |
| SMR | None. |
| References | No acquire/release; caller-provided lifetime obligation retained. |
| Return/output paths | Returns target only if bound-CPU, configured SMT, both non-RT priorities, configured cluster checks pass, and native runqueue removal succeeds. Otherwise NULL. No output-pointer writes. |
| Asserts/panics | No direct body assertions; retained native queue-removal assertions/publication contract. |
| Probes | None directly. |

### thread_prepare_for_handoff

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Called at splsched. SETRUN_NEEDED path obtains current processor **before** locking `T`, always unlocks. Other path delegates to remove-for-handoff. |
| SMR | None. |
| References | No acquire/release; no fabricated ownership for returned raw handle. |
| Return/output paths | Without SETRUN_NEEDED returns removal helper result. With flag: bound/SMT/cluster eligible target returned; otherwise native setrun(PREEMPT|TAILQ), then NULL. No RT exclusion added to flagged path. |
| Asserts/panics | No new direct assertions; retained native setrun/remove assertions. |
| Probes | None directly. |

### thread_quantum_init

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | No explicit lock change. Original caller's thread/current-CPU scheduler ownership retained. |
| SMR | None. |
| References | None; quantum is scheduling state, not a lifetime ref. |
| Return/output paths | Void. RT uses capped computation, fixed uses capped policy quantum, all remaining modes use policy quantum. Optional CPU-limit cap applied only for positive remaining; zero left to native ledger sleep. Stores native uint32 quantum after assertions. |
| Asserts/panics | Native `assert3u(quantum,<,UINT32_MAX)` then `assert3u(quantum,>,0)`. No added Rust assertion/panic. |
| Probes | None directly. Policy/ledger callbacks remain native. |

## VM compressor pager

These three bodies do not acquire/release a caller VM-object lock, begin/end a
paging/activity reference, or enter SMR. Their native slot lookup/compressor
callbacks retain internal locking/allocation and slot lifetime rules; there is
no Rust replacement for those rules. `vm_fault.c:1750-1770` uses busy-page plus
paging reference with object unlocked; `vm_fault.c:5580-5603` retains the object
lock and uses nonblocking semantics; KDP uses its existing debugger protocol.
`vm_pageout.c:4500-4534` retains activity/page ownership while object unlocked,
then relocks for accounting. Rust callbacks do not create a borrowed view of
the shared pager/slot structures.

### compressor_memory_object_data_request

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Original memory-object/pager lifetime and serialization; no new outer lock/handoff. Native slot lookup's internal lock protocol retained. |
| SMR | None. |
| References | No ref/right count change; entry statistic increments once. |
| Return/output paths | Presence-only query: out-of-range, missing slot, or empty slot returns `KERN_FAILURE`; occupied slot returns `KERN_SUCCESS`. No outputs. Slot lookup remains before range check. |
| Asserts/panics | Original bad-alignment panic; offset conversion overflow panic with original `KERN_FAILURE` fallback; native pager lookup guard; nonzero-length `compressor: data_request` panic. These are fatal contracts, not ordinary error returns. |
| Probes | No direct triage probe. |

### vm_compressor_pager_get

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Caller-specific fast/slow/KDP VM protocol above unchanged. Native slot/compressor callback locks retained, no outer Rust lock. |
| SMR | None. |
| References/counts | No pager/object lifetime ref change. `delta=0` initially; only successful consuming read decrements delta to -1. C_KEEP/occupied success stays zero. Caller later applies object accounting. |
| Return/output paths | Overflow guard: delta already zero, fault untouched, fatal panic then original `KERN_MEMORY_ERROR` fallback. In-range checks set default `DBG_COMPRESSOR_FAULT` even on ordinary range/presence failure. Out-of-range: `KERN_MEMORY_FAILURE`; absent/empty: `KERN_MEMORY_ERROR`; decode <= FIRST_FAIL: `KERN_MEMORY_FAILURE`; NEED_BLOCK: `KERN_FAILURE`; successful swapped-in: SUCCESS and SWAPIN fault; other defined nonfailure results retain SUCCESS/default fault. All failures delta zero. Backend flags forwarded intact, deriving PAGE_UNMODIFIED when needed. |
| Asserts/panics | Native overflow/pager guards. NEED_BLOCK asserts C_DONT_BLOCK in native C with original configuration. Final C nonnull assert is dominated by Rust established Some branch rather than a separate diagnostic. |
| Probes | OUT_OF_RANGE(arg=0), NO_PAGE(arg=0), DECOMPRESS_FAILED(original signed result cast to uintptr_t) triage; **none** for retriable NEED_BLOCK. Default fault store precedes backend read; swapin upgrade follows it. |

### vm_compressor_pager_put

| Contract field | Pinned C and Rust result |
|---|---|
| Locks on entry/exit | Pageout's activity/page ownership retained; object lock not newly acquired. Native allocate-slot, free, compressor locks/serialization unchanged. |
| SMR | None. |
| References/counts | No pager/object lifetime ref change. Delta zero first; existing slot free gives -1 regardless of ignored free result; successful new write adds +1. Replacement failure may therefore return delta -1. Caller applies accounting later. |
| Return/output paths | Native pager lookup precedes overflow guard. Overflow: fatal panic, delta zero, original `KERN_RESOURCE_SHORTAGE` fallback. Missing allocated slot: private missing flag causes original native out-of-range panic, delta zero. Otherwise backend return passed through exactly; success delta 1 new/0 replacement, failure delta 0 new/-1 replacement. Scratch/current-head and all flags forwarded unchanged. |
| Asserts/panics | Original offset overflow, pager lookup and missing-slot native panics. No invented slot-range check or unconditional Rust panic. |
| Probes | No direct triage probe; put statistic increments once before guards. |

## Deterministic mock-space interleaving regression

Entry point:

```sh
CARGO_TARGET_DIR="$PWD/rust-xnu/target/verify-d" ../../with-rust cargo test \
  --manifest-path rust-xnu/Cargo.toml -p xnu-ipc --all-features \
  --test right_interleaving --offline -- --nocapture
```

The optional test-only scheduler in `tests/right-host.h` has six reader yield
points: before first table acquire (A), after A, after volatile object read and
barrier, after successful object lock (L), after table reload, after SMR leave.
At each configured point a mock growth (G) and/or entry mutation (M) may run.
G takes the mock space lock, copies the old table, grows its count 4 -> 8, and
publishes the new table. M takes both mock space and original-object locks. If
the reader already holds O, M is recorded as **blocked**, not performed through
the lock. The bounded model ends at reader return; it does not claim writer
completion or fairness after caller unlock. Retired table memory stays allocated
until fixture teardown, satisfying the modeled SMR lifetime without modeling
native reclamation.

Three mutations cover user-reference increment, entry removal with one send/ref
consumed, and abstract remove/recreate with a different generation and the same
object (net-zero reference change). These are mock transactions, not kernel
syscalls or a live race trigger. All 256 generation/roll bytes and all 6x6 yield
placements are enumerated: **27,648 schedules**, each applied identically to
pinned C, gate-on Rust via real C wrappers, and gate-off C (**82,944 executions**).
There are **2,304 A-G-M-L schedules** and **13,824 blocked-writer observations**.

Comparisons include exact result, complete dumped fixture state, native-service
event order, captured first/second table identities, old/new entry bits, and
model scheduling observations. Independent assertions check result/output
values, no escaping space lock, object lock iff success, balanced SMR, reader
reference/right conservation, unchanged sentinel outputs on failure, and that
every A-G-M-L case uses the refreshed table while retaining stale old-table bits.

The existing rights suite separately covers termination, absent index/null
object/failed lock, generation/type rejection, all cleanup branches and aliases.
The new model **does not** model CPU weak memory, native `smr_entered_load`, PAC,
real concurrent allocation/retirement, lock starvation, or on-device scheduling.
It establishes bounded functional parity, not production concurrency safety.

## Remaining acceptance gates

- Native SDK/KDK translation units and target kernel link.
- Native assertion configuration, fatal diagnostics, and unavailable callers.
- Actual SMR publication/retirement and weak-memory ordering; PAC/ARM64e.
- Waitq/timer interrupt lock-drop/rearm and pset/CPU ownership on hardware.
- Native compressor slot/backend lifetime and page/object accounting integration.
- Stack/latency/performance and actual slice-1 boot evidence.

No gate is relaxed by this report. All runtime hooks remain disabled candidates.
