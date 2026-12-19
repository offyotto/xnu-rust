# XNU vnode IO-reference lifecycle candidate

Pinned Apple source: `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.
Integration baseline: `748f830` (wave-21-integrated). Original copyright and
license notices are retained in `NOTICE`; the root `APPLE_LICENSE` applies.

## Status, not a full VFS replacement

`XNU_RUST_VNODE=1` connects the actual four functions in `bsd/vfs/vfs_subr.c`
listed in `source-map.tsv` to this no_std crate. **The gate defaults to 0; the
original C alternatives remain intact. No native kernel replacement is
verified.** Existing public get/put/vget wrappers and downstream namecache and
pager call sites keep their signatures and ownership requirements. This is a
production-source candidate switch, not a standalone reimplementation counted
as completed migration.

`domain-ledger.tsv` enumerates all 105 pinned public paths under `bsd/vfs`,
`bsd/miscfs`, and `bsd/nfs`, plus relevant vnode/mount/namei/UBC/uio/attr headers.
It explicitly leaves their remaining implementations open, and credits the
inherited xnu16 UTF bridge rather than claiming it anew. Other BSD paths remain
in the global upstream inventory. Filesystems, namecache/SMR, vnode creation,
usecount/holdcount teardown, authorization/credentials, mount lifecycle,
user-copy/I/O, actual reclaim and all unlisted functions are **original active**.

## Owned control and boundary contract

* `vnode_get_locked`: zero-count termination rejection; checked increment;
  original overflow count update, C panic and optional tracing order.
* `vnode_getiocount`: dead/suspended/owner/always/noblock precedence; drain
  bypass versus namecache drain waiting; unmount ENODEV; tty interruptibility;
  termination waiter flag; retry after sleep; generation recheck; 8-bit aging
  wrap/thresholds; pager no-aging; IO count and trace.
* `vnode_dropiocount`: underflow guard, decrement, trace and drain/suspend wake.
* `vnode_put_internal_locked`: last-reference test; UBC unlock and filesystem
  inactive callback; lock reacquisition and full re-evaluation after inactive;
  reclaim or pager async deferral; drop and list order.

The private header exposes 28-byte scalar snapshots and 18 typed callbacks.
C retains the real vnode layout, pointer authentication, lock/SMR mechanisms,
current-thread identity, mount inspection, native sleep channels/priorities,
VFS context, UBC/FS calls, reclaim/list operations and all reference lifetimes.
C statically checks every imported flag and relevant field width. Rust never
creates references into shared C vnode storage, never caches a state snapshot
across native unlock/sleep, never writes usecount, and adds no allocator, global
mutable state or lock. The extra usecount snapshot is a relaxed atomic read,
since native usecount updates may use atomics without the vnode lock.

The immutable table and vnode handle are borrowed only synchronously. Callbacks
must not unwind or retain call-local pointers. Original recoverable errno values
pass through; invariant signals return to the original C boundary before its
panic. The original `vnode_getiocount` has no signed overflow guard: defined C
inputs are preserved; the Rust wrapping arithmetic is not proof of equivalence
for out-of-contract signed-overflow inputs. `vnode_get_locked` overflow is
explicitly tested including its pre-panic wrapped field value.

Existing `CONFIG_IOCOUNT_TRACE` and `DIAGNOSTIC` behavior is retained. No MAC,
credential, authorization, tracing, UBC or unmount security branch is bypassed.
arm64e callback authentication and actual target locking need native validation.

## Reproducible checks

Use the pinned Rust/LLVM toolchain on PATH (`astra-xnu/toolchain/bin`). From
this repository root:

```sh
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-vfs-vnode --all-features --offline
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-vfs-vnode --all-features --release --offline
cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-vfs-vnode --all-features --all-targets --offline -- -D warnings
cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-vfs-vnode --check
rust-xnu/crates/xnu-vfs-vnode/tools/check-asan.sh
python3 rust-xnu/crates/xnu-vfs-vnode/tools/check-targets.py
cargo test --manifest-path rust-xnu/Cargo.toml --workspace --all-features --offline
```

The optional `reference-tests` build script extracts **15 actual function
bodies**, including all affected public get/put/vget wrappers, from exact pinned
C and the actual changed source. It compiles pinned, Rust-enabled and changed
Rust-disabled variants in four DIAGNOSTIC/IOCOUNT_TRACE combinations. The five
suites compare over 270,000 scenarios, each in all 12 binaries: complete native
callback trace/order, return/panic, local flags, IDs/counts/aging, lock state,
lifetime hold balance, list state, sleeps and inactive retries. Exhaustive
request/local-flag combinations, writer/reference guards, uint8 aging boundaries,
ID reuse, interrupted drain/termination waits, transient reactivation during
inactive, reclaim and pager self-deadlock prevention are included. Native
services and layouts are explicit deterministic models, not kernel execution.
C panic tests only longjmp after Rust has returned (or before it was entered).

ASan instruments both C and Rust. LeakSanitizer is disabled because this
container cannot initialize it under ptrace restrictions. This is not a kernel
memory/concurrency sanitizer claim.

The target script builds an isolated staticlib and extracted actual C entries
for aarch64 softfloat ELF, x86_64 bare-metal ELF and both Darwin architectures.
It checks archive exports/C references/private ABI layout, plus ELF relocatable
C-to-Rust links with an explicit native-service unresolved-symbol allowlist.
ARM64 reserves x18; frame pointers/no-redzone are requested. The staticlib test
wrapper owns a panic handler only for this standalone fixture. Production
aggregation must use this crate's `ffi` rlib with one common panic runtime.

## Open gates

* Whole `vfs_subr.c` compile with real SDK/KDK headers and native vnode/mutex ABI.
  Target declaration shims prove only the private bridge and extracted codegen.
* Actual aggregate native kernel archive/link, boot, filesystem mounts/unmounts,
  concurrent namecache/SMR/drain/reclaim/pager stress and error injection.
* Architecture configuration matrix including arm64e/PAC/PPL/SPTM, sanitizers,
  tracing variants, kernel SIMD/stack/performance and 32-bit support.
* Complete vnode/usecount/holdcount/SMR lifetime and filesystem/name lookup port.

Do not enable the candidate in a real kernel based on host parity alone.
