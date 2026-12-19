# xnu-tree

Allocation-free `no_std` Rust implementation of the complete splay and
packed-parent red-black tree mechanisms in XNU's `libkern/libkern/tree.h` at
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`. `bsd/sys/tree.h` forwards to that header.
This is a shared full-rewrite integration unit, not a replacement kernel image.
No original files are deleted, production callers redirected, or external pushes
performed. The crate has no third-party Rust or allocator dependencies.

## Interface/source mapping

| Upstream mechanism | Rust |
| --- | --- |
| `SPLAY_ENTRY`, `SPLAY_HEAD`, initializer/init/root/empty | `splay::{Entry, Tree}`, `new`, `initialize`, `root`, `is_empty` |
| `SPLAY_GENERATE`, prototype macros, comparator binding | monomorphization through unsafe `Compare` and `splay::Adapter` |
| `SPLAY`, minmax, rotations/link/assembly | `Tree::{splay,minmax,rotate_left,rotate_right}`; internal live-pointer-slot assembly |
| Splay insert/remove/find/search/next/min/max | matching `splay::Tree` methods |
| `SPLAY_FOREACH` | `minimum` then repeated `next` while the current member remains live and linked |
| `RB_ENTRY`, `RB_HEAD`, initializer/init/root/empty | `rb::{Entry, Tree}`, `new`, `initialize`, `root`, `is_empty` |
| `RB_GENERATE[_PREV]`, all prototype/storage-class macros | monomorphization through `Compare` and `rb::Adapter` |
| Parent/color get/set and `RB_SET` | `rb::{parent,color,set_parent,set_color}`, `Entry` methods, `Tree::set` |
| Black/red pair assignment | calls to `set_color` with `Color::{Black,Red}` |
| RB rotations, insertion/removal rebalance, augmentation | `Tree::{rotate_left,rotate_right,insert_color,remove_color}` and `Adapter::augment` |
| RB insert/remove/find/nfind/next/prev/minmax/min/max | matching `rb::Tree` methods |
| RB foreach/from/reverse-from/safe traversal | `minimum`/`maximum`, `next`/`prev`, and deletion-tolerant raw `rb::Cursor` |

The crate keeps the complete structural algorithms rather than substituting a
map implementation: duplicate results, splay-on-miss, successor transplantation,
recoloring, stale removed-entry storage, and augmentation callback ordering are
preserved. Constants for min/max become a boolean selection and colors become a
Rust enum, not C-compatible function parameters. No runtime callback table or
macro-generated source is required in production.

## Ownership, layout, and locking

- Heads are `repr(C)` with one root object pointer. Splay entries are two object
  pointers. RB entries are three object pointers, with color in the low bit of
  the parent pointer. Rust `map_addr` preserves pointer provenance when tagging
  and untagging. Entries/heads contain no ownership, allocation, or destructor.
- Every traversal/mutation is explicitly `unsafe`. Node storage must remain
  initialized, live, aligned and address-stable; keys fixed while linked; entry
  fields unique. RB node alignment must be at least two bytes. An adapter must
  project fields without creating whole-object references that alias mutations.
- Mutation requires exclusive access to all affected links, including C aliases.
  Read operations forbid concurrent writes. There is no lock, atomic publication,
  reference counting, or SMP guarantee. Raw cursors are not safe `Iterator`s.
- Callbacks must not unwind, reenter tree operations, free nodes, or change keys
  or links. They may update separately owned auxiliary metadata at augmentation
  points. The hook sequence matches XNU, which does **not** inherently update
  every ancestor; adapters needing transitive augmentation must supply it.
- `rb::remove` accepts the exact current member, never an equal-key query.
  Splay `remove` intentionally returns its **argument** on a key match, even if
  the argument is a separate query object. `remove_found` is an explicit Rust
  extension that instead returns the actual detached node.
- `rb::Cursor::advance` caches the neighbor before yielding a member. Removing
  and freeing only the returned member is allowed before the next advance;
  deleting cached future members requires discarding/restarting the cursor.
- Entry fields are not cleared after removal, matching C. Reinserting a live
  detached node reinitializes the entry. `initialize` abandons a head's links
  without freeing anything. No corruption checks can make arbitrary pointers
  safe; violating these preconditions remains undefined behavior.

Unlike the C primitive, `splay`/`minmax` on an empty tree are defined no-ops and
return null. Undefined C operations (null members, dangling entries, cyclic or
invalid trees, invalid callback mutation) are not emulated.

## Tests and build

From this worktree, use the shared toolchain helper:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-tree
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-tree --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-tree --release --all-features
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-tree --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml --all -- --check
../../with-rust cargo doc --manifest-path rust-xnu/Cargo.toml -p xnu-tree --no-deps
```

Independent tests validate search order, black height, root/parent symmetry,
color constraints, predecessor/successor traversal and membership against a
`BTreeSet` model. All 14,400 five-node insertion/deletion order combinations run
for each tree (288,000 total mutation steps). Seeded tests add 40,000 RB and
48,000 splay operations. Tests also exercise duplicate entries, empty trees,
read-only splay search, multiple embedded fields, reversed comparators,
manual rebalance primitives, and removing/freeing the current raw-cursor node.

The opt-in `c-oracle` feature compiles `tests/oracle.c` against the actual pinned
upstream header. It changes only bounds-annotation spellings for the host C
compiler, not the algorithms. The default product does not compile/link C.
Native-host test code checks field/head layout and compares return identities,
complete pointer topology (including removed entries), colors and callback order.
No cross-target C oracle or arbitrary malformed-tree tests are attempted.

Cross-checks require the bundled Rust source plus a writable Cargo cache:

```sh
CARGO_HOME=/tmp/xnu07-cargo-home RUSTC_BOOTSTRAP=1 ../../with-rust cargo check \
  --offline --manifest-path rust-xnu/Cargo.toml -p xnu-tree \
  -Z build-std=core --target aarch64-unknown-none
```

The same check applies to `x86_64-unknown-none`, `aarch64-apple-darwin`, and
`x86_64-apple-darwin`. The local cache reuses previously downloaded Rust build
support; the product itself has no registry dependencies. These checks do not
link a kernel, prove kernel code-generation policies, or boot a target.

## Integration still required

Per-callsite adapters and synchronization/lifetime proofs must replace the
original macro instantiations throughout XNU. The header's generic functions do
not constitute a fixed C ABI: any retained C/C++ caller needs an explicitly
reviewed concrete Rust export with that caller's node layout and augmentation.
Apple pointer-authentication/bounds ABI requirements, kernel link/build choice,
ABI boundary review, toolchain/runtime configuration, boot, on-device stress and
performance parity remain unverified. No Apple SDK/KDK or hardware boot was
available. See `source-map.tsv`; the complete XNU migration remains unfinished.

### Sanitizer scope

The independent behavior suite can be run with Rust address instrumentation:

```sh
ASAN_OPTIONS=detect_leaks=0 RUSTC_BOOTSTRAP=1 \
RUSTFLAGS='-Zsanitizer=address -Cdebuginfo=1' ../../with-rust cargo test \
  --manifest-path rust-xnu/Cargo.toml -p xnu-tree --no-default-features \
  --target x86_64-unknown-linux-gnu
```

The environment blocks LeakSanitizer's thread inspection under its tracing
sandbox, so leak detection is explicitly disabled; this is not a passing leak
check. The prebuilt standard library is not rebuilt with instrumentation. The
host C oracle can additionally be instrumented using a `CC` wrapper that invokes
Clang with `-fsanitize=address -fno-omit-frame-pointer`. Miri has not been run;
address instrumentation is not a Rust aliasing/provenance proof.

### Concrete cross-target code generation

`tests/codegen/adapter.rs` instantiates both generic trees against a concrete
embedded-node adapter. It is a compilation fixture, not a production ABI or a
kernel caller. This catches issues that generic-only `cargo check` would miss.
From this worktree:

```sh
CARGO_HOME=/tmp/xnu07-cargo-home ../../with-rust sh \
  rust-xnu/crates/xnu-tree/tests/codegen/check.sh aarch64-unknown-none
```

The same command passed for `x86_64-unknown-none`, `aarch64-apple-darwin`, and
`x86_64-apple-darwin`. It builds Rust core locally and emits an optimized object
with `panic=abort` and red-zone use disabled. `llvm-nm -u` found no undefined
symbols in any of those four fixture objects. This still does not link or boot
XNU, execute those objects, or establish production kernel codegen policy.

**Observed integration constraint:** the ordinary `aarch64-apple-darwin` target
emits a `q0` vector copy for a linkage-field copy in this fixture. XNU's kernel
build policy is not equivalent to that ordinary userspace target. A reviewed
kernel target configuration must prohibit implicit SIMD/FP where the kernel
context requires it (or establish the required register-state handling) before
these routines are linked into a kernel. No claim of correct kernel SIMD,
pointer-authentication, stack, or exception policy is made by the cross build.
