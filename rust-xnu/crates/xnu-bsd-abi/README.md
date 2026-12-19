# BSD production-entry migration bridge

This is an **opt-in candidate**, not a completed BSD rewrite or a bootable XNU.
Upstream is pinned at `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.

## Production connection

`bsd/vfs/vfs_utfconv.c` keeps the existing public ABI from
`bsd/sys/utfconv.h`. Compiling that actual source with `XNU_RUST_UTFCONV=1`
selects seven prefixed Rust exports. The default configuration remains C.
The unchanged `xattr_validatename` caller uses the selected validator; the
`vn_getxattr`, `vn_setxattr`, and `vn_removexattr` paths retain their existing
vnode, authorization, MAC, filesystem-dispatch and user-copy behavior.
The DTrace validator caller also retains the same public entry.

No Rust algorithm is duplicated: `xnu-utfconv` remains the Unicode 3.2 engine.
Its existing slice APIs now delegate to the same engines through an `Output`
trait. The raw adapter writes to initially uninitialized C buffers, tracks the
initialized prefix, bounds-checks writes/reads, and never forms `&mut [u8]` or
`&mut [u16]` over uninitialized output. This matters for real kernel buffers.
No extra output scratch buffer or global allocator is introduced.

All seven entry points retain flags, Darwin errno, lengths in **bytes**, legacy
slash/SFM/NUL mappings, partial output and unchanged tails. Input and output
must stay live and exclusively owned under the existing caller's synchronization.
They are **kernel pointers**, not direct user addresses. The kernel's existing
copyin/copyout, locks, credentials, references and lifecycle are not bypassed.

C overlap calls stay on the original C implementation. UTF-16 alignment and
whole-unit output capacities are checked before selecting the Rust path.
No assertion is replaced with a recoverable success; Rust invariant failures
reach C `panic` and never unwind through the C ABI.

### Normalization allocation

Stack scratch remains 32 UTF-16 units. Only a reached non-ASCII path of at most
MAXPATHLEN bytes allocates, using C callbacks to `kalloc_data(..., Z_WAITOK)` and
`kfree_data`. The requested allocation extent is the original 2*inlen/3*inlen
byte bound. Scratch is explicitly initialized before it becomes a Rust slice.
The allocation guard retains and frees the **original allocation byte count**;
it does not substitute the decoder's resulting output count. Allocation failure
returns ENOMEM rather than dereferencing a null pointer. These are explicit
bounded safety choices, not an assertion of identical allocator side effects.
Invalid normalization flags leave the output-length word unchanged as C does.

## Tests

From the worktree root, with the shared toolchain:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-abi --features c-integration
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-abi --features c-integration --release
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-utfconv --features reference-tests
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-abi -p xnu-utfconv --all-features --all-targets -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-bsd-abi -p xnu-utfconv -- --check
../../with-rust python3 rust-xnu/crates/xnu-bsd-abi/tools/check-targets.py
```

The native `c-integration` build compiles three copies: exact pinned Apple C
loaded from Git, the full changed source with the Rust gate enabled, and the
full changed source with the gate disabled. It includes actual public header
declarations; only unavailable platform includes, allocation, byte swapping,
and panic declarations are shimmed. Unicode tables and the public ABI header
are checked against the pinned revision. The original `xattr_validatename`
function body is extracted from its production source and linked to each
variant; **the whole vfs_xattr translation unit is not compiled**.

Six reused differential suites drive the C entries, not direct Rust helpers:
all BMP predicates/encoder modes, every Unicode scalar decoder/validator,
small capacities/all 64 flags, 70,000 seeded UTF-16/byte/normalization cases,
and full output/tail comparison. Six boundary suites cover actual xattr
validation, uninitialized outputs, exact allocation/free extents, ASCII/no-space
fast paths, untouched outputs on invalid flags, overlap fallback, zero extents
and odd input byte counts. Both C and Rust also pass AddressSanitizer using
`tools/check-asan.sh`; LeakSanitizer is disabled because this container blocks
its ptrace startup. Undefined original C operations are not oracles:
zero-size terminated encoding and truncated escape expansion use bounded Rust
expectations rather than reproducing invalid accesses.

`check-targets.py` creates static libraries and compiles the **entire actual
changed C translation unit** for ARM64 soft-float ELF, x86-64 bare-metal ELF,
ARM64 Darwin and x86-64 Darwin. It checks C undefined references against Rust
exports. Its platform declaration shim is still not an Apple SDK build.
Darwin target code generation does **not** establish kernel-safe SIMD, ARM64e
pointer authentication, protected sections or complete target flags.

## Build and remaining gates

`kernel/Cargo.toml` creates a candidate no_std static library, panic=abort,
with a leaf panic handler calling the existing variadic C `panic` symbol.
The eventual whole-kernel build must unify panic handling and compiler-builtins
rather than linking several leaf staticlibs with duplicate runtimes.
No shared MakeInc configuration is changed. Enabling a macro without linking
the required archive intentionally fails at link rather than falling back
silently. Source fallback remains until kernel target, linking and boot gates
have passed. See `source-map.tsv` for exact path status.

Still open: full SDK/KDK compile/link; kernel target policy and PAC; mounted-volume
and DTrace runtime; interrupt/concurrency/stack/performance validation; syscall,
process, descriptor, socket/network, vnode/mount/namecache and all other BSD
implementation migration. No lifecycle or data-structure ABI has changed here.
