# XNU WKdm in Rust

A dependency-free, allocation-free `no_std` implementation of the active XNU
WKdm memory-page compressor and decompressor. This is one implementation unit
of the full XNU rewrite, **not a bootable kernel or a completed VM subsystem**.
The default shipping library contains no C or assembly and forbids unsafe Rust.
An optional `ffi` feature isolates raw-pointer conversion and exports the six
original architecture-specific C entry points.

## Upstream coverage

Pinned baseline: `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.

| Original source/interface | Rust implementation |
| --- | --- |
| `osfmk/x86_64/WKdmCompress_new.s` | `compress`, `Profile::X86_64_4K` |
| `osfmk/x86_64/WKdmDecompress_new.s` | `decompress`, 4K page |
| `osfmk/x86_64/WKdmData_new.s` | Dictionary-index table in `hash.rs` |
| `osfmk/arm64/WKdmCompress_4k.s` | `compress`, `Profile::Arm64_4K` |
| `osfmk/arm64/WKdmCompress_16k.s` | `compress`, `Profile::Arm64_16K` |
| `osfmk/arm64/WKdmDecompress_{4k,16k}.s` | `decompress`, selected page size |
| `osfmk/arm64/WKdmData.s` | Same dictionary table; unpacking is expressed in Rust |
| `osfmk/vm/WKdm_new.h` | Optional `ffi` entry points and `include/xnu_wkdm.h` |

The older `libkern/kxld/WKdm{Compress,Decompress}.c` uses a different historical
header/dictionary convention and references a `WKdm.h` absent from this pinned
checkout. It is **not** silently treated as the active format or claimed migrated.

Implemented behavior includes:

- All four tags: zero, exact dictionary hit, 22-bit partial hit and full miss.
- The 16-entry direct-mapped dictionary with the actual upstream lookup table.
- Byte-lane-interleaved 2-bit tags and 4-bit indices, and 3x10-bit low words.
- Current three-word section-offset headers and little-endian stream encoding.
- Sparse streams with the 17185 marker and 16-bit byte offsets.
- Zero/uniform pages represented out of band, not as an empty compressed stream.
- Original checkpoint estimates, sparse-selection estimate, page-size scaling,
  and strict/nonstrict byte-budget boundary behavior.
- ARM64's lack of the x86 initial budget check, including zero-page behavior.

## Checked API

```rust
use xnu_wkdm::{compress, decompress, Compression, Profile};

let profile = Profile::X86_64_4K;
let mut page = [0u32; 1024];
page[10] = 0x12345678;
let mut encoded = [0u8; 4364];
let mut scratch = [0u8; 4096];
let result = compress(&page, &mut encoded, &mut scratch, 4096, profile).unwrap();
let mut restored = [0u32; 1024];
match result {
    Compression::Uniform(value) => restored.fill(value),
    Compression::Encoded { bytes, .. } => {
        decompress(&encoded[..bytes], &mut restored, profile).unwrap();
    }
}
assert_eq!(restored, page);
```

The safe encoder requires exactly one page of input, one page of scratch and
only enough destination space for the eventual stream. The dictionary lives in
64 bytes of local storage. The decoder needs no scratch and validates complete
section counts/bounds before changing output. Unaligned byte buffers work.
Compression errors and uniform results leave destination contents unchanged;
this is stronger than the upstream scratch/output-on-error contract.

Budgets above `i32::MAX` are rejected rather than reproducing signed wraparound
outside the expected kernel budget range. Decoding requires the exact stream
length. It rejects truncated streams, inconsistent section counts, malformed
sparse records and out-of-page/misaligned sparse offsets. Padding bits are
ignored, and repeated sparse indices retain the upstream last-write behavior.
The legacy decoder assumes valid compressor output; its behavior for malformed
buffers is not a compatibility target.

## Optional raw ABI

Enable `ffi` to export `WKdm_compress_new`, `WKdm_decompress_new`,
`WKdm_compress_4k`, `WKdm_decompress_4k`, `WKdm_compress_16k`, and
`WKdm_decompress_16k`. Names acquire normal platform C symbol mangling.
The original assembly must not also be linked under those symbols.

The unsafe caller must provide separate live, properly sized buffers and
serialize access. Compression destination allocation must cover the documented
worst case: `12 + page_bytes/16 + page_bytes`. The budget does not change that
raw allocation contract. Decoder scratch is ignored and may be null. A legacy
void decoder cannot report a checked error; malformed streams leave the page
unchanged. Call the Rust checked API when error reporting is needed.

## Verification commands

From the XNU worktree root (the shared `../../with-rust` helper selects Rust):

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-wkdm
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-wkdm --all-features
../../with-rust cargo test --release --manifest-path rust-xnu/Cargo.toml -p xnu-wkdm --all-features
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-wkdm --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml --all -- --check
```

`upstream-oracle` is test-only and requires native x86_64 Linux plus a host C
compiler and archiver. It compiles the **actual pinned assembly**, not a copied
reference algorithm. The only adaptations are Mach-O `.const` to ELF `.rodata`,
Mach-O power-of-two alignment to ELF `.p2align`, and a GNU non-executable-stack
annotation. Tests compare exact successful bytes and return results and decode
in both directions. All assembly inputs are valid, compressor-produced data.
With `ffi` also enabled, a separately compiled C caller exercises all six Rust
entry points. No C or assembly is compiled when `upstream-oracle` is disabled.

For original ARM64 instruction execution on a non-ARM host:

```sh
python3 -m pip install --target /tmp/wkdm-emulator unicorn==2.1.4
../../with-rust cargo run --manifest-path rust-xnu/Cargo.toml -p xnu-wkdm \
  --example oracle_vectors -- /tmp/wkdm-arm-fixtures.bin
PYTHONPATH=/tmp/wkdm-emulator ../../with-rust python3 \
  rust-xnu/crates/xnu-wkdm/tests/arm64_oracle.py /tmp/wkdm-arm-fixtures.bin
```

The ARM harness requires LLVM clang, ld.lld and llvm-nm. It adapts Mach-O
section/GOT relocation spellings to ELF while retaining the original
instructions, then runs them with Unicorn. Both 4K and 16K stream formats and
compressor budget/status conventions are exercised. This is an emulator test,
not hardware performance or an Apple kernel execution claim. The ARM assembly
is built with `KERNEL=0`; its kernel-only prologues and SIMD context-save paths
are not exercised by this oracle.

A compiler with matching `rust-src` can type-check freestanding and Darwin
libraries without an SDK link. A writable Cargo cache is needed for the compiler
source dependencies, not for dependencies of this crate:

```sh
CARGO_HOME=/tmp/wkdm-cargo RUSTC_BOOTSTRAP=1 ../../with-rust cargo check \
  --manifest-path rust-xnu/Cargo.toml -p xnu-wkdm --features ffi \
  -Z build-std=core,compiler_builtins --target aarch64-unknown-none
```

Repeat for `x86_64-unknown-none`, `aarch64-apple-darwin`, and
`x86_64-apple-darwin`. `cargo check` is not a final kernel link or boot test. Optimized freestanding
`cargo build --release` was also verified for `x86_64-unknown-none` and
`aarch64-unknown-none-softfloat`, with `ffi` and locally built core/compiler
builtins; these produce Rust library archives, not kernel images.

## Integration and remaining evidence

No upstream source is removed, no Apple build rule is switched, and no VM call
site is changed by this crate. VM segment storage, pager integration, LZ4/hybrid
selection, global counters, locks, interrupt/preemption behavior and panic
plumbing remain separate work. The kernel must select no-red-zone and appropriate
SIMD/FP code-generation rules, supply its runtime symbols and validate actual
stack usage. Scalar Rust does not automatically mean the compiler emits no SIMD.

No SDK/KDK kernel link, hardware boot, hibernation/swap recovery, on-device stress
run, sanitizer/Miri run or performance parity is claimed. The upstream optimized
instruction sequences are replaced by equivalent algorithms, not retained as a
hidden fallback. Review the data-format and raw-pointer contracts before wiring
this crate into the real VM compressor entry points.
