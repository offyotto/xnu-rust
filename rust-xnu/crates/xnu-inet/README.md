# XNU IP text conversion

A dependency-free, allocation-free `no_std` port of the four source files in
`libkern/net/` at upstream `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`:

- `inet_aton.c`: legacy IPv4 parsing with abbreviated forms and base-zero
  numbers. Its `strtoul(..., 0)` dependency is translated from
  `iokit/Kernel/IOStringFuncs.c`, including binary prefixes and limited whitespace.
- `inet_pton.c`: strict IPv4 and IPv6 parsing, including embedded IPv4.
- `inet_ntop.c`: IPv4/IPv6 formatting with canonical first-longest zero-run
  compression, lowercase hexadecimal, and legacy dotted IPv4-tail rules.
- `inet_ntoa.c`: IPv4 formatting and the truncating reentrant variant.

All derivative-source licenses and notices are retained in `LICENSES`.
This is one integration unit of the complete kernel rewrite, not a completed
network stack or a bootable Rust XNU.

## Interfaces

Network addresses use network-order byte arrays, never native-endian integers.
All textual inputs are bounded byte slices and stop at the first NUL if present.
`AF_INET=2` and `AF_INET6=30` are **Darwin** constants, not Linux constants.

| API | Contract |
| --- | --- |
| `inet_aton(&[u8]) -> Result<[u8;4], Error>` | Legacy IPv4, pinned LP64 unsigned-number semantics |
| `inet_pton4`, `inet_pton6` | Strict parse returning an address array |
| `inet_pton(family, text, output)` | Success length 4 or 16; all failure paths leave output unchanged |
| `inet_ntop(family, address, output)` | Zeros entire output first, then requires full text plus NUL to fit; returns text byte count |
| `inet_ntoa([u8;4]) -> Ipv4Text` | Owned 16-byte storage rather than a shared global buffer; byte/str/NUL views |
| `inet_ntoa_r([u8;4], output) -> Formatted` | snprintf-style truncation, NUL when nonempty, actual and required lengths excluding NUL |

The crate forbids unsafe code. C and a platform compiler are only required for
opt-in `reference-tests`; no network operations occur in implementation or tests.

## Important compatibility choices

- `inet_aton` is deliberately *not* the strict parser. It accepts a one-word
  address, shortened dotted forms, hex/octal/binary, plus/minus signs and the
  pinned helper's narrow whitespace set. Trailing accepted whitespace ends
  parsing even if other text follows. These are preserved compatibility rules,
  not recommended policy for validating user-entered remote endpoints.
- Its numeric behavior explicitly follows 64-bit XNU: unsigned-long saturation
  is rejected, but accepted components cast to 32 bits before range checks.
  This does not claim compatibility with a historical 32-bit XNU configuration.
- `inet_pton` output is unchanged on malformed input or unsupported families.
- `inet_ntop` zeroes the whole destination even on failure. It never truncates.
- IPv6 compression uses the first longest zero run and never abbreviates a
  single zero. Pinned IPv4-tail formatting is retained instead of using Rust's
  standard-library IPv6 formatter as an assumption of parity.
- `inet_ntoa_r` does truncate; unwritten destination tail remains unchanged.
- The non-reentrant `inet_ntoa` global-buffer lifetime is intentionally replaced
  by owned fixed-size storage. Text remains identical, and concurrent callers
  cannot overwrite an earlier result.

## Tested and unverified

Passing native Debian x86_64 tests use rustc/cargo 1.97.0 and GCC 14.2:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-inet
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-inet --features reference-tests
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-inet --features reference-tests --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-inet --all-targets --features reference-tests -- -D warnings
```

Nine unit tests include 50,000 seeded in-memory roundtrips. Five differential
suites compile the actual four upstream files plus the original IOKit number
conversion file through host-only header/string-format shims. They compare
all octet values, every IPv6 zero-run presence mask and capacities 0..48,
100,000 address roundtrips with C/Rust interoperability, 100,000 generated
parser inputs, and 70,000 base-zero number forms. Full output and untouched
sentinels are compared; tests make no external network requests.

Cross-target Rust compile checks use the shipped core source with
`RUSTC_BOOTSTRAP=1`, writable `CARGO_HOME`, and `-Z build-std=core` for both
`aarch64-unknown-none` and `x86_64-unknown-none`. They are not kernel links or boots.

Remaining integration: C ABI adapters and symbol exports, mapping `Error` to
existing callers' status conventions, native `in_addr` representation adapters,
caller migration, XNU build/link configuration, kernel stack/panic policy,
Apple SDK/KDK build and boot, and testing on actual network-stack consumers.
The caller-owned form of `inet_ntoa` requires migration rather than silently
introducing a new shared mutable global. No 32-bit, kernel performance, or
real-kernel interoperability claims are made.
