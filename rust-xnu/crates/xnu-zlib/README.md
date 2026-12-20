# XNU zlib Rust candidate

**Not a native replacement, and not a million-line migration.** This candidate
contains mechanical Rust translations of all eleven `libkern/zlib/*.c` units
for one recorded LP64 host configuration. Those C files contain 6,959 physical
lines, including comments and inactive configurations. This is an input-size
measurement, **not** verified source coverage. Original C remains selected by
all native builds. No production caller or aggregate component was activated.

## What is here

The deflate/inflate engines, backward inflate, Huffman tables/tree construction,
Adler-32/CRC-32 checksums and combine functions, buffer convenience routines,
and zlib version/error utilities. The 52 externally defined symbols, including
constants, are listed in `exports.json` and namespaced `xnu_rust_zlib_*`.
Core algorithms are generated unsafe Rust, **not** safe wrappers around C.
Only `adler32_bytes` and `crc32_bytes` expose safe slice APIs.

All original algorithms and input hashes are recorded in `source-manifest.json`.
The source commit is `0e72d04957b5de3d31fe40eeec0e64a71559348f` from
`https://github.com/offyotto/xnu-rust`. Source licenses are retained in
`LICENSE.sources` and the original tree.

## Checks

With Rust 1.97, Clang 22, `ar`, and Python available:

```sh
make rust-zlib-test
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-zlib --features oracle --release
cargo test --manifest-path rust-xnu/Cargo.toml --workspace
make rust-candidate-test
```

The `oracle` feature builds the **unchanged** original C with symbol renaming,
not a rewritten oracle. The host bridge supplies initialized allocations and a
fatal-panic adapter only for tests. Tests cover 1,680 exact compressed outputs
and both cross-decompression directions, 100 compression-level transitions,
checksums/combine, dictionary streams, bounded output, allocator failure,
version checks, and all fourteen `z_stream` field offsets. This does not cover
all error paths, concurrency, uninitialized allocation contracts, every optional
C configuration, or every exported function. Passing unit tests is not boot
verification.

XNU changes `Z_FINISH` to **5**, not upstream zlib's usual 4. Tests use the XNU
value. The original Adler combine result is retained even when an empty suffix
produces a noncanonical checksum; the C oracle is the parity authority.

## Reproduction

```sh
python3 rust-xnu/crates/xnu-zlib/tools/regenerate.py --transpiler c2rust-transpile
```

The working translator was C2Rust 0.21.0 linked to LLVM/Clang 21.1.2 (Alpine
packages; versions, official download URLs and digests are in
`translator-packages.json`). C2Rust 0.22.1 linked to LLVM 23 failed to translate `deflate.c`, first
being killed and then failing a 2 GB allocation under a memory limit. The
working version, not the failed output, produced all committed modules.

The recipe uses `KERNEL=1`, `XNU_KERNEL_PRIVATE=1`, real XNU zlib headers, host
LP64 string declarations, and the actual noreturn/cold/format semantics of
XNU's `__abortlike`/`__printflike` attributes. This is **not** an Apple SDK build.
Other C configurations are not claimed translated.

Postprocessing adds explicit Apple callback guards; namespaces symbols; replaces incomplete pointer-only types
with opaque representations; avoids references to static C storage via raw
addresses; and compares the pinned deflate table's three algorithm classes
instead of Rust function-pointer identity. `static_mut_refs` is denied. The callback inventory additionally records optional
function-pointer aliases and explicit casts. They are **unresolved**, not approved:
`make rust-ptrauth-check` still fails closed. The saved inventory is regenerated
after this addition; native approval and machine-code requirements are unchanged.

## Open boundaries

- Every Apple target is rejected by a compile-time guard. Callback pointers have
  no reviewed arm64e authenticated ABI. Do not weaken this gate to make a build
  pass. No native source macro or aggregate manifest registration was added.
- Raw functions require the same valid pointers, lengths, ownership and stream
  lifecycle as C, plus **initialized allocation contents** for this generated
  Rust. The host tests satisfy that extra precondition with `calloc`; native
  allocator equivalence is not proved. No safe streaming API is promised.
- Kernel-mode buffer convenience routines retain the source's callback setup;
  they must not be called assuming user-space default allocators are available.
- C callback failure invariants and generated panic sites still need manual
  review. No complete unsafe audit or no-panic/no-SIMD proof is claimed.
- No Apple SDK/KDK, genuine native XNU link, kernel load, or boot was available.
- A line-count target is not met by tables, formatting, comments, duplicated
  declarations, or generated scaffolding. They are not counted as converted C.
