# xnu28 verification record

Pinned original: `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`.
Continuation base: integrated `1fe031b`. Toolchain: Rust 1.97.0
(2d8144b78, LLVM 22.1.6), bundled Clang 22. Linux host, 2026-12-19.
Use the worktree's `../../with-rust` for the shared compiler PATH.

## Passed

- `cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler --features c-reference --offline`
- Same command with `--release`.
- `cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler --all-features --offline`

Each passes 12 tests: 3 C/FFI tests and 9 focused state tests. The new serialized
wait/wake/handoff/quantum oracle runs 196,608 source transactions, comparing each
against current-disabled and current-enabled paths (589,824 total executions).
It compiles all 32 combinations of AUTO_JOIN, KPERF, wakeup backtrace, SMT and
AMP. Includes mark→wake chains, self-aliasing callout wakes, timed-wait cancel
win/loss, expiry lock-drop/reacquire and rearm, RT deadline/counter overflow,
all four scheduling modes and CPU-limit zero/nonzero handling. Final world
state, result, lock state, callback order and callback-time state are compared.
The tagged feature still deliberately skips executing the earlier clutch heap
on ordinary host ASLR pointers; the new opaque wait transaction runs normally.

- All-target/all-feature clippy with `-D warnings`.
- Rust fmt `--check`, rustdoc with `RUSTDOCFLAGS=-Dwarnings`, `git diff --check`.
- `python3 rust-xnu/crates/xnu-scheduler/tools/check_target_abi.py`: 10 passes,
  AArch64 ELF, x86_64 ELF, ARM64 Darwin, ARM64e Darwin and x86_64 Darwin,
  each tagging off/on. Pins real constants and private selector ABI as well as
  the previous runqueue/timer/heap declarations. Not full SDK translation units.
- Rust `kernel-abi` Darwin checks with rebuilt core/compiler_builtins on
  `aarch64-apple-darwin` (tagged, fixed x18) and `x86_64-apple-darwin` (untagged).

## Sanitizers

Commands use distinct local `CARGO_TARGET_DIR` directories:

```sh
RUSTC_BOOTSTRAP=1 RUSTFLAGS=-Zsanitizer=address ASAN_OPTIONS=detect_leaks=0 \
 CARGO_TARGET_DIR=$PWD/rust-xnu/target/wait-rust-asan \
 ../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler \
 --target x86_64-unknown-linux-gnu --features c-reference --tests --offline

XNU_REFERENCE_SANITIZE=1 ASAN_OPTIONS=detect_leaks=0 \
 CARGO_TARGET_DIR=$PWD/rust-xnu/target/wait-c-asan \
 ../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler \
 --features c-reference --test differential --offline

RUSTC_BOOTSTRAP=1 RUSTFLAGS=-Zsanitizer=thread XNU_REFERENCE_SANITIZE=thread \
 CARGO_HOME=$PWD/../../cargo-home CARGO_BUILD_JOBS=2 \
 CARGO_TARGET_DIR=$PWD/rust-xnu/target/wait-tsan \
 ../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-scheduler \
 --target x86_64-unknown-linux-gnu -Zbuild-std=std,panic_unwind,test \
 --features c-reference --test differential --test state --offline
```

All passed. ASan runs are separate Rust-only and C/C++ ASan+UBSan instrumentation;
TSan instruments Rust+C/C++ and rebuilt std/core. Leak detection is disabled
under ptrace. No claim that the serialized wait fixture proves real SMP races.

## Kernel objects

The existing `kernel_archive.sh` successfully builds bare AArch64 softfloat
(tagged) and bare x86_64 (untagged) static archives with no redzone, abort panic,
frame pointers and no auto-vectorization; AArch64 reserves x18 through rebuilt
core and all dependencies. `audit_archive.py` passes on both: 5 product objects,
all **21 scheduler exports**, no FP/SIMD/SVE/SME/x18 operands. It prints all
unresolved native/runtime references, including five new private native helpers.
The audit does not certify every core/compiler_builtins object or final reachable
kernel code. The bundled core's known softfloat future-compat warning remains.

## Explicitly open

Actual Apple SDK/KDK C translation units, final kernel link/duplicate panic and
core ownership, kernelcache, target execution/boot, ARM64e PAC/MTE hardware,
DEBUG/DEVELOPMENT native assertion macro configurations, invalid-input fatal
executions, stack/latency/performance bounds and proprietary consumers are not
verified. The complete policy implementations and native waitq/lock primitives
are still active and listed in `source-map.tsv`. This is a disabled candidate,
not nine proven production replacements or a completed scheduler.
