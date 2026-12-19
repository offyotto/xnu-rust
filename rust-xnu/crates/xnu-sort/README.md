# XNU kernel sort and binary search in Rust

A dependency-free, allocation-free `no_std` implementation unit of the shared
complete XNU rewrite. The original kernel remains unchanged; this crate is not a
bootable kernel or a completed full rewrite. The pinned upstream commit is
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.

## Implemented behavior

`bsd/kern/qsort.c` is ported in full, including its `kx_qsort` wrapper:

- Bentley/McIlroy three-way quicksort, exact median-of-three/ninther choices;
- insertion sort below seven elements and the no-partition-swap fast path;
- the special seven-element path and the greater-than-forty ninther threshold;
- duplicate-key edge grouping and exact vector swap order;
- recursive left partitions and iterative right partitions;
- signed comparator results of arbitrary magnitude, not just -1/0/1.

The `bsearch` function in `bsd/dev/dtrace/dtrace_glue.c` is also ported. Only that
function is claimed, not the rest of DTrace glue. Its exact midpoint search and
choice among duplicate keys are preserved. `source-map.tsv` lists the precise
associated header declarations.

## APIs

Default builds forbid unsafe Rust and do not compile C:

- `sort_by(&mut [T], comparator)` and `sort(&mut [T])` support non-`Copy` values,
  destructors and zero-sized types. Comparators are `FnMut`.
- `sort_records_by(&mut [u8], record_size, comparator)` sorts complete byte
  records without alignment requirements or scratch storage. Record size must
  be positive and divide the slice length exactly. Rejected dimensions cause
  neither writes nor comparator calls.
- `bsearch_by(key, &[T], comparator)` and `bsearch(key, &[T])` return an optional
  element index. The comparator is **key-versus-element**, as in C, not the
  element-versus-key convention of Rust's `slice::binary_search_by`.
- `bsearch_records_by` searches byte records and returns an element index, not a
  byte offset. It has the same dimension checks as byte-record sorting.

The optional `c-abi` feature adds checked-dimension unsafe `ffi::sort_raw` and
`ffi::bsearch_raw`, and exports exact unmangled `qsort`, `kx_qsort`, and `bsearch`
C names. `include/xnu_sort.h` declares them. Its `bsearch` has XNU's const return
qualification; do not combine this kernel header with the host's `stdlib.h`.
The original functions **must be excluded from the final link** when selecting
these exports. The raw-pointer, allocation, aliasing, comparator and lifetime
requirements are documented on each unsafe entry point. The C caller must not
unwind through the C ABI. External synchronization remains the caller's job.

## Deliberate representation and safety differences

The core operates on element indices, not pointer subtraction or signed `long`
byte offsets. Safe byte-record swaps work on bytes instead of using C's
alignment-selected `long` aliasing optimization. Valid-data output permutations
and full comparison-index traces have been checked against upstream; swap
instruction choice, throughput and timing are not promised identical.

Zero-count raw operations may use null array pointers. Nonempty raw arrays with
zero width or total size greater than `isize::MAX` are rejected without access:
the checked APIs return `RawError`, legacy void sort exports return unchanged,
and legacy search returns null. These cases are outside the original intended
valid-array contract; undefined C accesses are not reproduced. Null/non-live
pointers with otherwise valid dimensions remain unsafe-caller violations.

Sort is **not stable**. A comparator must define a total preorder for meaningful
sorted output. Safe inconsistent-comparator tests check permutation preservation,
not ordering guarantees. A Rust comparator panic leaves elements valid, owned
and present exactly once, but their order may have changed. Panic unwinding is
only host-tested, not a suggested kernel runtime policy. The original recursive
left / iterative right strategy is retained, so no new worst-case stack or time
guarantee is claimed.

## Reproduce verification

From the worktree root, with the shared Rust helper:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-sort
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-sort --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-sort --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-sort --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-sort -- --check
../../with-rust cargo doc --manifest-path rust-xnu/Cargo.toml -p xnu-sort --all-features --no-deps
RUSTFLAGS='-C panic=abort' ../../with-rust cargo build --manifest-path rust-xnu/Cargo.toml -p xnu-sort --features c-abi --release
```

The native-only `c-oracle` feature reads the **actual pinned upstream files**.
It removes only platform includes from `qsort.c`, injects the actual `qsort.h`
with host declaration-macro shims, and extracts the unchanged `bsearch` function
body using its signature and balanced braces. Symbols are renamed to avoid
replacing the Rust exports. `-fno-strict-aliasing` permits the original C swapping
strategy; `-Wno-sign-compare` suppresses a host compiler warning in its `min`
macro. The oracle is not a substitute hand-written algorithm. No C is built
without this explicit test feature; cross-target oracle builds are rejected.

Current native evidence on Debian x86_64, Rust 1.97.0 and GCC 14.2:

- 8 independent tests: sorting against a standard-library result; empty/singleton
  and zero-sized values; non-`Copy` ownership and one-time destruction; a forced
  comparator panic at every comparison position in a 41-element case; record
  boundary preservation; transactional dimension errors; inconsistent safe
  comparators; exact search semantics.
- 4 C differential suites: **128,186** sort cases with byte-identical complete
  output and exact comparator argument-index traces; **540,672** searches with
  exact returned indices and midpoint comparison traces. Sort cases include all
  permutations up to eight elements, all boundary lengths 0..80 plus large
  cases through 1024, eleven widths (1..31), offsets 0..7, ascending/descending,
  duplicate keys and 20,000 seeded record arrays. Only valid bounded records are
  passed to the original C functions.
- 3 raw-ABI tests cover dimension rejection before access, typed arrays, unaligned
  records and payload/prefix/suffix preservation.
- 1 separately compiled C caller invokes all three Rust exports and verifies
  their resolved function addresses against the Rust functions, ruling out an
  accidental test of the host C library's same-named routines.

Compile-only cross-target checks (not executable/kernel links) can use the shared
writable Cargo cache and shipped `core` sources:

```sh
for target in aarch64-unknown-none x86_64-unknown-none aarch64-apple-darwin x86_64-apple-darwin; do
  CARGO_HOME="$PWD/../../cargo-home" RUSTC_BOOTSTRAP=1 ../../with-rust cargo check --offline \
    --manifest-path rust-xnu/Cargo.toml -p xnu-sort --features c-abi \
    --target "$target" -Z build-std=core,compiler_builtins
done
```

## Not yet verified or integrated

No original kernel caller or build rule is redirected; there is no Apple
SDK/KDK kernel link, real Darwin C-caller test, hardware boot, on-device test,
32-bit ABI test, Miri/sanitizer result or performance parity claim. Compiler
runtime helpers, panic handler, red-zone/SIMD policy, kernel stack budget and
actual consumer locking must be verified in the kernel integration. No other
DTrace glue functions are ported by this crate.

Next handoff: integrate the isolated crate commit, migrate Rust consumers to the
safe APIs, and select `c-abi` only where the original three definitions have
been removed from that build. Reuse the byte/trace oracle when changing the
algorithm, then validate Apple kernel linking and real consumer execution.

The full upstream copyright/license notices are preserved in `LICENSES`;
Apple's license text is at the repository root `APPLE_LICENSE`.
