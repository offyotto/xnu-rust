# XNU bit and bitmap primitives in Rust

An allocation-free, `no_std`, `unsafe`-free implementation of the primitives in
`osfmk/kern/bits.h` and `bsd/sys/bitstring.h` at upstream commit
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`. This crate is one integration unit
in the full XNU Rust rewrite. It is **not a linked or bootable XNU replacement**.
The existing kernel callers still use the original headers.

## Contracts preserved

- 64-bit bitmap words and byte-backed bitstrings use least-significant-bit
  indexing within each storage element.
- Word bitmap `first`/`next` scan **highest to lowest**. `lsb_first`/`lsb_next`
  scan lowest to highest. Searches return `Option<usize>` rather than C's `-1`.
- Scalar `bit_floor`, `bit_log2`, and `bit_ceiling` return **exponents**, despite
  the upstream comments referring to powers. The ceiling can be 64.
- Word bitmap searches, equality, emptiness and AND/OR/AND-NOT include the
  rounded final word's padding exactly as upstream. `full` and `not` clear
  padding. A caller requiring logical-only searches must keep padding zero.
- Byte bitstring searches ignore padding past `nbits`.
- Bitstring range endpoints are inclusive, including ranges crossing bytes.
- Atomic word setters and clearers return the **previous bit value**.
  Non-atomic `bit_set_if_clear` and `bit_clear_if_set` return **whether changed**.
- Atomic word operations accept Rust's explicit `Ordering`. Byte atomics use
  relaxed ordering as the original macros do. They do not publish other data.
- Only the required storage prefix is touched. The caller may use a suffix
  for unrelated storage. Every mutation validates all sizes before writing.

## Checked Rust boundary

`Error` reports undersized slices, out-of-storage indices, and invalid ranges.
No caller-provided pointer is dereferenced and no unchecked indexing is used.
The kernel must decide how these error returns map to its internal assertions.
`usize` counts avoid overflow in the C macros' `nbits + 63`/`nbits + 7` rounding.
Empty maps have defined safe behavior: no writes, no set bits, equal, both
empty and full. C paths that underflow at zero are not reproduced.

The original bit operations accept only a pointer and index, not a logical
length. Their Rust equivalents likewise permit any bit represented by the
slice, including padding. Explicitly check a logical bound where required.
The `_assign` Boolean operations permit in-place changes without aliasing
shared and mutable Rust references. Other overlapping aliases are disallowed.
For C's `out == in2` AND-NOT use `bitmap_and_not_from(out, in1, nbits)`.
Partial storage overlaps cannot be expressed with these safe slice APIs;
whole-buffer in-place operations are supported explicitly.

## Coverage map

| Source interface | Rust interface |
| --- | --- |
| `BIT`, `mask`, `extract`, `bits` | `bits::{bit, mask, extract, bits}` |
| `bit_assign/set/clear/test`, rotations, scans, counts, logarithms, conditional writes | Same names in `bits` |
| `atomic_bit_set/clear` | Same names in `bits`, with `Ordering` |
| `BITMAP_LEN/SIZE`, `bitmap_bit/index` | `bitmap::{bitmap_len, bitmap_size, bitmap_bit, bitmap_index}` |
| `bitmap_zero/full/is_empty/is_full/set/clear/test` | Same names in `bitmap` |
| `atomic_bitmap_set/clear` | Same names in `bitmap` |
| `bitmap_first/next/lsb_first/lsb_next` | Same names in `bitmap`, `Option` results |
| `bitmap_not/and/and_not/or/equal/and_not_mask_first` | Same names in `bitmap`, plus safe `_assign` variants |
| `bitmap_alloc/free` | Optional `alloc` feature using a fallible zeroed `Vec<u64>`; kernel allocator binding not supplied |
| `_bitstr_byte/mask`, `bitstr_size` | `bitstring::{bitstr_byte, bitstr_mask, bitstr_size}` |
| `bit_decl` | `[u8; bitstr_size(CONST_BITS)]` |
| `bitstr_test/set/clear`, atomic set/clear, ranges, first set/clear | Same names in `bitstring` |

## Validation

From the repository root, with the shared helper on this checkout:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bitmap
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bitmap --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bitmap --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-bitmap --all-features --all-targets -- -D warnings
```

The default build needs no C compiler, external crates, global allocator, or
platform SDK. The optional `alloc` feature needs a Rust allocator at final link.
The optional `c-oracle` feature requires a native C compiler and archiver. It
compiles the **actual upstream headers** into a host-only oracle. Shims replace
Apple compiler annotation/builtin spellings and the atomic include dependency;
the original algorithms are not copied or rewritten in the oracle. This
feature deliberately rejects cross compilation and is not for kernel builds.

Tests port `osfmk/tests/bitmap_test.c`, extend lengths to 1–256, exercise scalar
fields/scans/rotations, compare range operations with a bit-by-bit model, check
failure atomicity and zero lengths, and stress atomic operations from threads.
Differential tests exercise 20,000 scalar inputs, 1–513-bit word maps, and
1–257-bit byte maps, including nonzero padding and in-place operations.

### Cross-target evidence

With the bundled Rust 1.97.0 compiler and its matching Rust source, the crate
passed a `core`-only compile check for `aarch64-unknown-none`, and produced
Rust libraries for both `aarch64-apple-darwin` and `x86_64-apple-darwin`, with
and without the optional `alloc` feature. For example:

```sh
CARGO_HOME=/tmp/xnu-04-cargo RUSTC_BOOTSTRAP=1 ../../with-rust cargo build \
  --manifest-path rust-xnu/Cargo.toml -p xnu-bitmap --features alloc \
  --target aarch64-apple-darwin -Z build-std=core,alloc
```

`RUSTC_BOOTSTRAP` is used only to build matching standard-library components
from their installed sources, because prebuilt target components are absent.
The temporary writable Cargo cache is needed on this host because its default
Cargo home is read-only. The first `build-std` run fetched the compiler's pinned
sysroot dependencies; this crate itself has no external dependencies.
These checks establish Rust cross-codegen compatibility, **not Apple SDK
linking, target execution, kernel ABI compatibility, or boot success**.

## Outstanding integration work

- Bind allocation to XNU's allocator and failure/wait policy before enabling
  `alloc` inside the kernel. A user-space `Vec` allocation is not `kalloc_data`.
- Migrate actual scheduler/VM/pmap/other users to checked APIs or supply an
  independently reviewed ABI bridge. No C symbols are replaced here.
- Integrate the crate into the Apple build, validate machine-specific ABI,
  memory ordering in each caller, kernel linking, and boot tests on supported
  hardware. Host functional tests do not establish these properties.
- No whole-kernel or whole-subsystem completion claim is made by this crate.
