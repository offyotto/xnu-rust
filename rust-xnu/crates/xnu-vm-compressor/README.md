# XNU VM compressor dispatch in Rust

`no_std`, allocator-free composition of the existing `xnu-wkdm` and `xnu-lz4`
crates. Product code forbids unsafe code. This ports the software algorithm
selection/dispatch unit from pinned XNU
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`, not the VM pager or full compressor
subsystem. No original production callsite has been replaced and **no kernel
link or boot is claimed**.

See `source-map.tsv`, `NOTICE`, and the root `APPLE_LICENSE` for exact source
associations and licensing. All shared full-kernel rewrite work remains in scope;
this unit moves the codec implementations into a real composed execution path.

## Public interfaces and ownership

- `Compressor::new(profile, mode, collect_statistics)` owns the tuneables,
  selector state, counters and selected codec. A mutable borrow serializes
  updates; there are no unsynchronized global counters or implicit locks.
- `initialize(BootOptions)` applies the upstream architecture/boot-option policy.
  Options are already parsed, not a replacement for `PE_parse_boot_argn`.
- `preselect` and `selector_update` preserve threshold evaluation order and
  original u16/u32/u64 wrap behavior. All original tuneable/statistic fields are
  retained in `repr(C)` types with their original field order.
- `compress(input_words, output_bytes, Scratch, budget)` calls the actual safe
  WKdm/LZ4 implementations. `budget` is a logical destination capacity and must
  fit output; source length must match the profile's exact page size.
- `compress_using(Backend)` exposes the same dispatcher for platform-provided
  codecs or deterministic behavior tests. It checks returned codec lengths for
  the positive signed-32-bit domain. Backend calls own their buffer policy.
- `decompress(codec, source, output_words, temporary_bytes)` decodes exactly one
  page, checks the decoded size and returns the unknown-population-count value.
  Valid compressed payloads are the source of kernel-compatibility claims.
- `legacy_{encode,decode}_scratch_bytes` return the original union-size queries.
  `encode_scratch_bytes` and `decode_scratch_bytes` report the safe Rust storage
  requirements instead. The two layouts are intentionally not conflated.

`Scratch` borrows one page of temporary bytes and a separate 8192-byte LZ4 hash
table. WKdm working space is reused for little-endian LZ4 source staging after
its attempt. This requires page+8192 encoding bytes rather than the original
max(page,8192) aliased union. Decoding needs one page of temporary bytes only for
LZ4; WKdm decoding does not require it. No stack-sized page arrays or allocation
are hidden inside the library; the caller chooses storage.

`CompressionOutcome::Uniform(value)` is a page represented by a separate saved
word, not an empty compressed payload. The VM caller must retain/restore that
word, as with upstream; do not call `decompress` with an empty WKdm stream.
A successful encoded outcome provides codec and byte count. A failure reports
the last selected codec, if any, and the unknown population count.

## Important exact policy details

1. Hybrid selection does **not** pick the smallest result. If it tries LZ4 after
   successful WKdm, the LZ4 result wins even if larger; if LZ4 fails, it reports
   failure rather than falling back to the overwritten WKdm stream.
2. `Mode::Default` is a separate path in `vm_compressor.c`, not a synonym for
   explicit `Mode::Wkdm`. This dispatcher returns `DefaultCodecIsSeparate`
   without invoking a codec, matching upstream metacompressor's failure/no-codec
   behavior. Callers must route the default path elsewhere.
3. ARM initialization chooses Hybrid and raises the threshold to 12288 for 16K
   pages. `-vm_compressor_wk` selects Default and overrides the hybrid flag.
   x86 validates the boot codec but does not assign its current mode, just as
   the pinned source's `#if __arm64__` control flow specifies.
4. A zero failure-skip maximum resets failure tracking on every preselection.
   Run/skip increments wrap at the original narrow field widths.
5. Some selector totals are always updated, while diagnostic totals and
   compression/decompression counters follow `collect_statistics`, matching
   DEVELOPMENT/DEBUG builds. Untouched historical counters remain untouched.
6. ARM64 LP64 uses population sentinel 262143 even with 4K pages; x86_64 uses
   65535. This ports that formula only, not the rest of `c_slot` storage.
7. The CPU codec paths do not modify the caller's original `incomp_copy` flag.
   This API does not invent an incompressible-copy ownership transfer.

### Architecture distinction

WKdm uses the chosen X86_64_4K, Arm64_4K or Arm64_16K profile. The current LZ4
crate deliberately uses the pinned C/x86 matching/budget profile on all Rust
targets. Its streams interoperate with original ARM code but may differ in
size and success budget, so an ARM run's size-driven future selector state can
also differ. **ARM policy logic is C-parity tested; full ARM codec+selector
bit-for-bit parity is not claimed.** A future ARM-identical backend can use the
existing `Backend` interface without changing policy.

### Checked behavior versus kernel traps

Invalid page sizes, too-small scratch/output and invalid budgets are rejected
before any compression state/output changes. Encoded-output errors may leave
partial streams and must not be consumed as complete pages. Optional debug WKdm
header validation returns an error instead of invoking `panic`. Safe underlying
WKdm/LZ4 decoders check bounded data instead of executing unbounded reads.
LZ4 decoding uses temporary storage; a failure leaves the caller's word output
unchanged, unlike the legacy decoder's partial destination writes. Invalid-data
behavior is intentionally not an undefined-behavior compatibility promise.

## Verification performed

Using the shared Rust 1.97.0/Clang tools on Debian x86_64:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-vm-compressor --no-default-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-vm-compressor --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-vm-compressor --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-vm-compressor --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-vm-compressor --check
../../with-rust cargo doc --manifest-path rust-xnu/Cargo.toml -p xnu-vm-compressor --no-deps
```

- **10 behavior tests**, including 2160 actual composed page cases across all
  three profiles and Wkdm/Lz4/Hybrid modes; explicit default-mode behavior,
  no-fallback behavior, counter wraps, size errors and boot flags.
- **4 native differential suites** compile the actual pinned dispatcher and
  its public/internal headers for three architecture/page profiles, each with
  statistics off and on. Header/platform includes are adapted; decision code
  and expressions are unmodified. A mutex serializes the C oracle globals.
- **120,000 selector operations** compare every state/statistic field, including
  narrow wraps and unusual signed/unsigned thresholds.
- **36,000 dispatcher scenarios** use deterministic codec hooks, comparing
  chosen codec, return size, population sentinel, call order/counts, untouched
  incompressible-copy flag and all counters.
- **3,600 real x86 full codec dispatches** combine the original WKdm assembly
  and original LZ4 C/assembly with the original dispatcher, then compare Rust
  bytes, sizes, codec choice, state and counters. Successful streams cross-decode
  in both directions. These are independent original algorithms, not mock
  codec answers in this suite.
- Native layout, boot flag combinations and original scratch sizes are compared
  across all six compile configurations. Original C receives only valid streams.

The `reference-tests` feature enables the dependency crates' existing original
codec oracles. Default product builds compile no reference C/assembly.

Optimized no_std archives also compile for `aarch64-unknown-none-softfloat`,
`x86_64-unknown-none`, `aarch64-apple-darwin` and `x86_64-apple-darwin` using the
bundled core/compiler_builtins source:

```sh
CARGO_HOME=/tmp/xnu09-cargo-home RUSTC_BOOTSTRAP=1 ../../with-rust cargo build \
  --release --manifest-path rust-xnu/Cargo.toml -p xnu-vm-compressor \
  --no-default-features --target aarch64-unknown-none-softfloat \
  -Z build-std=core,compiler_builtins --offline
```

The compiler's softfloat core source reports its own future-compatibility notice.
This does not turn an archive compile into a kernel link or target execution.

## Remaining full-rewrite integration work

- Wire ownership/lifetime and per-CPU scratch into the actual VM compressor,
  c_slot storage, compressor queues, paging and decompression callsites.
- Route the separate Default codec path and uniform/incompressible page storage;
  this crate does not claim the large `vm_compressor.c` file or its pager logic.
- Provide kernel lock, panic/error, sysctl and boot-parser adapters. No C ABI
  exports or mutable original global aliases are supplied by this crate.
- Original externally exposed debug controls (`vm_compressor_force_sw_wkdm`,
  `verbose`, `precompy`, `wkswhw`) have no active algorithm use in this pinned
  file and remain part of the pending sysctl/global adapter, not invented modes.
- Clock-based VMDBGSTATS timing and any missing proprietary/hardware backend
  cannot be supplied by a portable software library. Timing/hardware-only fields
  are retained but not fabricated; platform code may record them separately.
- Choose kernel scratch layout, SIMD/panic/stack policy and actual XNU build
  integration. No SDK/KDK link, kernel boot, VM stress, hardware performance,
  concurrency, ARM64e, or Miri evidence is claimed.
