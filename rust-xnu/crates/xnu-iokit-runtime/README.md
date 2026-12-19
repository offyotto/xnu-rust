# IOKit object lifetime and service matching: connected migration candidate

Pinned Apple source: `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.
Started from accepted Rust integration `5a34553`.

This checkpoint moves the state transitions behind **existing production
OSObject and IOService entry points** into a dependency-free `no_std` Rust
crate. It is not an IOKit rewrite completion claim. The default build still
runs the original C++. `domain-inventory.tsv` records all **368** pinned paths
in `iokit/` and the libkern C++ runtime/header families, including 299 IOKit
paths. Exactly two paths have partial, gated replacements; none is a verified
kernel replacement. `source-map.tsv` identifies method-level scope and direct
ABI, registry and VM dependencies.

## Connected path and preserved behavior

With `XNU_RUST_IOKIT_RUNTIME=1`:

1. `IOService::compareProperties` calls Rust iteration/cleanup control flow.
   Its callback still calls the service's virtual `compareProperty(OSString*)`,
   so a driver's override is not bypassed.
2. Both base `compareProperty` overloads call Rust property-matching control
   flow. C++ callbacks perform dictionary lookup, the original synchronized
   virtual `copyProperty`, virtual `isEqualTo`, and virtual release.
3. The property/iterator/consumed-key releases enter the existing OSObject
   public overload chain. `getRetainCount`, `taggedTryRetain` and the
   two-argument `taggedRelease` now invoke Rust's atomic count protocol.
4. C++ preserves final virtual `free` dispatch and all kernel panic diagnostics.
   Constructors, typed allocation/deallocation, metaclass accounting, C++
   layouts/vtables/reserved slots, OSTypeID tag identity and registry locks
   remain unchanged. Rust never reads an opaque object's layout or vtable.

The earlier `xnu-refcnt` crate remains the implementation of **os_refcnt**.
Reusing its counter would be wrong for OSObject: this source has a low-16-bit
count, high-16-bit collection bucket, `0xfffe` saturation, `0xffff` freeing
sentinel, and signed `release(when)` semantics. Both implementations coexist;
no prior accepted implementation is duplicated or replaced.

Preserved less-obvious contracts:

- Non-debug pegged references leak rather than wrap; DEBUG requests kernel
  panic. `tryRetain` cannot retain a freeing sentinel. The constructor's
  unpublished write remains unchanged.
- Collection-bucket corruption is checked **after the successful CAS**, before
  any free. UInt32 modular arithmetic and the signed threshold comparison are
  exact. AcqRel compare/exchange and relaxed observations match the
  `OSCompareAndSwap` implementation in `libkern/gen/OSAtomicOperations.c`.
  Release/acquire compiler fences also surround failed comparisons, as in
  `os_atomic_cmpxchg`. Hardware ordering remains conservative if a downstream
  build disables SMP (no uniprocessor fence-elision optimization is claimed).
- Absent matching values succeed without copying. An absent registry value is
  passed to virtual equality as NULL, not converted to an unconditional false.
- Missing matching/keys returns false **without consuming keys**. With both
  present, keys is consumed even if iterator allocation fails (which returns
  true). A non-OSString iterator element ends iteration, not an error. The
  iterator is released before the consumed collection reference.
- The char and OSString overloads remain distinct even for a null key, including
  their original downstream contracts; Rust never dereferences a key.

## Private ABI and build ownership

`include/xnu_iokit_runtime.h` declares five private, non-driver ABI exports:

- `xnu_iokit_object_count(const uint32_t *) -> uint32_t`
- `xnu_iokit_object_try_retain(uint32_t *, uint32_t collection, uint32_t debug)`
- `xnu_iokit_object_release(uint32_t *, uint32_t collection, int32_t when,
  uint32_t debug)`
- `xnu_iokit_compare_property(void *context, const xnu_iokit_property_ops *)`
- `xnu_iokit_compare_properties(uint32_t matching_present, void *keys,
  void *context, const xnu_iokit_properties_ops *)`

All return `uint32_t`; status constants are in the header. Each callback table
is four naturally aligned C function pointers. Callbacks must not unwind;
lookup borrows, property copy and iterator creation transfer one reference,
and release consumes one. No Rust allocation, global runtime initialization,
or callback registration is required.

Enable the macro only when the **same kernel link includes this crate** via
the shared Rust aggregate/static archive. The aggregate build owner must
supply the single panic/abort contract, core/compiler-builtins, target ABI,
no-red-zone/CPU/relocation flags, and symbol retention/link inputs. This crate
does not install an independent panic handler or edit the shared XNU makefiles.
Production activation is intentionally open until that gate is verified.
The C++ sources include the private header by source-relative path; no public
IOKit/libkern header or driver KPI export is added.

Unsafe FFI requires a live aligned four-byte count in coherent system memory,
with atomic concurrent accesses. A successful/failed call does not itself
protect storage from deallocation; callers retain the original lifetime
obligations. Release actions require the original immediate panic/free action.
The supported target checks assert AtomicU32's size and alignment. **Do not
activate on arm64e until C++/Rust callback pointer authentication and the
complete platform ABI are verified**. The private header deliberately rejects
arm64e/authenticated-call configurations at compile time rather than permitting
accidental activation. No custom vtable, PAC bypass, or software approximation
of authenticated pointers is introduced here.

## Reproducible tests

From the worker worktree (the shared `../../with-rust` helper supplies tools):

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-iokit-runtime
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-iokit-runtime --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-iokit-runtime --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-iokit-runtime --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/crates/xnu-iokit-runtime/Cargo.toml --check
python rust-xnu/crates/xnu-iokit-runtime/tests/check-coverage.py
```

The `c-reference` feature is host-only and uses local `git show` of the exact
pinned commit, never a network fetch. It builds six C++ objects:
immutable upstream, changed source with the gate disabled, and changed source
with the gate enabled, each in DEBUG=0 and DEBUG=1. It extracts the exact ten
OSObject/C public lifetime method bodies and the three IOService comparison
bodies plus the actual new adapters. Only namespaces/C-export prefixes are
changed to let the versions coexist. Host declarations replace unavailable
kernel boundaries: C++ layouts are **doubles, not ABI verification**; the
native CAS uses compiler atomics; panic is captured after Rust returns;
allocation/registry lookup/iterator/storage/virtual free are doubles.
No exception is thrown through a Rust callback. The iterator double owns a
collection reference, so actual migrated release is exercised recursively.

Eight Rust tests cover independent lifetime rules, callback layout, 240,000
concurrent tagged/ordinary retain-release pairs, 100 eight-thread final-free
publication rounds and 200 try-retain/final-drop races. Five native suites
compare exact raw count, return, free/panic action, and ordered matching
side-effects. They cover 1,048,576 exhaustive low-count cases, 25,920 boundary
and signed-threshold/public overload cases, 200,000 randomized raw-state
cases, and 184,320 matching cases, each compared against both fallback and
migrated paths. Counts include both DEBUG modes.

Sanitized host run (Rust ASan; C++ ASan+UBSan; leak checking disabled):

```sh
CXX=clang++ IOKIT_ORACLE_CXXFLAGS='-fsanitize=address,undefined -fno-omit-frame-pointer' \
RUSTC_BOOTSTRAP=1 RUSTFLAGS='-Zsanitizer=address -Cdebuginfo=1 -Clink-arg=-lubsan' \
CARGO_TARGET_DIR=/tmp/xnu17-asan ASAN_OPTIONS=detect_leaks=0 \
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-iokit-runtime --all-features
```

Cross-compile the no_std library using the already provisioned local standard
library sources and Cargo registry cache (no c-reference feature):

```sh
CARGO_HOME=/tmp/xnu17-cargo-home RUSTC_BOOTSTRAP=1 RUSTFLAGS='-C panic=abort' \
../../with-rust cargo build --manifest-path rust-xnu/Cargo.toml -p xnu-iokit-runtime \
--release --target aarch64-apple-darwin -Zbuild-std=core,compiler_builtins --offline
```

Also checked: `x86_64-apple-darwin`, `aarch64-unknown-none-softfloat`,
`x86_64-unknown-none`. These are **library compilation, not Apple linking or
execution**. The bundled core emits an existing future-compatibility warning
on the ARM soft-float target. C and C++ private-header layout checks use:

```sh
../../with-rust clang --target=aarch64-apple-darwin -x c -ffreestanding \
-fsyntax-only -Wall -Wextra -Werror -I rust-xnu/crates/xnu-iokit-runtime/include \
rust-xnu/crates/xnu-iokit-runtime/tests/abi.c
```

The same check runs as C++ and for x86_64 Apple/Linux and aarch64 bare metal.

## Open gates and next connected work

A direct Apple-target whole-OSObject.cpp syntax attempt stops in missing SDK
headers (`string.h` resolving to Linux, then `bits/libc-header-start.h` absent).
No fake SDK is supplied to turn that into a passing gate. Full translation
units, native Apple object/vtable layouts, aggregate archive link, kernelcache,
boot, hardware weak-memory behavior, arm64e PAC, performance, and driver
validation remain open. Host tests do not verify actual lock scheduling,
allocation failures outside the modeled boundaries, or real driver objects.

Whole-domain omissions are explicit in the inventory: OSObject allocator,
serialization and iteration; every remaining OSMetaClass/collection runtime
implementation; registry graph/planes/traversal; catalogue; matching engine,
probe/start/stop/termination/busy counts/notifiers; workloops/events; user
clients and IPC; memory descriptors, VM mapping/pmap/DMA/IOMMU; interrupt,
platform, device tree, power and all other IOKit code/configuration.
Unpublished/proprietary driver code is unavailable, never counted as migrated.

Next: integrate this gated checkpoint; build the shared aggregate with the
platform owner; validate the actual headers/TUs and selected ABI before
activation. Then migrate the registry's lock-protected property storage and
collection ownership as one path through catalogue/service lifecycle, using
this runtime instead of another reference counter. Coordinate VM descriptor
work with the VM/pmap lanes before changing those interfaces.
