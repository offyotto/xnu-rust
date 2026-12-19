# XNU radix bitmap resource allocator in Rust

This is one implementation unit in the **shared complete XNU Rust rewrite**,
not a kernel replacement or a claim that the overall rewrite is finished.
Original sources and callers remain unchanged.

Pinned reference: `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.
The complete path/function map is in `source-map.tsv`.

## Implemented

- All production bitmap resource allocator algorithms from
  `bsd/dev/dtrace/blist.c` and contracts/constants from `blist.h`: creation,
  linear radix-tree sizing and initialization, first-fit leaf allocation,
  arbitrary-range frees, available counts, pruning hints, all-free/all-allocated
  collapsed states, early-termination nodes, map copying and resize.
- The original 32-bit leaf and 16-child internal-node profile. Allocation
  **does not cross leaf boundaries**, even when a larger contiguous run exists.
  Each single allocation is 1..=32 blocks; frees can span arbitrary valid ranges.
- `Metadata` retains the eight-byte `blmeta_t` representation. A metadata array
  includes the exact original extra/termination slots, not a denser alternate
  tree. Raw metadata and every hint match the host original on the valid corpus.
- Debug tree traversal and byte-exact `BLIST_DEBUG` formatted output, through
  `inspect` and a `core::fmt::Write` sink. No kernel printf dependency.
- A safe host interactive `blist` example covering print, allocate, free and
  resize, adapted from the upstream debug exercise program.
- With `alloc`: fallible `OwnedBlist` storage and DTrace's four `vmem_*`
  resource-ID consumer operations from `dtrace_glue.c`, as `Identifiers`.
  The latter preserves the initial 128-block cap, reserved ID prefix, single
  doubling on exhaustion, retry and reuse behavior. It is **not** the general
  Solaris slab allocator, and it does not implement unrelated DTrace glue.

## API and ownership

Default builds are `no_std`, dependency-free, allocator-free and
`forbid(unsafe_code)`. Borrowed slices or owned fixed arrays can back the list:

```rust
use xnu_blist::{Blist, Metadata};
let mut nodes = [Metadata::ZERO; 18]; // Layout::new(512)?.metadata_len()
let mut blocks = Blist::new(512, &mut nodes[..]).unwrap();
assert_eq!(blocks.free_blocks(), 0); // creation reserves everything
blocks.free(0, 512).unwrap();
assert_eq!(blocks.allocate(32).unwrap(), Some(0));
blocks.free(0, 32).unwrap();
```

`Layout::new(n)` returns radix, skip, metadata count and byte requirement without
allocating or scanning the entire tree. `Blist::new` checks capacity before
writes and leaves extra backing slots untouched. `Blist::into_storage` returns
backing ownership. `resized_into` builds a separate list and leaves the source
unchanged. The optional `OwnedBlist::try_resize` replaces and frees the old
buffer only after successful construction. Shrinking intentionally discards
allocation state beyond the new coverage, exactly as in the source.

`&mut self` is required for mutation and even failed allocation hint updates.
No locks, preemption controls or kernel-zone allocation are hidden inside the
crate. Shared kernel callers must choose the synchronization and execution
context. With `alloc`, a suitable global allocator must exist; it is not supplied
by this crate. Allocation/growth/deallocation may not be valid in all contexts.

The owned wrapper uses `try_reserve_exact` and reports capacity/allocation
failure. The OS or global allocator may still have its own failure policy.
No allocator-failure injection or kernel pressure test has been performed.

## Deliberate bounded-interface changes

- Invalid counts, bounds and double frees return explicit errors. Free checks
  the **entire** range before mutation, including collapsed subtrees, so rejected
  frees are transactional. Allocation boundaries are not tracked: any entirely
  allocated range is a valid release, as in the original.
- Coverage is restricted to `1..=2^29`: it is the largest original coverage radix
  representable in signed 32-bit fields. The next radix is `2^33`; the source's
  signed shift for larger sizes is not a valid portable profile. The historical
  header's “typically 2^31” description is not treated as tested support.
- Rust `Option` replaces `SWAPBLK_NONE`, references replace nullable C handles,
  and diagnostics use a writer. `Blist<S>` is **not** the original `struct blist`
  ABI, and no original symbol is exported or automatically substituted.
- `Identifiers` returns integer IDs, not fake address pointers. It enforces the
  supported 0..=32 initial prefix and prevents callers from freeing that reserved
  prefix. Zero initial size, too-large prefix or an ID request still failing
  after one doubling returns an error, rather than retaining undefined behavior
  or the original panic. Typed construction fixes quantum=1 and excludes the
  unused callbacks, source pool and cache inputs of the original interface.
- All metadata is initialized, including unused padding/spare slots. Inactive
  children can still be logically stale, as required by collapsed-state logic.
- Safe checks add a preflight walk to frees. No performance-equivalence claim.

## Host reference and test methodology

`c-oracle` is opt-in and host-only. Default product builds compile no C. The
build uses the **actual pinned** `blist.c`/`blist.h`, not reimplemented C logic.
The four `vmem_*` and debug-printer bodies are extracted unchanged from the same
checkout. The small test adapters replace kernel allocation with checked libc
allocation, assert/panic with host equivalents and printing with a bounded sink.
Only irrelevant kernel headers are shimmed. Metadata calloc makes otherwise
indeterminate spare bytes deterministic for full-array comparison.

No invalid requests are sent to upstream C. Invalid-input tests apply only to
the checked Rust API. Corpus evidence is not a proof of every target/compiler.

Passed on Linux x86_64 with shared Rust 1.97.0 and GCC/Clang host compilers:

- 7 independent behavior tests with `alloc` (6 without), including **96,000**
  deterministic model steps across 16 sizes, leaf-boundary policy, transactional
  error handling, map preservation, metadata ABI and owned growth.
- 6 C differential suites (5 without `alloc`): 824 size/layout fixtures;
  **2,097,152** leaf allocation cases covering all 65,536 lower-half leaf maps
  at all 32 request sizes; **340,000** mixed sequence steps; **2,500** resizes
  with 150,000 allocation comparisons; **640** debug output comparisons; and
  **100,000** real original `vmem_*` consumer operations. Random/full-range
  sequences also exercise upper leaf bits and internal-node collapse.
- Complete metadata values/hints, size/skip/radix/free counters and returned
  choices are compared, not just final resource sets.
- Debug and release host suites, Clippy with warnings denied and Rustdoc pass.
  The public crate example is also a passing documentation test.

From this worktree:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-blist
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-blist --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-blist --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-blist --all-targets --all-features -- -D warnings
../../with-rust cargo run --manifest-path rust-xnu/Cargo.toml -p xnu-blist --features alloc --example blist -- 33
```

### Sanitizer and cross-target checks

All 13 host behavior/differential tests passed under AddressSanitizer with both
Rust and the C oracle instrumented. Optimized freestanding library builds passed
for `aarch64-unknown-none-softfloat` and `x86_64-unknown-none`; `alloc`-enabled
compiler checks passed for `aarch64-apple-darwin`, `x86_64-apple-darwin` and
32-bit `i686-unknown-linux-gnu`. The softfloat build emitted a future-compatibility
notice in the bundled `core` source, not a crate error. Reproduction:

```sh
CC=clang BLIST_ORACLE_CFLAGS='-fsanitize=address -fno-omit-frame-pointer' \
RUSTC_BOOTSTRAP=1 RUSTFLAGS='-Zsanitizer=address' ASAN_OPTIONS=detect_leaks=0 \
CARGO_TARGET_DIR="$PWD/rust-xnu/target/xnu11-asan" ../../with-rust cargo test \
  --manifest-path rust-xnu/Cargo.toml -p xnu-blist --all-features \
  --target x86_64-unknown-linux-gnu --tests --offline

CARGO_HOME="$PWD/../../cargo-home" RUSTC_BOOTSTRAP=1 ../../with-rust cargo build \
  --manifest-path rust-xnu/Cargo.toml -p xnu-blist --release --no-default-features \
  --target aarch64-unknown-none-softfloat --target x86_64-unknown-none \
  -Z build-std=core,compiler_builtins --offline

CARGO_HOME="$PWD/../../cargo-home" RUSTC_BOOTSTRAP=1 ../../with-rust cargo check \
  --manifest-path rust-xnu/Cargo.toml -p xnu-blist --features alloc \
  --target aarch64-apple-darwin --target x86_64-apple-darwin \
  --target i686-unknown-linux-gnu -Z build-std=core,alloc,compiler_builtins --offline
```

Leak detection is deliberately disabled because this host runs under ptrace.
Do not infer leak verification. Cross builds use bundled Rust sources to build
`core`/`alloc` because prebuilt target libraries are not installed; they do not
use an Apple SDK or execute target code.

## Remaining integration and unavailable material

No original sources removed, no caller migrated, no C ABI bridge, no kernel
allocator/panic/console adapter, no Apple Makefile selection, SDK/KDK kernel
link, kernelcache, boot, device execution, DTrace probe lifecycle/concurrency,
interrupt-context or performance stress is claimed. Maximum `2^29` coverage is
layout-checked but not allocated/executed at that full size. No Miri/UBSan run.

The source's historical BSD license references `/usr/src/COPYRIGHT`, which is
not present in the pinned tree. `LICENSES` preserves notices and the repository
APSL text; the missing historical referenced text remains a license-review
input, not an invented license classification.

Next: bind the resource-ID facade to kernel backing storage and existing
DTrace lifetime/locking rules, adapt C-facing errors and pointers deliberately,
then run actual Apple build/caller tests before removing original definitions.
