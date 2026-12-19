# VM map topology and lookup candidate

This is a connected, **disabled-by-default candidate**, not a finished VM port
or a verified kernel replacement. Upstream baseline:
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.

`XNU_USE_RUST_VM_MAP_STORE=1` routes all six entries in
`osfmk/vm/vm_map_store_ll.c` through Rust ring/count sequencing or first-free
traversal, and routes `vm_map_store_lookup_entry_rb` through Rust lookup.
Original source branches remain the default. `source-map.tsv` gives exact
function scope; `domain-ledger.tsv` retains all 106 pinned `osfmk/vm` paths with
separate original/counterpart/candidate/verified states. No complete VM domain
or whole-kernel completion is claimed.
The parent inventory owns the full cross-domain source ledger, including VM's
BSD, Mach ABI, IOKit and architecture dependencies outside this directory.

## Production path and invariants

Existing `vm_map.c`, fault/map lookup, map-copy and VM map-store callers keep
their signatures and call the changed functions through their normal native
entry points. No call-site-only test API replaces those functions. The kernel
build must explicitly supply the Rust ABI object before selecting the gate;
the VM Makefile change exports the new private header only. Aggregate kernel
object/link policy belongs to the production build owner.

The no_std/no-allocator rlib has no panic handler and, with `ffi`, exports:

```
xnu_rust_vm_map_init
xnu_rust_vm_map_link
xnu_rust_vm_map_unlink
xnu_rust_vm_map_copy_reset
xnu_rust_vm_map_first_free
xnu_rust_vm_map_lookup
```

There are no named native undefined-hook symbols. Two immutable native tables
(10 store callbacks, 5 lookup callbacks) supply opaque C-owned handles. Rust
never dereferences VM objects or guesses private layouts. C accessors retain
`VME_PREV`, `VME_PREV_SET`, `VMH_PREV_SET`, RB container/field access and count
representation. Rust borrows only immutable callback tables; lookup writes its
result to a distinct C local before the native caller assigns the real output.

Preserved rules:
- Owner holds original map lock or exclusive unpublished/copy ownership. No
  locks, allocation, free, references or global state are added in Rust.
- Link alignment checks precede every write. Count and link-store sequencing
  match upstream. Unlink does not clear detached links. Copy reset leaves the
  old chain available for the native RB cleanup phase.
- Hole-list/disabled-reuse flags short-circuit in C before traversal, including
  the existing NULL candidate case. First-free uses the original page-truncated
  comparisons, same-page special case and sentinel wrap. Native diagnostic and
  configuration-dependent assertions remain unchanged.
- Lookup respects half-open intervals, returns the enclosing entry on hit and
  the predecessor or map sentinel on miss. It cannot alter the tree.
- Parent permanent-entry, code-signing, submap page-size, GuardMalloc, mapping
  protection and RB uniqueness checks remain original. Tree mutation, hole
  allocation/update and all pmap/TLBI/PPL/SPTM work remain native.
- arm64e, XNU_MONITOR and CONFIG_SPTM candidate configurations fail closed.
  They must not be enabled by disabling protections. Unsupported 32-bit
  candidate ABI is rejected; gate-off header consumers still compile.

The accepted `xnu-tree`, `xnu-vm-pager` and compressor/codec crates are not
duplicated or modified. This checkpoint does not port their backing storage,
page-fault/object lifetime, reclamation or mapping policy.

## Reproduce host tests

From the worktree, with the shared pinned compiler on PATH via `../../with-rust`:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-vm-map-store --no-default-features --offline
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-vm-map-store --all-features --offline
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-vm-map-store --all-features --release --offline
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-vm-map-store --all-features --all-targets --offline -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-vm-map-store -- --check
RUSTDOCFLAGS='-D warnings' ../../with-rust cargo doc --manifest-path rust-xnu/Cargo.toml -p xnu-vm-map-store --features ffi --no-deps --offline
```

Five portable tests check exact mutation ordering, count/init/reset semantics,
detached ownership, first-free page/sentinel cases and half-open predecessor
lookup. The optional native oracle is host-only and rejects cross compilation.
`build.rs` extracts actual function bodies from pinned git and both selections
of the modified files. It builds six C objects: upstream, gate-on and gate-off,
with assertions enabled and disabled. Enabled native callers link the actual
Rust FFI. Fixtures use encoded predecessor indices, deliberately not raw native
pointers, so bypassing C's packed-field access would not work.

Two differential suites cover:
- 2,048 seeded 100-mutation map lifecycles, each under both assertion modes and
  all three C variants (1,228,800 actual link/unlink executions). 4K/16K masks,
  both policy flags, high addresses, empty maps, exact interval boundaries,
  random misses, copy reset, count and every neighbor link are compared.
- 192 explicit alignment/full-map/subpage/sentinel fixtures under both
  assertion modes and all three variants. All guard failures, diagnostic
  counts and output nonchanges are compared. Disabled policy paths pass NULL.

At every packed-predecessor write, native tests also compare count and neighbor
next pointers. This observes link-store order in addition to final state.
The fixture is not XNU's structure ABI, RB mutation or a concurrency proof.

## Native C sanitizers

```sh
CC=gcc XNU_MAP_STORE_CFLAGS='-fsanitize=address,undefined -fno-omit-frame-pointer' \
  RUSTFLAGS='-C link-arg=-lasan -C link-arg=-lubsan' \
  CARGO_TARGET_DIR="$PWD/rust-xnu/target/map-store-sanitized" \
  ../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml \
  -p xnu-vm-map-store --all-features --offline --no-run
for f in rust-xnu/target/map-store-sanitized/debug/deps/behavior-* \
         rust-xnu/target/map-store-sanitized/debug/deps/reference-*; do
  if [ -x "$f" ] && [ -f "$f" ]; then
    ASAN_OPTIONS=detect_leaks=0 \
      LD_PRELOAD="$(gcc -print-file-name=libasan.so):$(gcc -print-file-name=libubsan.so)" "$f"
  fi
done
```

Only C is instrumented in this run. Leak detection is explicitly off in the
host environment; no whole-kernel, Rust sanitizer or leak proof is claimed.

## Target ABI/codegen

```sh
for target in aarch64-unknown-none-softfloat aarch64-apple-darwin \
              x86_64-unknown-none x86_64-apple-darwin; do
  CARGO_HOME="$PWD/../../cargo-home" ../../with-rust sh \
    rust-xnu/crates/xnu-vm-map-store/tools/check_codegen.sh "$target"
done
PYTHONPATH=/tmp/xnu05-emulator ../../with-rust python3 \
  rust-xnu/crates/xnu-vm-map-store/tools/run_arm64.py
```

These emit concrete Rust ELF/Mach-O objects, compile C and C++ callers, check
header/table layouts and six exported symbols, reject vector-register operands
(and ARM64 x18), check no undefined Rust symbols, and perform C+Rust ELF
relocatable links without unresolved symbols. ARM64 builds reserve x18 in both
the product and build-std core/compiler_builtins. The accepted platform
worker's emulator/register checks are reused for eight real C-to-Rust caller
executions covering all six exports with FP/SIMD disabled and SP/x18/callee-
saved preservation. This is freestanding emulation, not native Apple execution.
The stock softfloat core emits its known future-compatibility warning.

## Remaining gates

Complete Apple-header translation units, aggregate production selection and
Apple SDK/KDK kernel link, arm64e/PAC, PPL/SPTM/protected builds, hardware boot,
SMP lock/lifetime workloads, VM stress, performance/stack budgets, Miri and
end-to-end security regression remain open. This preserves the baseline; it
does not remove original code or declare unsupported configurations complete.
VM maps beyond this ring/lookup slice, objects, resident pages, faults, pager
backends and every other unported path in the ledger remain required work.
