# XNU raw LZ4 in Rust

Allocation-free `no_std` implementation of the raw codec in pinned XNU
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`. Product code has no third-party
Rust dependencies and uses no C or assembly. Default builds forbid unsafe code;
optional `ffi` isolates documented raw-buffer adapters.

This is one dependency-bearing unit toward the complete XNU rewrite, **not a
kernel, a full VM compressor, a linked XNU replacement, or a boot result**.
Original upstream sources are retained. See `source-map.tsv` for exact coverage
and `NOTICE` plus the repository `APPLE_LICENSE` for licensing.

## Interfaces

- `encode(input, output, &mut HashTable) -> Result<usize, EncodeError>` implements
  raw buffer encoding, including table reset and 2 GiB block splitting.
- `encode_with_options(..., EncodeOptions { early_abort: true })` reproduces the
  optional `LZ4_EARLY_ABORT` policy. The normal upstream build disables it.
- `Encoder::new(input, scratch)` and `process(output, input_size,
  skip_final_literals)` implement the resumable `lz4_encode_2gb` worker.
  Progress includes only complete instructions. `position` counts consumed
  source bytes; concatenate produced bytes across calls. `with_options` enables
  early abort; `early_aborts` is a per-session counter rather than a mutable
  unsynchronized kernel global.
- `HashEntry` is `repr(C)` with the original two-u32 8-byte layout. `HashTable`
  owns 1024 entries, 8192 bytes, supplied by the caller. Only read-only entry
  snapshots are public; a session holds an immutable source and exclusive
  table borrow. No allocation, static mutable state or locking occurs.
- `decode(input, output)` returns consumed/produced counts and `InputEnd` versus
  `OutputFull`. **Partial output is successful, as in upstream.** Callers
  requiring an entire page must check expected decoded size. `InputEnd` does not
  itself know any externally expected decompressed size.
- `decode_with_history(input, output, history_len)` allows match references into
  an already initialized output prefix without changing that prefix.
- `DecodeError` reports the last complete instruction's source/output positions.
  A failed instruction may already have written literal bytes beyond that output
  count, like upstream. There is no transactional rollback.
- `encode_bound` includes the pinned C encoder's 128-byte output margin and one
  extra strict-bound byte. It is sufficient for a single nonempty block encoded
  without early abort. Multi-block trailing-literal rejection remains possible.

Example:

```rust
use xnu_lz4::{decode, encode, HashTable};
let input = [7_u8; 4096];
let mut encoded = [0_u8; 5000];
let mut scratch = HashTable::new();
let size = encode(&input, &mut encoded, &mut scratch).unwrap();
let mut decoded = [0_u8; 4096];
let result = decode(&encoded[..size], &mut decoded).unwrap();
assert_eq!(result.produced, input.len());
assert_eq!(decoded, input);
```

### Important compatibility details

The encoder retains the **x86_64 C algorithm** on all Rust targets: snapshot
four hash entries before sequential overwrites, first valid match preference,
backward extension, 32-byte forward matching granularity, original strict
literal budget conditions, and skipped-final-literal behavior. Native tests
compare both encoded bytes and final table entries to the pinned C source.
The safe algorithm validates candidate references before trusting scratch.

The ARM64 assembly encoder uses another match-search order and different budget
policy. The Rust stream is interoperable with it, but is **not promised
byte-identical or budget-identical** to ARM64 encoding. Tests use its actual
instructions in both directions. SIMD instructions, speculation and wild copies
are not reproduced. There is no performance-parity claim.

`decode` preserves forward-overlap expansion rather than using `memmove`.
Little-endian match distances are decoded without alignment requirements.
Output-exhaustion source cursors can lie inside an instruction and **are not a
standalone resumable state**. Replay the stream for a larger output or resume
only at known complete-instruction boundaries with retained history.

Empty raw input encodes to zero bytes. For short destinations the encoder can
reject data even if the wire payload would fit: this is XNU's margin policy.
Return storage after encode error contains at most a partial stream and must not
be submitted as a complete raw payload. Bytes beyond returned size are
unspecified; Rust does not perform the original speculative writes there.

Length overflow, invalid slice extents and absent output capacity are checked.
Decoder lengths beyond u32::MAX are rejected instead of wrapping. Undefined C
pointer operations and invalid scratch ownership are not compatibility goals.

## Optional original C symbols

`--features ffi` exports all four original symbols:
`lz4raw_encode_buffer`, `lz4raw_decode_buffer`, `lz4_encode_2gb`, and `lz4_decode`.
The corresponding consumer header is `include/xnu_lz4.h`. Do not link these
alongside the original definitions. The FFI uses the default, early-abort-off
encoder; mutable optional C early-abort globals are not exported.

Safety requires live, suitably aligned allocations with declared extents,
initialized source and history, mutually disjoint buffers/cells/scratch, exclusive
output/table ownership, valid ordered same-allocation worker pointers and
unchanged source history. These remain the **caller's obligations**, not
properties a wrapper can establish from numeric addresses. The C consumer test
exercises both buffer interfaces and both worker interfaces.

## Verification

From an assigned worktree, use `../../with-rust` (or an equivalent Rust/Clang
installation on PATH). Native oracle requires x86_64 Linux and Clang. It compiles
actual pinned C/header bodies and x86_64 assembly with platform includes and
Mach-O macro syntax adapted, not independently reimplemented algorithms.

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-lz4
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-lz4 --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-lz4 --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-lz4 --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-lz4 --check
../../with-rust cargo doc --manifest-path rust-xnu/Cargo.toml -p xnu-lz4 --features ffi --no-deps
```

13 behavior tests cover short/all-literal/extended/repeated/distant matches,
1200 generated roundtrip buffers, 900 small cases, history, checked errors,
margin boundaries, optional early abort and block concatenation. Six native
suites cover 3600 encoder corpus cases with table and exact bytes, 400 inputs
across budget boundaries, 240 multi-call sessions, 500 prefix-decoding corpora,
1000 optional early-abort cases and a separately compiled C consumer. Original
native code only receives valid compressed streams; malformed-data unit tests
run against bounded Rust APIs alone.

### ARM64 original-instruction interoperability

`tests/arm64_oracle.py` requires Unicorn 2.1.4 and LLVM clang/ld.lld/llvm-nm.
Install these separately, not as product dependencies. The script compiles the
original ARM encoder/decoder plus the C buffer/safe-worker code as freestanding
AArch64, adapting Mach-O parameter syntax and the non-arm64e stack-return
macros. It executes only valid compressed fixtures under Unicorn.

```sh
../../with-rust cargo run --release --manifest-path rust-xnu/Cargo.toml -p xnu-lz4 --example arm_fixtures -- produce /tmp/lz4-rust.bin
../../with-rust python3 rust-xnu/crates/xnu-lz4/tests/arm64_oracle.py /tmp/lz4-rust.bin /tmp/lz4-arm.bin
../../with-rust cargo run --release --manifest-path rust-xnu/Cargo.toml -p xnu-lz4 --example arm_fixtures -- verify /tmp/lz4-arm.bin
```

900 Rust streams decode through the original ARM code; 900 ARM-produced streams
decode through Rust. Only 379 happen to be byte-identical, illustrating the
intentional algorithm-profile distinction. This is an emulator test, not a
hardware/Apple SDK/kernel test.

### Cross-target compilation

With rust-src/sysroot dependencies and a writable Cargo cache:

```sh
CARGO_HOME=/tmp/xnu09-cargo-home RUSTC_BOOTSTRAP=1 ../../with-rust cargo build \
  --release --manifest-path rust-xnu/Cargo.toml -p xnu-lz4 --features ffi \
  --target aarch64-unknown-none-softfloat -Z build-std=core,compiler_builtins --offline
```

Repeat for `x86_64-unknown-none`, `aarch64-apple-darwin`, and
`x86_64-apple-darwin`. These compile library archives, **not linked kernel images**.
The bundled compiler warns about future-incompatible code in its own softfloat
`core` source; this is not a warning from the crate.

## Remaining integration and unverified behavior

No original symbols/callsites have been removed or redirected in XNU's build.
No Apple SDK/KDK link, kernel boot, VM pager-level behavior, kernel concurrency,
ABI review on Apple hardware, Miri, kernel performance/stack-budget validation or
ARM64e pointer-authentication validation was performed. Inputs exceeding 2 GiB
are handled structurally but were not allocated and exercised in the corpus.

The runtime-specific default compressor path, WKdm/LZ4 hybrid selection,
compression statistics, per-CPU scratch allocation, panic mapping and VM object
ownership remain separate integration work. Kernel builds must enforce their
own floating-point/SIMD, panic and linker policies. ARMv7 assembly referenced by
selection macros is not present in the pinned repository and is not claimed
implemented. The KDP `out_lz4.c` stage relies on another compression interface and
is not replaced by this raw codec.
