# E: non-test unsafe and explicit panic-site audit

Before revision: `681ecdb1a52b5e9dd364fac897e257c7237c84f2`.
Original C/C++: `upstream-baseline` at
`f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.

## Scope and counting rules

Count production Rust `src` files, including kernel/static wrappers and shared
`kernel/runtime.rs`, across the union of non-test feature branches. Exclude
`cfg(test)` / `cfg(all(test, ...))` items, standalone `tests.rs`, tests,
doc examples, examples and host-only C-oracle build/generation code. The existing
build-script panic sites execute only behind explicit oracle/reference-test
features. The new production build-config helper has no unsafe/panic site.

A source `unsafe { ... }` counts once, not once per macro expansion. `unsafe fn`,
`unsafe impl`, `unsafe extern` and `#[unsafe(...)]` are not blocks. Explicit panic
sites mean `assert!`, `assert_eq!`, `assert_ne!`, their debug variants,
`.unwrap()`, `.expect()`, `panic!`, `unreachable!`, `todo!`, and `unimplemented!`.
The last three occur zero times in production. Compile-time ABI/type assertions
are counted separately from runtime sites. Const functions can run at runtime
and are **not** classified as compile-time-only.

This is not a count of all possible panics. Implicit bounds/overflow checks,
standard-library precondition panics, non-Rust native fatal callbacks, allocator
failure behavior and macro monomorphization are not expanded. The lexical audit
is regression-tested but is not a full Rust AST/borrow/lifetime proof. Feature
union counts do not claim every site survives optimization or linking.

## Outcome

- Unsafe blocks: **458 -> 458**. Missing adjacent `// SAFETY:` comments:
  **345 -> 0**. Comments identify memory/locking/ownership invariants and the
  responsible unsafe caller, private constructor, native callback or local
  bound check. These remain caller contracts, not native hardware proofs.
- Explicit sites: **173 -> 160**, including **58** compile-time-only assertions
  unchanged. Runtime source sites: **115 -> 102** with MACH_ASSERT=1 and **64**
  with MACH_ASSERT=0. The latter counts include one independent `debug_assert!`;
  release profiles have 101 / 63 respectively, before optimization.
- Classification before: **38 a-assert, 25 a-panic, 0 b, 110 c**. All 38
  translated runtime C assertions now follow `cfg(xnu_mach_assert)`. Explicit
  C panic paths stay unconditional. No listed Rust panic replaces a recoverable
  original-C error; the 110 new sites are individually justified or removed.
- **13** class-c sites were removed. Some were proven-impossible conversion
  checks; this source count reduction is not a claim that 13 reachable crashes
  were repaired. Existing implicit slice/copy bounds checks remain.

`E-counts.md` is the per-crate table. `E-panic-ledger.md` gives a disposition for
all 173 original sites; JSON files retain machine-readable source locations.

## MACH_ASSERT configuration

For standalone Cargo, set `MACH_ASSERT=0` or `MACH_ASSERT=1`; unset means 0.
Other values fail the build. The shared build helper configures xnu-ipc,
xnu-priority-queue and xnu-refcnt, independently of Cargo debug/release.
For the audited candidate use `make rust-candidate MACH_ASSERT=0/1` or
`aggregate.py build --mach-assert 0/1`. The generated C configuration rejects
a C/Rust setting mismatch. Assertion-only IPC callbacks are required in the
linked object only at 1. This covers compile-time policy, **not** XNU's
runtime mach_assert static-key toggle or kext assertion policy.

## Checks

From the repository root:

```sh
python3 rust-xnu/tools/audit_unsafe_panics.py --check
python3 rust-xnu/tools/test_audit_unsafe_panics.py
../../with-rust make rust-candidate-test
MACH_ASSERT=0 ../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml --workspace --all-features --offline
MACH_ASSERT=1 ../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml --workspace --all-features --offline
```

Default workspace: 258 passing tests; all-feature setting 0: 428 passing tests;
setting 1: 427 before adding the extra policy test, followed by all 25 refcnt
unit/behavior/C-differential tests at each setting. Release refcnt tests: 20
passing at each setting. Clippy all-targets/all-features with `-D warnings`,
Rustfmt, and whitespace checks pass. Audit lexer: 5 tests; aggregate contract:
13 tests including mismatch rejection. x86_64 candidate objects at both settings
pass their existing relocatable-link/runtime audit: 121 exported ABI symbols,
one shared Rust panic handler, 176 required native hooks at 0 versus 178 at 1.

## Remaining external obligations

No Apple SDK/KDK full native build, kernel link, boot, hardware execution,
PAC/PPL/SPTM proof or weak-memory proof was performed. Intrusive data structures
still require live pinned serialized nodes and valid adapters; comments are not
runtime pointer validators. The LZ4/WKdm slice-based FFI adapters require
initialized output/scratch memory, a stronger precondition than arbitrary native
C writable buffers. That requirement is now explicit, but native activation
still needs an initialization proof or a raw/MaybeUninit adapter. Existing
caller/protection gates remain closed. The logmem bridge intentionally retains
a new fail-closed geometry restriction even when native assertions are disabled.
