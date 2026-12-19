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

## Network entry checkpoint

`XNU_RUST_INET=1` independently selects the reused `xnu-inet` algorithms from
all five public functions in `libkern/net/{inet_aton,inet_ntoa,inet_pton,inet_ntop}.c`.
These are actual kernel conversion entry points used throughout BSD networking,
not a stand-alone Rust demonstration. No packet, protocol, routing, socket,
process or syscall state machine has yet been replaced. The aton migration is
LP64-only; C remains active on historical non-LP64 configurations.

- `inet_aton` retains optional-null output, legacy numeric grammar and network
  bytes in in_addr_t. `inet_pton` retains 1/0/-1 and untouched failure outputs.
- Unsupported parser families inspect neither pointer. C strings are parsed
  fully before output writes, retaining valid original in-place parse behavior.
- `inet_ntop` zeros the entire destination **before** reading the source, even
  for aliases, and returns the original destination pointer or NULL. No truncation.
- `inet_ntoa_r` truncates with a NUL when capacity is nonzero; tail bytes are
  unchanged. The original C `inet_ntoa` still owns its 16-byte static buffer,
  retaining pointer identity/overwrite/nonreentrancy instead of silently changing
  a public lifetime contract. Rust does not create references to shared storage.
- C static assertions enforce the unsigned 32-bit socklen_t/in_addr_t and original
  in_addr field layout. The Rust FFI takes raw bytes or an in_addr_t scalar, not
  a guessed Rust sockaddr structure. Buffers may initially be uninitialized.

Five network differential suites reuse the previous corpus through compiled
actual C entries: all IPv4 octets, IPv6 zero-run masks/all small capacities,
100,000 seeded addresses, 100,000 grammar strings and 70,000 base-zero forms.
Five more suites cover alias ordering, default-gate C, static buffer lifetime
and tails, optional/null/unsupported-family behavior, exact returned pointers,
and uninitialized output. No tests send network traffic.

The network oracle compiles all four exact pinned conversion files and the
pinned IOKit strtoul dependency, with declaration/string-format shims. Candidate
and disabled copies compile the actual modified C files. The original full
network public headers/TCP caller translation units are **not** SDK-compiled.
`check-targets.py` now compiles all five changed production TUs for each target;
the two ELF configurations also pass a combined C→Rust relocatable link with
only allocator-shim and panic services unresolved. A relocatable link is not
an SDK kernel link, executable kernel image or hardware/runtime verification.

The reused xnu-inet dependency retains its ISC/MIT/BSD-derived source notices
in its own LICENSES file; preserve those notices with redistributed artifacts.
