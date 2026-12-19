# xnu-ipc: namespace lifecycle and connected kmsg queues

Baseline: Apple XNU `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.
This is **not a complete Mach IPC rewrite or a bootable kernel**. It moves a
connected entry-allocation/name-lookup/deallocation path behind an opt-in source
bridge and retains all remaining C implementations and policy callers.

## Covered connected path

`ipc_object_alloc` / `ipc_object_alloc_name` and `ipc_object_copyout_name` continue
to use their existing `ipc_entry_*` signatures. With
`CONFIG_XNU_RUST_IPC_ENTRY=1`, those entry calls reach the Rust implementation;
without that flag, exactly the original C bodies remain active.

Ported from `osfmk/ipc/ipc_entry.c`:

- `ipc_entry_name_mask`, `ipc_entry_make_gen`, `ipc_entry_next_gen`;
- `ipc_entry_lookup`, `ipc_entries_hold`, `ipc_entry_claim`;
- `ipc_entry_alloc`, `ipc_entry_alloc_name`;
- `ipc_entry_dealloc`, `ipc_entry_modified`.

`ipc_entry_table_count_max`, `ipc_entry_grow_table`, its grower/sleep/wakeup,
allocator, statistics and rescan/SMR publication helpers remain **C dependencies**.
All right construction, uref transitions, dead-name requests, reverse lookup
policy, immovability/pinning, port/object destruction, message validation,
copyin/copyout, OOL VM, and syscall policy remain in their original callers.
Entry reservation does not implement or grant a Mach right on its own.

## Layout and synchronization boundary

The `Space` trait exposes entry snapshots and field-specific writes. The kernel
adapter never casts a Rust struct to `ipc_entry`, `ipc_entry_table`, `ipc_space`,
`ipc_object`, or a waitq. Native C accessors retain allocator metadata, signed
pointer loads/stores, lock assertions, PRNG, resource-limit callbacks, trace,
and the existing `ipc_entry_grow_table` operation.

Entry zero's object/`ie_self` union is **not** read as `ie_object` by the bridge:
its self-pointer has a different PAC discriminator. Only its freelist metadata
is needed. No Rust pointer is converted to an integer in the real bridge.
Objects are opaque `*mut c_void` values; C performs authenticated assignments.

- Lookup: live active space, read or write lock held throughout.
- Hold/claim/dealloc: active space write-locked throughout; native object-lock
  conditions unchanged. Hold only checks capacity, it does not reserve.
- Allocation: initially unlocked. Success retains the write lock; errors leave
  it unlocked (or do not acquire it). A successful grow can mean the space died;
  Rust restarts and checks active state before any table access.
- Specific-name allocation: reject invalid rollover bits, index zero and
  out-of-range names in original order. Existing right returned only on matching
  generation. Interior free-list removal marks its predecessor for rescan.
- Claim consumes the exact existing two-bit random source only on generation
  overflow; named allocation always draws fresh rollover bits. No substitute RNG.
- Deallocation expects the caller to remove reverse mappings and outstanding
  requests. Generation and rollover bits survive; all right/uref/extended bits
  are cleared. Independent hash fields are never overwritten.
- Modified bounds and trace arguments preserve original behavior.

Internal invariant failures call the native kernel panic boundary, not a new
recoverable Mach error. Rust checks are always enabled (some original asserts
are debug-only). A corrupt free-list walk is bounded and panics instead of
looping indefinitely. Tests do not run malformed-state C cases. These are
fail-closed precondition differences, not new supported kernel input behavior.

The existing `xnu-ipc-hash` crate supplies name/generation constants/functions.
An independent lifecycle test composes real `ReverseTable` insertion, deletion
and rehashing with these allocation routines. Its serialized model is **not** a
substitute for the still-C concurrent entry-table grow/retirement algorithm.

## Connected kmsg queue checkpoint

`CONFIG_XNU_RUST_IPC_KMSG_QUEUE=1` independently redirects the existing
`ipc_kmsg_enqueue` / `ipc_kmsg_rmqueue` macros and the two
`ipc_kmsg_{enqueue,override}_qos` functions. The existing deferred-destroy
single-message and whole-queue wrappers also reach the same Rust ring mechanics.
Consequently the existing mqueue send/receive/remove and per-thread reaper
callers remain connected, with unchanged locking, returned QoS booleans and
right/message-validation policies. The reaper and message destruction remain C.

`circle::{enqueue_tail,dequeue,concat_tail}` port only those three mutations
from `osfmk/kern/circle_queue.h`. They reuse the existing
`xnu_libkern::queue::QueueEntry`, linkage insertion and live-link validation.
The head is explicitly **one pointer to the first node**, not a sentinel node.
C passes the address of that real pointer field. Link size/alignment/next/prev
layout is guarded by native static assertions; Rust never overlays a kmsg.
C callbacks compute enclosing-message offsets and access only its QoS byte.

- Caller retains exclusive access through the native mqueue lock or per-thread
  deferred queue ownership. Rust does not add a lock or emulate a waitq.
- All nodes and links must be live/stationary. Cross-queue membership and object
  lifetime remain unsafe caller obligations; backlink checks are not arbitrary
  address validation. The C bridge maps failures to the original linkage trap
  with the source's source/head/tail diagnostic address for original checks.
- Head advancement and null-link cleanup preserve the native circular layout;
  no C++/PAC metadata, message signature, descriptor or right is touched.
- The existing insertion helper adds a compiler fence, **not** an SMP barrier
  or a proof of debugger/interrupt-visible intermediate states.
- Concatenating a head with itself retains pinned C's defined behavior: ring
  unchanged, return true if nonempty and false if empty. Distinct heads must
  describe disjoint rings. Corrupt concatenations are validated before any
  mutation, rather than potentially clearing source before the native trap.
- Kernel-private validation/cleanup is required. The native opt-in gate fails
  compilation without `KERNEL_PRIVATE`; default source is unaffected.
- The QoS implementation preserves uint8 width, backwards propagation and the
  exact "head changed" return value, including empty-queue insertion with QoS
  zero. No QoS normalization or scheduler priority decision is added.

The separate `kmsg-ffi` Cargo feature exports the five `xnu_rs_ipc_circle_*` and
`xnu_rs_ipc_kmsg_*` bridge functions. It can be enabled without `kernel-ffi`:
the original namespace bridge feature keeps its previous meaning. Match each
Cargo feature to its C gate/callbacks, or enable both for a combined archive.
Full kernel archive/runtime integration remains the build owner's next gate.

Pinned-C tests compile the real circular-list header and original QoS bodies,
then compare actual changed C header macros/functions -> Rust -> C callbacks.
They cover 100,000 mixed operations across three queues; all 65,536 QoS byte
pairs; empty, singleton, head/middle/tail deletion; deferred single/whole queues;
self-concatenation; return values and every link/QoS/guard field. An independent
VecDeque/suffix model checks order, backlinks and QoS propagation. Default Rust
also runs 50,000 three-queue model steps plus self-alias and Rust-only malformed
live-link checks. Host kmsgs deliberately put links/QoS at different offsets
from native kmsgs to verify the callback boundary, not a claimed kernel layout.
The host thread queue uses TLS, so parallel test cases cannot share its state.
The gate-off QoS bodies and queue macros are checked byte-identical to the pin.

## Build gate and reproduction

The crate is `no_std`, allocation-free, and has no external package dependency.
The default build contains Rust only, including the unsafe circular-link API.
`kernel-ffi` exports the eight
`xnu_rs_ipc_*` bridge names declared by `osfmk/ipc/ipc_entry_rust.h`. Native
callbacks and the original public `ipc_entry_*` wrappers are implemented by
`ipc_entry_rust.inc`, included only with `CONFIG_XNU_RUST_IPC_ENTRY=1`.

The gate deliberately does **not** automatically enable a new kernel build or
supply a panic handler. Kernel integration must link this rlib into its Rust
runtime/archive (panic abort, never unwind through C) and supply all native
callbacks. Enabling the C gate without Rust linkage fails at link time. This
host lacks Apple's SDK/KDK and cannot verify a full native kernel build.

From the worktree root:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-ipc
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-ipc --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-ipc --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-ipc --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-ipc -- --check
../../with-rust cargo doc --manifest-path rust-xnu/Cargo.toml -p xnu-ipc --all-features --no-deps
```

`c-oracle` is a host-only feature enabling both bridge families. It reads the
immutable pinned source via
`git show` (so that commit must be available), compiles its unmodified entry
function bodies with explicit test-only platform contracts, and **also compiles
the actual opt-in slice from the changed `ipc_entry.c`**. Thus the differential
entry point is C public wrapper -> Rust FFI -> Rust algorithm -> native C
adapter, not a second manually transcribed algorithm. Default source selection
and resource-limit-disabled branches are additionally compile-checked. C `cc`
and `ar` are required only for this feature; cross builds reject it.

The test host replaces allocation/growth, lock implementation, object/waitq
state, entropy, resource notifications and tracing. It compares every entry
field (including untouched hash words), free/hashed counts, modification bounds,
random consumption, return/output values, lock counts/state, growth retries,
notification count and trace payload/digest. Opaque test object identities are
never dereferenced; this is not real kernel object lifetime validation.

Corpus: 72,000 mixed lifecycle iterations across six capacities; all 256 initial
generation/rollover combinations through 100 claim/free cycles each; lookup
masks/types; name error ordering; capacity/resource failure; termination during
growth; retry wakeups; C/Rust bridge record size/alignment/offset equality.
Independent tests: 36,000 namespace/reverse-table model iterations, 40 scheduled
growth/wake/termination/failure interleavings, predecessor rescan tracking and
Rust-only rejected invariant cases with unchanged storage.

Cross code generation (not link/target execution):

```sh
CARGO_HOME="$PWD/../../cargo-home" RUSTC_BOOTSTRAP=1 ../../with-rust cargo build \
  --manifest-path rust-xnu/Cargo.toml -p xnu-ipc --lib --features kernel-ffi,kmsg-ffi \
  --target TARGET -Z build-std=core,compiler_builtins
```

Targets: `aarch64-unknown-none`, `x86_64-unknown-none`, `aarch64-apple-darwin`,
`x86_64-apple-darwin`, `i686-unknown-linux-gnu`.

## Still unverified / handoff

Apple SDK/KDK C compilation and kernel link; ARM64e PAC runtime; real waitq,
SMR, table-growth race/interruption behavior; locked caller contracts; kernel
performance; actual Mach IPC rights/full messages/syscalls; hardware boot. Host
record-layout checks are only for the new private bridge records, never a claim
about complete XNU structures. The full-domain source dependency ledger is in
`dependencies.md` and `domain-inventory.tsv`; every pinned path under
`osfmk/ipc` stays tracked and original-active by default.

## Rights lifecycle candidate (worker 26)

`right-ffi` independently exports ten selected `ipc_right.c` implementations.
`CONFIG_XNU_RUST_IPC_RIGHT=1` redirects the actual native `ipc_right_*` entry
points for lookup_read/write/two_write, reverse, request_cancel, inuse, check,
terminate, destroy and info. It is disabled by default. Original remaining
rights/message/space callers thus reach the candidate without changing their
signatures. This is not a full file/subsystem or verified kernel replacement.

The boundary preserves space/port/object locks and unlock order, native SMR
entered loads and pre-lock barrier, PAC-qualified volatile/object/port loads,
uref saturation, pinned/guard refusal before consumption, reverse-hash deletion,
notification preparation and reference ownership. Native typed port/pset-to-
object helpers are used, not guessed structure offsets. The KMSG-destination
send-once exception is preserved exactly. `check` leaves the dead port reference
for its caller; `info` releases it; terminate/destroy consume exactly the
original references. No new borrow survives any callback, release or unlock.
The 35 direct translations of native `assert()` in this right-lifecycle
boundary are controlled by `cfg(xnu_mach_assert)`, set by the build script from
`MACH_ASSERT=0` or `1` (unset defaults to `0`). This is independent of Cargo
debug/release profiles. Assertion operands are not evaluated at `0`. Native
unreachable/panic hooks and the separate entry free-list checks remain fatal.

`c-oracle` additionally enables this bridge. The build reads immutable pinned
source and checks the **whole default ipc_right.c file** is unchanged after
removing candidate gates. It compiles all original bodies, actual gate-on
wrappers/adapters and gate-off bodies into the same differential test binary.
Six suites cover over 180,000 valid service transactions, all generation/roll
byte values, pegged urefs, active/dead ports, all copyin reasons, receiving and
send rights, port sets, guarded/pinned errors, notification/ref consumption,
aliased valid outputs and scheduled SMR table growth/termination/name changes.
The latter is a serialized model, not a concurrency test. State and ordered
native-service traces, output preservation and private record ABI are compared.
No malformed kernel-state C execution or security-exploit reproduction is used.

Fast entry point:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-ipc \
  --all-features --test right_differential
```

The host's different-layout fixtures model entries/ports, locked hash/entry
services, refcounts and notifications; they do not implement actual XNU SMR,
PAC, waitq, notification delivery, zone lifetime or Apple translation units.
The accepted entry and circular-kmsg gates retain their independent features.
Kernel archive selection must enable `right-ffi` iff selecting the new C gate;
there is no automatic shipping-build enablement. Native translation/link,
concurrent hazard ordering/lifetime, ARM64e and real Mach IPC/boot/performance
remain required gates. `mach-domain-inventory.tsv` retains the broader Mach
source/interfaces scope, including wholly unported task/thread/host paths.

Private declaration-only cross ABI check (Clang; not an SDK translation unit):

```sh
../../with-rust sh rust-xnu/crates/xnu-ipc/tests/check-right-abi.sh
```

The documented cross `cargo build` command can select all three independent
features as `--features kernel-ffi,kmsg-ffi,right-ffi`.

## Notification routing and ownership candidate

`notify-ffi` / `CONFIG_XNU_RUST_IPC_NOTIFY=1` replaces the control flow of all
nine `ipc_notify.c` bodies, and `ipc_notify.h`'s no_senders_emit inline. The
whole default C file and header are checked byte-identical to the immutable
pin. Original callers in rights, ports, message cleanup and kernel objects
now reach the gated candidate without any signature changes. Enable both
rights and notification features/gates to select the complete connected pair.

Native typed callbacks retain ip_active, policy and mandatory release assertion,
MIG notification constructors, object refs, port locks, kernel-object delivery
and native queue-full tests. Rust preserves notification eligibility (including
its explicitly racy optimization), send-once vs ordinary reference ownership,
no-senders prepare/emit token capture, reply-context clearing before any
send-once outcome, and kobject/kernel-full routing. Port-destroyed never gains
an active-port elision check. Delivery return codes remain intentionally ignored
because the native services consume the passed rights independently of them.

Four additional suites compare >30,000 valid transactions against pinned and
gate-off C through real changed wrappers and inline header. They cover active/
dead ports, native policy categories, kernel/full routing, make-send counters
at boundaries, notification receive-right consumption, ignored MIG error
returns, and death between no-senders preparation and emission. Independent
assertions check token kind and reference/right conservation. Invalid internal
policy/request states are not executed against C. Service callbacks model the
real contracts; this is not native delivery, IPC concurrency or lifetime proof.
The rights and notification host fixtures are separate differential harnesses;
linked execution against the actual port/zone/MIG/waitq implementations remains
an open integration gate, not silently substituted by a test fixture.

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-ipc \
  --all-features --test notify_differential
```

For all candidate exports, the cross-codegen feature list is
`kernel-ffi,kmsg-ffi,right-ffi,notify-ffi`. Apple-native translation/link,
PAC/SMR/SMP validation, actual Mach messages, target runtime and boot remain
unverified; this is still not a full Mach subsystem or kernel replacement.

Combined Rust + C AddressSanitizer check for both lifecycle suites:

```sh
../../with-rust sh rust-xnu/crates/xnu-ipc/tests/check-lifecycle-asan.sh
```

This instruments the Rust candidates and host C oracles/adapters, not the
shipped standard library or actual kernel. Leak detection is off for the traced
host environment; Clang's unused test-helper warning is the only suppressed
warning. Detailed lock/right/error contracts are in `rights-contracts.md`.
