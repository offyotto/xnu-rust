# xnu-mpsc-ring

Real bounded multi-producer/single-consumer byte transport, ported from
`osfmk/kern/mpsc_ring.c` and `.h` at pinned XNU
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.
This unit advances the shared full Rust kernel rewrite. It is **not** a whole
kernel, kernel ABI replacement, linked XNU image, or kernel-boot result.
No original source, build rule, or telemetry caller is changed.

Default: `no_std`, no allocator, no dependencies, and `forbid(unsafe_code)`.
`alloc` adds a fallible owned backing constructor using the embedding allocator.
`c-oracle` is a host-test-only feature and explicitly rejects cross builds.
64-bit atomic support is required, as on the intended ARM64/x86_64 targets.

## Interfaces and exact contracts

- `Storage<CAPACITY, WRITERS>` provides inline backing. `Ring::new` also accepts
  caller-owned slices of `AtomicU8` and `WriterSlot`. Both buffers are initialized
  only after dimensions validate: power-of-two bytes, 2..=2^29, 1..=255 writers.
  The entire backing remains exclusively borrowed for the ring lifetime.
- `Ring::producer(id)` claims a unique ID, returning a non-clonable `Producer`.
  Writer calls require mutable access to that handle; handles may move between
  threads with normal Rust synchronization. Duplicate claims fail, not block.
- `Producer::write` reserves the whole record with one successful packed
  head/tail CAS, copies both physical pieces if wrapped, then releases its hold.
  Competing producers never interleave record bytes. There is no record-format
  parser: the caller determines framing, exactly as with the original byte ring.
- `WriteReport::available_before` follows the source's pre-reservation return
  value. It **includes the permanently unused byte**. A write succeeds only if
  `length < available_before`; equality is Full. Success/failure is explicit in
  the Rust result. Zero-byte writes succeed with no position movement.
- `begin_write` provides a real split reservation/publication API; `PendingWrite`
  borrows the complete source until copying. Normal drop, including unwind,
  copies and publishes. Cancellation is intentionally unavailable because other
  producers may already have reserved later bytes. Aborting the process/kernel
  does not run destructors and is outside completion guarantees.
- `Ring::consumer` claims the sole `Consumer`. It returns one exclusive
  `ReadCursor` per read transaction. A head load and individual hold scans
  produce a safe conservative prefix, not an atomic global writer snapshot.
  Limits do not expand when newer writes arrive.
- `advance` either copies the entire destination or changes nothing. `commit`
  only records a local position. `finish` consumes through the last commit,
  not through any uncommitted advancement, and returns consumed bytes.
  `cancel` or ordinary cursor drop consumes nothing, even after `commit`.
- Dropping an idle endpoint releases its claim. Reinitializing storage requires
  the old ring and all its borrows to be gone. Owned backing is normally freed
  by Rust ownership; no original kernel deallocation API is invented.
- Debug output deliberately includes bounded metadata only, never payload,
  reserved source bytes, or an unbounded dump of the ring.

The crate-level doctest contains a complete basic transaction. `source-map.tsv`
lists every original function, the two source interfaces, and remaining effects.

## Ordering, rollover, and intentional representation changes

The runtime is genuinely concurrent, with no mutex/global lock or hidden
serialization of producers. It uses whole-pair `AtomicU64` for head/tail,
`AtomicU64` for each hold, and `AtomicU8` for payload storage. All metadata and
claim operations use SeqCst; payload cells use Relaxed. No data accesses escape
as borrowed non-atomic byte slices.

This is a **strengthened ordering port**, not a transcription of XNU's exact
hardware dependency/barrier choices or its mixed-width atomic union accesses.
The tail is updated by whole-pair CAS, preserving concurrently advanced head.
An active hold stores any u32 position, including `u32::MAX`; EMPTY is the
separate u64::MAX value. Holds are compared by wrapping distance from the
snapshot tail rather than raw integer minimum. Holds outside that snapshot's
live interval cannot extend/regress the cursor. Large invalid size arithmetic
returns an error rather than copying outside the ring.

Publication argument (not a machine-checked proof):
1. A writer's hold store precedes its successful head reservation in the SC
   order. A reader snapshot including that reservation is later in that order.
2. When scanning that writer slot, the reader either sees a relevant active
   hold and stops before it, or sees its completed publication (or a later
   same-slot publication), establishing visibility of that writer's payload.
3. Only the sole cursor can advance tail. It publishes tail after its reads,
   and writers can reuse those bytes only after observing a packed state that
   includes the new tail. Copying a cursor never copies ownership: public
   `CursorState` is only a snapshot and cannot be installed into a ring.

No wait-freedom or scheduler progress is promised. A preempted writer can hold
up consumption. A speculative hold suspended for an entire 2^32-byte sequence
cycle can conservatively alias into a later window and hold up a reader; this
is not an epoch counter or liveness guarantee. Forgetting `PendingWrite` leaves
its hold indefinitely protected. Subsequent writes through that producer fail,
and dropping it does not release the claimed slot. This avoids unsafe reuse
without requiring Rust destructors to run. Even a forgotten zero-byte pending
write can gate subsequent writes until the whole backing is safely reset.

## Verification and reproduction

From this worktree, `../../with-rust` selects the installed shared compiler:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-mpsc-ring
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-mpsc-ring --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-mpsc-ring --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-mpsc-ring --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-mpsc-ring -- --check
RUSTDOCFLAGS='-D warnings' ../../with-rust cargo doc --manifest-path rust-xnu/Cargo.toml -p xnu-mpsc-ring --all-features --no-deps
```

Test coverage:
- Constructor/claim boundaries, strict one-byte gap, zero writes, wrap copies,
  commit versus cancel versus finish, stable snapshot, unchanged failed reads,
  pending write ordering, drop/unwind completion, forget protection, bounded
  Debug, and optional owned-storage reset.
- Forced sequence rollover at 65 different positions around u32::MAX with
  pending writers; speculative holds before/after live interval. These are
  Rust behavior tests, not a test of original C behavior in that domain.
- 600,000 operations against an independent byte-deque transaction model.
- 200,000 operation steps against the actual pinned C bodies (capacities
  2/4/8/32/256; four seeds). Compare exact write return, success, read bytes,
  cursor fields, commits/cancels and head/tail. Original physical storage is
  separately compared with a write model. Original cursor ABI size/offsets
  are checked; the Rust ring/hold ABI is explicitly different.
- 120,000 concurrent fixed-size records across 64/256/4096-byte rings, four
  producers, exactly-once delivery, per-writer order and complete payload.
  Deliberately held first writer with later concurrent publication; committed
  but unfinished reads retaining protection against reuse.
- Independent bounded SC state model (`python3
  rust-xnu/crates/xnu-mpsc-ring/tests/sc_model.py`): 118,931 distinct states and
  339,915 transitions over three capacity-four, five-bit-sequence fixtures.
  Two writers, CAS contention/full, separate copying/publication, three reader
  transactions, wrap, zero writes and forgotten reservations. Checks FIFO
  occupancy, reservation ownership and visibility/delayed-copy invariants.
  This is an abstract model, not compiled Rust, Loom, weak-memory hardware,
  full-epoch alias exploration, allocation or endpoint-handoff verification.

The C oracle strips only platform include directives from the original header
and source. The checked-in prelude supplies host allocation, assertions, and
atomic macro spellings. Function bodies are not replaced. The C side receives
valid in-memory inputs and runs sequentially. It is **not** a comparison of
concurrent C/Rust memory ordering. No traffic, device, kernel, or exploit test
is performed. Independent review of the Rust ordering/ownership argument found
no blocking issue; stress and sanitizers are not exhaustive interleaving proof.

Cross checks use writable shared CARGO_HOME and the bundled Rust source:

```sh
export CARGO_HOME="$(cd ../../cargo-home && pwd)"
export RUSTC_BOOTSTRAP=1
for target in aarch64-unknown-none-softfloat x86_64-unknown-none \
              aarch64-apple-darwin x86_64-apple-darwin; do
  ../../with-rust cargo build --manifest-path rust-xnu/Cargo.toml \
    -p xnu-mpsc-ring --release --no-default-features --target "$target" \
    -Z build-std=core,compiler_builtins --offline
  ../../with-rust cargo build --manifest-path rust-xnu/Cargo.toml \
    -p xnu-mpsc-ring --release --features alloc --target "$target" \
    -Z build-std=core,alloc,compiler_builtins --offline
  ../../with-rust sh rust-xnu/crates/xnu-mpsc-ring/tests/codegen/check.sh "$target"
done
```

The concrete fixture ensures inline Storage/endpoint/transaction paths also
emit target machine code. It is not a production ABI or kernel link. Its object
still references the Rust crate and compiler-generated `memcpy`; core, panic
and compiler-runtime symbols require actual final linkage. Use the handoff
note for exact sanitizer invocations and final outcomes.

## Required production integration / not verified

- `osfmk/kern/telemetry.c` still uses the original ring. Its allocation,
  per-CPU/preemption/interrupt lifecycle, scratch storage, lock and teardown
  policy, frame representation, copyout, notification and error handling are
  not ported here. Bind persistent writer handles to actual non-reentrant CPU
  sampling contexts and the consumer to the real serialized gather context.
  Use the explicit write Result, retaining the original notification policy.
- There are no unmangled legacy symbols or repr(C) ring replacement. Callers
  must migrate to these Rust lifetimes/handles, or a separately verified ABI
  bridge must provide equivalent ownership. Original cursor layout alone does
  not make the complete structure ABI compatible.
- Kernel zone/tag/zeroing/allocation-failure policy, deployment atomics and
  scheduler progress require platform work. `alloc` needs the real allocator;
  the default uses caller-provided storage, not a stub allocator.
- Atomic byte copying and stronger fences may cost more than memcpy and
  architecture-specific ordering. No throughput/latency/stack-budget parity
  claim; realistic interrupt-load benchmarking remains required. Any future
  non-atomic payload optimization needs its own safety review and tests.
- Stock Apple targets do not encode XNU's complete CPU, red-zone, panic,
  SIMD/FP, PAC/arm64e or instrumentation policies. No Apple SDK/KDK link, boot,
  weak-memory hardware run, Mach-O ABI bridge, Miri/Loom exhaustive proof,
  allocation-failure injection, or device telemetry test was performed.

No proprietary content is counted as ported. No external push was made.
