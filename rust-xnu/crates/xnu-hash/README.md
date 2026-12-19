# xnu-hash

Allocation-free, `no_std`, safe Rust port of every implementation in pinned XNU
`libkern/os/hash.h`. No third-party dependencies, C code, allocator or runtime
library is required in normal builds. This is a shared full-rewrite integration
unit; no original source or kernel caller has been replaced.

## Interface and invariants

- `os_hash_jenkins_update(bytes, state)` and `os_hash_jenkins_finish(state)` keep
  the exact incremental, wrapping 32-bit behavior.
- `os_hash_jenkins(bytes, seed)` and `os_hash_jenkins_unseeded(bytes)` express both
  C overloads without overloaded symbols.
- `os_hash_kernel_pointer(address)` treats `usize` as an opaque address token,
  retaining the native-width shift/truncation/wrapping multiplication and byte
  swap. It never dereferences a pointer. **This is not PAC stripping.** The
  caller must provide the same authenticated/stripped address XNU would hash.
- `os_hash_uint64(value)` preserves the exact wrapping integer mixer and final
  32-bit truncation.

All functions are `const` and `#![forbid(unsafe_code)]` applies to the library.
These are non-cryptographic helpers, not encryption, authentication, or password
hash primitives. The pointer/integer helpers retain the original restriction to
trusted kernel-internal values; use in hostile-input tables is not endorsed.

## Verification and reproduction

From `rust-xnu/`, prefix commands with `../../../with-rust` if Rust is not on
PATH (or run `../../with-rust cargo --manifest-path rust-xnu/Cargo.toml ...`
from this worktree root):

```sh
cargo test -p xnu-hash
cargo test -p xnu-hash --features c-oracle
cargo test -p xnu-hash --features c-oracle --release
cargo clippy -p xnu-hash --all-features --all-targets -- -D warnings
```

The optional **native-host-only** oracle extracts the original, unchanged
bodies by exact function markers from the repository's pinned header. Only
platform includes/Clang overload annotations are omitted; host wrappers export
all primitives, with the seeded-zero overload verifying the unseeded alias.
The reference build uses the host C compiler, `-fwrapv` for the original signed
pointer-shift convention, and no Apple SDK. This does not test an Apple ABI.

Passing tests cover known byte values; compile-time evaluation; all split
positions of a 1,025-byte stream; 250,000 seeded integer/pointer/finalizer parity
inputs; 10,000 seeded byte streams with variable seed/length/split; every
one-byte value at boundary seeds. The corpus verifies functional equality,
not hash security or attack resistance.

`cargo build --lib -Z build-std=core,compiler_builtins` is usable with the shipped
Rust sources and `RUSTC_BOOTSTRAP=1` for bare-metal/Darwin rlib code generation.
Cross compilation is not target execution, kernel linkage, boot, or instruction
performance verification. Only the 64-bit Linux native oracle was executed;
32-bit pointer semantics are compile checked, not C-differential executed.

## Integration gaps

No C ABI exports or production-callsite migration. No pointer-authentication
instructions, kernel build/link, actual kernel object access, or kernel runtime
measurements. Hashes operate on caller-provided identity tokens; owning and
synchronizing the actual objects remains the integrating subsystem's task.
See `source-map.tsv` and `LICENSES` for source associations and upstream notices.
