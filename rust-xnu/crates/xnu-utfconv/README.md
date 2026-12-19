# XNU VFS Unicode conversion in Rust

This crate is one implementation unit of the complete XNU rewrite. It is not a
bootable kernel or a claim that the VFS subsystem is fully ported.

## Source and coverage

Pinned upstream: `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.

| Upstream | Rust coverage |
| --- | --- |
| `bsd/sys/utfconv.h` | All six flags, endian flags, and all seven public routines |
| `bsd/vfs/vfs_utfconv.c` | Classification, length estimate, UTF-8 encode/decode/validate/normalize, recursive decomposition, binary table search, Hangul composition/decomposition, canonical ordering, SFM mapping |
| `bsd/vfs/vfs_utfconvdata.h` | All seven Unicode 3.2 data arrays, translated without content changes |

The upstream source and `APPLE_LICENSE` are retained. This implementation and
its derived data retain the Apple Public Source License header.

## Public interface

`unicode_combinable(u16)` and `unicode_decomposeable(u16)` return predicates.
`utf8_encodelen(&[u16], altslash, flags)` returns the historical length estimate.
`utf8_encodestr` and `utf8_decodestr` take bounded source/destination slices.
`utf8_validatestr(&[u8])` returns `Result<(), Error>`.
`utf8_normalizestr(&[u8], &mut [u8], &mut [u16], flags)` uses caller-owned
UTF-16 scratch. `normalization_scratch_len` reports the scratch requirement.

All conversions return `Conversion { written, error }`. **`written` is bytes,
including for UTF-16 output**; it excludes an output NUL. `Conversion::errno()`
uses Darwin values 0, 22 (EINVAL), and 63 (ENAMETOOLONG), not Linux errno values.

```rust
use xnu_utfconv::{utf8_decodestr, UTF_DECOMPOSED};
let mut units = [0; 8];
let converted = utf8_decodestr("é".as_bytes(), &mut units, 0, UTF_DECOMPOSED);
assert_eq!(converted.errno(), 0);
assert_eq!(converted.written, 4);
assert_eq!(&units[..2], &[0x0065, 0x0301]);
```

The default library is `#![no_std]`, `#![forbid(unsafe_code)]`, allocation-free,
and has no dependencies. Python is used only to explicitly regenerate/check
checked-in tables. C is built only with the opt-in `reference-tests` feature.

## Compatibility details retained

- Unicode 3.2/HFS-specific exclusions are not modern generic NFC/NFD.
- The decoder/validator stop at the first literal NUL. Encoding processes every
  UTF-16 unit, including embedded NUL, which becomes U+2400.
- Slash replacement, SFM private-use mapping and trailing-character rules match
  the pinned source, including the slash/colon convention.
- Combining runs are canonically reordered even without a normalization flag.
- Decomposition wins over precomposition in the decoder; normalization rejects
  simultaneous or missing normalization flags.
- The decoder checks capacity before attempting a composition. A supplementary
  scalar can leave its high surrogate as partial output on capacity exhaustion.
- Decoder error exits skip the final combining-run sort and endian swap.
- The encoder preserves legacy lone-surrogate output and rejects U+FFFE/U+FFFF.
  Its historical estimate counts lone surrogates differently from the actual
  encoder and ignores SFM. It must not be treated as input validation.
- Normalization's ASCII fast path needs no scratch and does not impose the
  non-ASCII `MAXPATHLEN` check. The non-ASCII path transforms the whole input,
  and a decode failure leaves the previously copied ASCII prefix.

## Bounded Rust API differences and integration obligations

The Rust API does not promise compatibility with out-of-bounds C behavior.
Zero-capacity terminated encoding returns `NameTooLong` without a write.
Truncated illegal UTF-8 escaping uses only bytes in the input slice. UTF-16
slice capacities are whole units; the normalization scratch budget is the
original byte formula rounded down to whole units. A too-small caller-provided
scratch buffer returns `NameTooLong`. Invalid flags return zero bytes and do
not mutate output, rather than leaving an out-parameter unspecified.

Still outstanding before replacing the upstream entry points:

1. C ABI adapters, exact symbol export/visibility, and byte-length-to-slice
   validation for existing callers. No `no_mangle` symbols are exported here.
2. Kernel allocator/lifetime integration for the normalization scratch buffer.
   No global allocator, `kalloc_data`, stack policy, or allocation failure
   behavior is assumed by this crate.
3. Callsite migration, XNU makefiles/linker integration and architecture build
   options, including kernel-compatible panic handling and no-red-zone policy.
4. Apple SDK/KDK compile/link/boot testing on supported systems. Cross-target
   `cargo check` is not proof of any of those properties.
5. Kernel workload benchmarks and filesystem interoperability tests against
   mounted volumes/network clients. No timing or production-performance claims.

## Reproducible checks

From the worktree root, with the shared helper:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-utfconv
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-utfconv --features reference-tests
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-utfconv --features reference-tests --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-utfconv --all-targets --features reference-tests -- -D warnings
python3 rust-xnu/crates/xnu-utfconv/tools/generate_tables.py --check
```

The 16 unit tests cover boundary behavior, flags, SFM, canonical ordering,
normalization, safe partial outputs, all 11,172 Hangul syllables, the complete
BMP decomposition domain, and 10,000 bounded-slice cases.

The six native C differential suites compare all 65,536 BMP classifications
and encoder inputs across modes; every Unicode scalar decoder/validator across
three modes; a mixed-script corpus across all 64 flag combinations and small
capacities; and 70,000 seeded UTF-16, Unicode and byte-sequence cases. They
compare status, output length, contents and unchanged tail sentinels. The C
oracle is the pinned upstream file with headers/platform dependencies shimmed,
not a second handwritten copy. C tests do not exercise undefined buffer cases.

For a toolchain with `rust-src` but without prebuilt cross-target `core`, the
following compile check was used (bootstrap is only for building `core`):

```sh
CARGO_HOME="$PWD/rust-xnu/target/cargo-home" RUSTC_BOOTSTRAP=1 \
  ../../with-rust cargo check --manifest-path rust-xnu/Cargo.toml \
  -p xnu-utfconv -Z build-std=core --target aarch64-unknown-none
# Repeat with --target x86_64-unknown-none.
```

These checks do not run or link a kernel. The `reference-tests` C oracle is
native-host-only and must not be enabled for cross-target product builds.
