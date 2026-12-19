# xnu-ipc-hash

An allocation-free `no_std` implementation of XNU's Mach IPC reverse table:
**object identity -> entry index and generated port name**. It uses the source's
actual Robin Hood open addressing, not a generic map substituted for it. The
product library forbids unsafe Rust and only depends on adjacent `xnu-hash`.

This advances the shared complete-kernel rewrite. It is not a complete IPC
subsystem, an externally usable capability implementation, or a bootable
kernel, and the pinned original sources remain unchanged.

## Usage

```rust
use xnu_ipc_hash::{Entry, ReverseTable};
let mut entries = [Entry::default(); 32];
// Object values here are opaque integer tokens, never dereferenced.
entries[1] = Entry::new(0x1230, 0x4001_0001, 0);
let mut table = ReverseTable::empty(&mut entries).unwrap();
table.insert(1).unwrap();
assert_eq!(table.lookup(0x1230).unwrap().name, 0x143);
table.remove(1).unwrap();
assert!(table.lookup(0x1230).is_none());
```

The operations only manage the reverse map. They do not grant, validate,
retain or destroy Mach rights. Actual IPC callers must still enforce the
source's rule that only eligible pure send rights are hashed.

## Mechanisms and public contracts

- `ReverseTable::empty(&mut [Entry])` resets bucket fields only; object, rights,
  generation and notification/free-list words are retained, including entry 0.
- `insert(index)`, `lookup(object)` and `remove(index)` implement all six
  `ipc_hash[_table]_{insert,lookup,delete}` routines. The wrapper owns the
  `is_table_hashed` equivalent and updates it only on success. Names use the
  original 24-bit index plus 8-bit generation layout, with the two rollover
  bits forced on as `IE_BITS_GEN` requires.
- Bucket fields and capability fields share each `Entry` but are independent.
  Bucket zero is usable; **entry index zero** cannot be inserted. A table always
  retains at least one empty bucket. Capacity is 1 through 2^24 inclusive.
- Insertion steals a bucket only when the incoming displacement is *strictly*
  larger. Probe distances saturate at 4,095. Deletion backshifts the following
  cluster, recomputes saturated distances using the moved object's identity,
  and stops at an empty or ideal-position bucket. Wraparound is retained.
- Duplicate objects, invalid/reserved indices, null objects and invalid removals
  are errors rather than C assertions/infinite searches. All returned errors
  from public mutations occur before any writes.
- `set_entry` changes only un-hashed capability data; `set_metadata` updates
  bits/request without changing identity or buckets. Caller must remove a
  mapping before changing the key or making its rights ineligible for hashing.
- `entries`/`entry` expose read-only snapshots. `into_entries` ends the exclusive
  borrow. `Entry::from_parts` accepts serialized data, but `from_entries` checks
  it completely before constructing a table. `validate` checks distances,
  duplicate indices/objects, probe reachability and count. These allocation-free
  import checks are O(n²) in the worst case, **not a lookup hot-path step**.
- `rehash_into` copies capability fields into an equal/larger caller-supplied
  array, zeros new entries, and re-inserts exactly the active mappings in old
  bucket order. This is a snapshot rehash, not the concurrent
  `ipc_entry_grow_table` allocator/free-list/retry/SMR protocol.

The exclusive Rust borrow prevents mutation through this interface while
readers use the table. Kernel consumers still need their IPC space lock,
object lifetime and capability lifecycle synchronization. Address identities
are never dereferenced; they must correspond to what the original pointer
helper would see. No authentication is removed or simulated.

## Source coverage

`source-map.tsv` records exact associations. All executable algorithms and all
six defined routines in `osfmk/ipc/ipc_hash.c` are represented. `ipc_hash.h`'s
`ipc_hash_info` and the C source's `ipc_hash_local_delete` are declarations only
at this pinned revision; no matching implementation is invented or claimed.
The entry hash-field semantics and generation macros from `ipc_entry.h`, and
three name macros from `mach/port.h`, are covered; **neither whole header nor
any IPC-entry/right/space lifecycle function is claimed here**.

`Entry` uses a natural C field order to permit exact host snapshots, but it is
not an ABI promise for `struct ipc_entry` or `ipc_entry_table_t`: signed-pointer
annotations, pointer unions, the SMR union and allocator metadata are absent.
No original C symbols are exported. Existing kernel callers are unchanged.

## Tests actually run

From `rust-xnu/` with the shared Rust helper or Cargo on PATH:

```sh
cargo test -p xnu-ipc-hash
cargo test -p xnu-ipc-hash --features c-oracle
cargo test -p xnu-ipc-hash --features c-oracle --release
cargo clippy -p xnu-ipc-hash --all-features --all-targets -- -D warnings
```

Six Rust behavior suites include 160,000 operations checked against a BTreeMap,
metadata/identity independence, transactional error paths, malformed snapshot
rejection, complete generation-byte checks, and multi-capacity rehash parity.
Five native oracle suites compare:

- 225,000 seeded valid mutation steps across nine capacities, comparing every
  capability and bucket field after each step, both local and space wrappers,
  lookup return values, and unchanged output parameters on lookup failure;
- all 720 insertion permutations for six entries and reversed deletions;
- a 4,155-mapping cluster with distances above the 4,095 saturation threshold,
  wrapping over bucket zero, followed by boundary/interior deletion and
  re-insertion; full C/Rust bucket and lookup comparisons;
- 100,000 cases for actual name/generation macros extracted from original
  `ipc_entry.h` and `mach/port.h`;
- only the **host shim's** natural C layout, not a real Apple kernel ABI.

The optional `c-oracle` build compiles original pinned `ipc_hash.c` with only
platform includes replaced by small table, space and pointer-type shims. The
actual pointer-hash body and entry/name macros are extracted from original
headers; no algorithm body is reimplemented in the oracle. Tests do not call
C on malformed states or reproduce any vulnerabilities. No network activity
or actual Mach capabilities are involved. The C feature is off by default and
rejects cross-compiling it; the normal library compiles no C.

## What remains

Production IPC-entry/space adapters; actual locks and table growth/retirement;
rights transitions; allocator and zone integration; authenticated pointer/SMR
layout and ABI review; C-to-Rust consumer migration; Darwin kernel build and
link; target execution, boot, concurrency integration and performance tests.
No private/proprietary inputs were available or marked complete. Native tests
verify host functional parity, not a complete XNU rewrite.

Cross-target `cargo build --lib -Z build-std=core,compiler_builtins` produces
Rust rlibs, not kernels; see the shared handoff for exact successful targets.
