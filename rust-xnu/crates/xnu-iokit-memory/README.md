# IOKit memory-descriptor and DMA lifecycle candidate

Pinned original: Apple XNU `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.
Worker checkpoint began at integration `63170cf`. This does **not** complete
IOKit, DMA, VM, the driver runtime, or the kernel. All original source remains
active by default. No kernel replacement has been verified.

## Connected native entries

`XNU_RUST_IOKIT_MEMORY=1` selects Rust from the **existing C++ method bodies**:

- `IODMACommand::setMemoryDescriptor`, `clearMemoryDescriptor`, `complete`:
  same-descriptor draining, busy/not-ready checks, replacement and rollback,
  nested active completion, cache/walk/unmap ordering and error precedence.
- `IOMultiMemoryDescriptor::prepare`, `complete`, `getPhysicalSegment`,
  `setPurgeable`, `setOwnership`, three-output `getPageCounts`, and child
  traversal in `getPreparationID`.
- `IOSubMemoryDescriptor::getPhysicalSegment`: translated offset, bounds,
  optional output clearing and physical extent clipping.

This is one connected driver-facing lifecycle: prepare multi-descriptor
children, set/prepare a DMA command, complete and clear its descriptor, then
complete the children. The same native virtual methods remain the entry points.
Callbacks preserve overridden driver methods rather than substituting static
base calls. Command clearing invokes the actual migrated completion entry.
Original native implementations are retained as the default and pinned oracle.

No driver header, object size, vtable, reserved slot, tag, public symbol or
metaclass was altered. `xnu-iokit-runtime` remains the earlier distinct
OSObject/runtime implementation; no replacement reference counter is introduced.

## Contracts and native boundaries

All callbacks are synchronous and non-unwinding. Contexts/callback tables are
live and stable for the call. Caller serialization and child-topology stability
are required exactly as for native descriptors. Rust takes no object references,
reads no private C++ layout, stores no handle, and introduces no allocation,
lock, TLS, runtime initialization, or global state. Output stores use raw
pointers so optional page-count outputs may alias in original assignment order.

Notable preserved behavior:

- Empty multi-prepare returns `kIOReturnInternalError`, not success. A failed
  child preparation completes only earlier children, in ascending order. Native
  assertions still check each completion. Complete visits all children and
  returns the last failing status when assertions do not terminate execution.
- Physical-segment traversal preserves both virtual getLength calls for each
  skipped child, zero-length children, and end-of-range output clearing. Subrange
  translation preserves unsigned native arithmetic and clips only a nonzero
  returned address. No new physical address is fabricated.
- Purgeable aggregation ranks empty above volatile above nonvolatile and returns
  the successfully accumulated old state even when a later child fails. Page
  counts likewise keep only successful preceding results, with native unsigned
  addition. Ownership's enable gate remains in C++ before any child access.
- Preparation ID first reserves native storage, short-circuits on the first
  unsupported/unprepared child, then uses original base ID allocation/publication.
- Same DMA descriptor with autoPrepare=false drains nested completions; replacing
  an active descriptor returns busy without clearing it. Descriptor
  characteristics errors propagate; failed automatic prepare clears the
  installed descriptor. Original ignored completion/clear/notification statuses
  remain ignored, not converted to new error paths.
- `complete` does not decrement an inactive command. Only the outermost
  completion captures the copy-buffer reference, flushes (when requested and
  noncoherent), walks, unmaps, deletes map-segment storage, and marks unprepared.
  Unmap status overrides walk status, including success overriding a walk error.
  Native `OSSharedPtr` copies preserve retain/release scopes and keep the bounce
  descriptor alive after walkAll releases the state's reference.

Native adapters deliberately retain characteristics/address-width checks,
`OSSharedPtr` ownership and notifications, cache operations, unmap argument
construction, actual virtual DMA operations, mapper allocation state, typed
segment deallocation, assertions, and VM preparation-ID storage. These are
**boundaries, not claimed Rust implementations**. Descriptor construction,
allocation, reinitialization/free, mapping/pmap, wiring, DMA prepare/segment
walk/transfer, IOMMU access policy, bounce-page allocation and cache/security
semantics remain native. VM xnu18/xnu25 and ARM64 interfaces are unchanged.

`domain-ledger.tsv` enumerates all 368 pinned IOKit + libkern C++ family paths
(including 299 IOKit paths), carries earlier accepted runtime candidates, and
marks every path original-active and not a verified kernel replacement.
`source-map.tsv` gives the exact partial scope and dependencies. No registry,
service start/stop/termination, user-client, interrupt, workloop, power, DriverKit
or generated path is silently counted as completed. Nonpublic drivers are not
available. `tools/check_coverage.py` checks this complete path set and confirms
that removing this candidate's guards leaves the pinned original source tokens.

## Link contract for aggregate build owner (xnu31)

Crate `xnu-iokit-memory`; no features required; no independent panic handler.
Private header `include/xnu_iokit_memory.h`; native sources include it using
source-relative paths. Export set:

```
xnu_iokit_multi_prepare       xnu_iokit_multi_complete
xnu_iokit_multi_segment       xnu_iokit_multi_purgeable
xnu_iokit_multi_ownership     xnu_iokit_multi_page_counts
xnu_iokit_multi_preparation   xnu_iokit_sub_segment
xnu_iokit_dma_set             xnu_iokit_dma_clear
xnu_iokit_dma_complete
```

All arguments use explicit uint32_t/int32_t/uint64_t or opaque pointers. Callback
fields are ordinary native function pointers, not integer-reconstructed vtable
or authenticated pointers. Tables contain 8, 6, 4 and 10 callbacks respectively.
The exact declarations are the link authority. There are no required global
hook symbols; callbacks are native C++ statics. The checked Rust objects have
no undefined symbols. Aggregate owner supplies target/kernel flags, the one
panic contract and linked object retention; this crate must be in that same
link before the macro can ever be selected.

Only LP64 nonauthenticated/nonprotected candidates were checked. The private
header rejects enabled 32-bit, arm64e/authenticated-call, PPL and SPTM builds,
while default-disabled consumers remain valid. Sanitizer/tagging/protected-text
kernel variants are not approved by these host tests. Native aggregate
activation remains blocked on real SDK/KDK/TU/link/boot and driver verification.

## Reproduction

From this worktree, using the existing offline toolchain/cache:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-iokit-memory --offline
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-iokit-memory --all-features --offline
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-iokit-memory --all-features --release --offline
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-iokit-memory --all-targets --all-features --offline -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/crates/xnu-iokit-memory/Cargo.toml --check
RUSTDOCFLAGS='-D warnings' ../../with-rust cargo doc --manifest-path rust-xnu/Cargo.toml -p xnu-iokit-memory --no-deps --offline
python3 rust-xnu/crates/xnu-iokit-memory/tools/check_coverage.py
```

Six independent Rust tests cover ordering, rollback, nested states, errors,
clipping, aliased outputs and native wrap. The optional host-only `c-reference`
feature builds **twelve C++ objects**: immutable upstream, current default-off,
and current gate-on method bodies, for 4K/16K page profiles and assertions
on/off. Those are extracted from actual source, not handwritten translations.
Two native suites run 4,096 seeded fixtures across 13 operations/sequences and
four configurations: **212,992 oracle scenarios; 425,984 exact candidate
comparisons** of status, outputs, active/mapping/ownership state and callback
order. The final sequence covers a driver's multi-prepare -> command set ->
command complete/clear -> multi-complete path, with overridden DMA methods.

Native objects/OSSharedPtr/VM/DMA/cache/allocator behavior are explicit test
boundaries, **not Apple class-layout or hardware emulation**. Assertions log
success/failure without unwinding instead of executing fatal kernel panic.
No actual lock scheduling, allocation failure, interrupt, SMP or IOMMU execution
is tested. All fixtures are valid with respect to the native pointer lifetimes;
this is not an exploitation or invalid-lifetime test.

```sh
CXX=clang++ XNU_IOKIT_MEMORY_CXXFLAGS='-fsanitize=address,undefined -fno-omit-frame-pointer' \
RUSTC_BOOTSTRAP=1 RUSTFLAGS='-Zsanitizer=address -Cdebuginfo=1 -Clink-arg=-lubsan' \
ASAN_OPTIONS=detect_leaks=0 ../../with-rust cargo test \
  --manifest-path rust-xnu/Cargo.toml -p xnu-iokit-memory --all-features --offline \
  --target-dir rust-xnu/target/iokit-memory-asan
```

All eight tests pass with Rust ASan and native C++ ASan/UBSan. Leak checking is
disabled; no leak-free claim. An initial sanitized differential mismatch exposed
a fixture-only cross-test flag race (parallel suites changed one model global).
The modeled flag is now thread-local, as is its event sink. Final sanitized and
regular suites pass without serializing the tests or weakening comparisons.

```sh
for target in aarch64-unknown-none-softfloat aarch64-apple-darwin \
              x86_64-unknown-none x86_64-apple-darwin; do
 CARGO_HOME=/tmp/xnu17-cargo-home ../../with-rust sh \
   rust-xnu/crates/xnu-iokit-memory/tools/check_codegen.sh "$target"
done
PYTHONPATH=/tmp/xnu05-emulator ../../with-rust python3 \
  rust-xnu/crates/xnu-iokit-memory/tools/run_arm64.py
```

Four Rust target objects pass export/no-undefined/integer-register audits and
freestanding C/C++ ABI caller builds. ARM64 reserves x18 in core and product;
x86 has no red zone. Both ELF C+Rust relocatable links resolve all symbols.
Enabled unsupported header configurations reject as expected; disabled ones
compile. Eight actual C->Rust calls in the reused ARM64 machine runner exercise
all eleven exports with FP/SIMD disabled and SP/x18/callee-saved registers checked.
This is freestanding emulation, not a kernel or Apple hardware run. Existing
softfloat core future-compatibility and Clang armv7 soft-float warnings remain.

## Still-open gates

A real whole-translation-unit Apple-target attempt fails before these methods:
missing SDK header support sends `<string.h>` to Linux, whose target-specific
`bits/libc-header-start.h` is unavailable. See the saved log and checkpoint
command; no fake SDK is substituted. Actual Apple class/vtable/allocator ABI,
whole TUs, kernelcache link, PAC, PPL/SPTM, kernel sanitizers/tagging,
weak-memory/concurrency/real drivers, stack/performance limits, hardware boot,
full VM map/page/pmap/DMA lifetime and remaining registry/service paths remain
unverified. Default-off source and the complete open ledger are intentional.
