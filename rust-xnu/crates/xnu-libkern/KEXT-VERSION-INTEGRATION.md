# Original OSKextVersion entries: opt-in Rust candidate

`libkern/OSKextVersion.c` keeps the original public C signatures and bodies.
The default-off `XNU_RUST_KEXT_VERSION` switch changes the implementation of
**both** `OSKextParseVersionString` and `OSKextVersionGetString` to the accepted
Rust parser/formatter. Existing native clients therefore reach Rust through
their original entry points; no parallel unused API is counted as a replacement.

The default safe crate still exports no native symbols. Enable its
`kext-version-ffi` feature only in the selected aggregate. Native source keeps
`Boolean`, including the LP64 C/C++ bool ABI; the private formatting result is
an explicit `uint8_t` 0/1, converted by the original C entry point. No public
header/object layout is changed. Nonkernel `OSKextParseVersionCFString` remains
original and unported. Gate=1 in nonkernel mode fails closed; gate=0 is unchanged.

## Preserved contracts

- The original unusual grammar is retained, not replaced by SemVer: empty
  minor/revision components, four-digit component limits, the trailing-dot
  four-digit-revision quirk, optional `fc`, stage-level limits/candidate-zero
  rejection, and early whitespace/NUL termination.
- The slice parser and raw bridge use a **single** demand-driven byte-reader
  algorithm. The native bridge does not call `strlen`, scan ignored tails,
  read ahead through a fixed-length buffer, or construct an unbounded slice.
  Null yields -1. A nonnull input is immutable/readable through the prefix the
  native grammar examines; no pointer or borrow survives the call.
- Format is suitable for the original panic-context use: no allocation, locks,
  locale, general formatting machinery or native callback. Null/short buffers
  return 0 without being touched. Valid output storage can be **uninitialized**.
  A fixed initialized 20-byte scratch reuses the safe formatter, then raw writes
  initialize the caller's entire specified buffer and copy the complete prefix.
- All output bytes are compared, not just the visible string: zeroed padding,
  untouched short buffers/canaries, and residual prefix bytes after an invalid
  stage causes the original `(invalid)` overwrite all remain identical.
- No validation/protection is disabled. Candidate headers reject non-LP64,
  arm64e/authenticated-call, monitor, SPTM and explicitly protected ABIs. These
  rejections do not affect gate-off original builds. There is one shared kernel
  panic boundary, never a per-crate allocator or panic implementation.

## Exact build contract for worker31

Local component definition: `kext-version-component.json`.

- Crate `xnu-libkern`, feature `kext-version-ffi` (not host reference features).
- Source `libkern/OSKextVersion.c`; gate `XNU_RUST_KEXT_VERSION`.
- Exports `xnu_kext_parse_version(const char *) -> int64_t` and
  `xnu_kext_format_version(int64_t, char *, uint32_t) -> uint8_t`.
- No custom native service hooks. Generic core memory/panic dependencies, if
  reachable, must come from the single audited aggregate runtime/native kernel.
- Original native entries remain the public kernel link roots. No shared build
  files were modified by this worker; native Apple activation remains unapproved.

## Reproduce from the XNU root

```
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-libkern --all-features
cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-libkern --all-features --release
cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-libkern --all-targets --all-features -- -D warnings
cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-libkern -- --check
sh rust-xnu/crates/xnu-libkern/tools/check-kext-asan.sh
python3 rust-xnu/crates/xnu-libkern/tools/check-kext-targets.py
```

Use the session's `../../with-rust` tool wrapper and, for offline build-std,
`CARGO_HOME="$PWD/../../cargo-home"` when that populated cache is available.
No network or external crates are needed by the product. Reference features
refuse cross-target builds. Tests extract the immutable source at
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`; missing pinned objects fail the build.
Public `OSKextVersion`/`Boolean`/max-length declarations are extracted from the
same pinned headers, rather than assumed from host types. Only platform includes
and public test-symbol prefixes are adapted, not the native algorithms.

The native test feature builds immutable original, actual gate-off, and actual
gate-on implementations for **both signed and unsigned C char**. Four native
suites cover 121,248 parser inputs, 41,970 formatting value/length cases, nulls,
exact-sized early-stop prefixes, uninitialized output, public widths/alignment,
and full output buffers/canaries across all six variants. Existing 12 unit and
9 C-reference suites also run with `--all-features`. Rust and native C ASan
covers the 12 unit + 4 native suites; leak detection is explicitly disabled.
No leak or Miri claim is made.

Target tooling reuses the existing aggregate generator/auditor. Bare
x86_64/AArch64-softfloat candidate relocatables include actual changed C entry
bodies, private/public C callers, selected Rust and reachable core/compiler
builtins. Audits reject extra unresolved services, FP/SIMD/x18/red-zone/unwind,
TLS and allocation runtime. C++ ABI callers compile separately. Four target
libraries/native callers are checked; Apple Mach-O results are **codegen only**.
Negative checks cover five unsupported architecture/protection selections,
plus nonkernel activation; all retain a compilable default native fallback.

## Still open

No actual Apple SDK/KDK complete translation-unit build, native aggregate kernel
link, kernelcache, hardware execution/boot, authenticated/protected target,
panic-context runtime/stack-budget/performance test, or proprietary-source
verification. Cross-codegen uses explicit platform declaration shims and does
not establish a genuine kernel ABI. The softfloat core's pre-existing future
compatibility warning remains an upstream toolchain issue. All other libkern,
libsa, san and core allocator paths remain in the worker30 ledger; no whole
runtime/subsystem or verified kernel replacement is claimed.

## Verified checkpoint results

- Debug/release `--all-features`: 25 tests pass (12 unit, 9 prior pinned-C,
  4 new native-entry suites).
- Rust plus six actual native variants under ASan: 16 tests pass; no leak check.
- Whole-workspace regression with this crate's two reference features enabled:
  261 tests pass across 120 test/doc groups.
- Clippy `-D warnings`, rustfmt, docs `-D warnings`, diff and 397-path inventory
  checks pass.
- Both bare reachable objects pass the inherited full object audit with 6 roots
  (2 native entries, 2 Rust exports, 2 ABI probes), one common panic boundary and
  **only `panic` unresolved**. Both Apple cross-codegen/C/C++ ABI checks pass;
  none is approved for native kernel linkage.
- Target input hashes and tool versions are retained in
  `verification/kext-version-targets.json`; no generated binaries are committed.

Existing `OSKext.cpp` version parsing/compatibility checks and version formatting
(including panic-summary formatting) continue to use these same public entry
names. That C++ source and its other lifecycle behavior were not changed or
claimed ported by this checkpoint.
