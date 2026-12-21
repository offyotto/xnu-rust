# Reviewed B → D → E integration report

## Outcome

Merged exactly the reviewed B, D and E heads, in that order, with explicit merge commits. **The merge is complete, but verification is not all green and native activation is not approved.** No conflicts occurred, so no manual source edits or conflict resolutions were made. No change was made to `rust-integration`; nothing was pushed, deployed, activated or booted. No work from Worker C was added.

- Branch: `merge-reviewed-bde`
- Common starting commit: `681ecdb1a52b5e9dd364fac897e257c7237c84f2`
- Merged commit: `ce1d06095efb98beacbc64f79ac21a58a870e890`
- Export prerequisite/base: `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`
- Platform: Linux x86_64; supplied Rust 1.97.0 / Clang and LLVM tools 22.1.8. No Apple SDK/KDK or native Apple execution environment.

### Auditable merge order

| Step | Exact incoming head | Resulting explicit merge commit |
|---|---|---|
| B, including revised follow-up | `a6406b98cd0a4761d686383dec449aa115eff098` | `cd73076b9aa09470a10f05a1ff4c9178e58ad85f` |
| D | `467a0232ad954b5e5b055829b329931a97e3e9a3` | `1ed8c43bd61c0a3c7f42d815bfd260e6f7d1b140` |
| E, last | `cb6f11373aad451aa55cc3fd37a456b4e8e4704f` | `ce1d06095efb98beacbc64f79ac21a58a870e890` |

Each incoming head is the second parent of its merge. All share the exact stated common baseline. Independent `git show --remerge-diff` checks found no manual differences. See `read-only-review/guard-and-merge-checks.log` and the three merge logs.

## Required checks and result

| Check | Exit | Result |
|---|---:|---|
| `cargo test --workspace` (explicit workspace manifest) | 0 | 259 tests passed, 0 failed, including doctests |
| `make rust-candidate-test` | 2 | 13 aggregate tests passed; 13 of 14 pointer-authentication tests passed; saved/live inventory equality failed |
| IPC private bridge ABI | 0 | Six C declaration targets checked, including arm64e; not native SDK interoperability proof |
| Scheduler ABI | 0 | Five C declaration targets × tagged 0/1; not a full native build |
| B `make rust-ptrauth-check` | 2 | BLOCKED on 170 unresolved callback declarations/stored aliases; Python check exit 1 |
| B `make rust-arm64e-check` | 2 | BLOCKED; driver exit 1, Cargo exit 101; eight guarded crates, no aggregate staticlib |

Additional host tests passed at both MACH_ASSERT settings: 429 tests at 0, 429 at 1, both exit 0. ELF aggregate checks passed for x86_64 at MACH_ASSERT 0 and 1 and AArch64 softfloat at 0, all exit 0. These are isolated candidate object/link audits, **not Apple kernel links or boot tests**.

The expanded ABI/codegen matrix ran 40 individual script invocations: 32 exited 0; 8 were blocked/nonzero. Each target was invoked separately so a rejected Apple target did not suppress other checks. Exact exits and tails are below. Declaration-only arm64e checks do not override the native callback gates.

## Default build, fallbacks and fail-closed behavior

Every native C/C++ implementation, header, fallback branch and native protection/build configuration is byte-identical to the common baseline. The only changed tracked path outside `rust-xnu/` is the root Makefile, and its only change adds `rust-ptrauth-check` and `rust-arm64e-check` to the list of explicitly requested diagnostics. The normal default branch remains the original Apple build path.

`makedefs/MakeInc.rust` is unchanged, blob `90846b011c8e2d86abedee7c3e11079717d09cab`. Actual root Make dry-runs with `XNU_RUST_ENABLE=1`, invalid nonzero `bogus`, or `XNU_RUST_COMPONENTS=all` each stopped there with exit 2. Mixed native/candidate goals stopped with exit 2. An isolated include check accepted unset and 0 with exit 0. These negative activation checks demonstrate retained guards; they are **not successful kernel builds**.

The ordinary `make -n` entry point was also attempted and exited 2 because Linux lacks `/usr/bin/xcrun`, `sw_vers`, and the Apple `hw.memsize` setup. The default source/configuration is unchanged, but its actual Apple build result cannot be certified here. The separate `make rust-kernel RUST_TARGET=arm64e-apple-xnu` and candidate gate each exited 2 without activation.

## Per-crate source counts

The same Worker E audit implementation was run against the clean common baseline before merging and against the merged sources. Production `src` plus shared runtime are counted across the union of non-test feature branches; test items/files, examples, and host-only oracle build helpers are excluded. `unsafe {...}` counts once per lexical source block; unsafe functions/impls/attributes are not blocks. Explicit panic sites include assertions, debug assertions, unwrap/expect, panic/unreachable/todo/unimplemented. This is not a count of implicit bounds/overflow panics or macro-expansion/optimized-code sites.

| Crate | Unsafe before | Unsafe after | Explicit panic sites before | After | Missing SAFETY before | After |
|---|---:|---:|---:|---:|---:|---:|
| (shared runtime) | 1 | 1 | 0 | 0 | 1 | 0 |
| xnu-arm64-platform | 10 | 10 | 0 | 0 | 10 | 0 |
| xnu-bitmap | 0 | 0 | 0 | 0 | 0 | 0 |
| xnu-blist | 0 | 0 | 1 | 0 | 0 | 0 |
| xnu-bootargs | 15 | 15 | 5 | 5 | 14 | 0 |
| xnu-bsd-abi | 26 | 26 | 2 | 2 | 20 | 0 |
| xnu-bsd-lifecycle | 10 | 10 | 0 | 0 | 9 | 0 |
| xnu-bsd-queue | 72 | 72 | 0 | 0 | 72 | 0 |
| xnu-hash | 0 | 0 | 0 | 0 | 0 | 0 |
| xnu-inet | 0 | 0 | 3 | 1 | 0 | 0 |
| xnu-iokit-memory | 11 | 11 | 4 | 4 | 10 | 0 |
| xnu-iokit-runtime | 5 | 5 | 2 | 2 | 2 | 0 |
| xnu-ipc | 49 | 49 | 40 | 40 | 49 | 0 |
| xnu-ipc-hash | 0 | 0 | 1 | 0 | 0 | 0 |
| xnu-libkern | 36 | 36 | 2 | 0 | 31 | 0 |
| xnu-logmem | 0 | 0 | 6 | 5 | 0 | 0 |
| xnu-logmem-abi | 3 | 3 | 4 | 4 | 0 | 0 |
| xnu-lz4 | 18 | 18 | 1 | 0 | 0 | 0 |
| xnu-mpsc | 22 | 22 | 7 | 7 | 0 | 0 |
| xnu-mpsc-ring | 0 | 0 | 1 | 1 | 0 | 0 |
| xnu-net-buffer | 1 | 1 | 0 | 0 | 0 | 0 |
| xnu-priority-queue | 29 | 29 | 10 | 10 | 29 | 0 |
| xnu-refcnt | 0 | 0 | 36 | 36 | 0 | 0 |
| xnu-scheduler | 51 | 51 | 9 | 9 | 51 | 0 |
| xnu-sort | 7 | 7 | 0 | 0 | 0 | 0 |
| xnu-tree | 38 | 38 | 0 | 0 | 38 | 0 |
| xnu-utfconv | 0 | 0 | 1 | 1 | 0 | 0 |
| xnu-vfs-vnode | 14 | 14 | 5 | 5 | 4 | 0 |
| xnu-vm-compressor | 0 | 0 | 4 | 0 | 0 | 0 |
| xnu-vm-map-store | 22 | 22 | 18 | 18 | 2 | 0 |
| xnu-vm-pager | 14 | 14 | 10 | 10 | 3 | 0 |
| xnu-wkdm | 4 | 4 | 1 | 0 | 0 | 0 |
| **Total** | **458** | **458** | **173** | **160** | **345** | **0** |

Of the 160 final explicit sites, 58 are compile-time assertions; runtime source sites are 102 with MACH_ASSERT=1 and 64 with MACH_ASSERT=0 (including one independent debug assertion). Source counts are not proof of runtime safety. The final classification/SAFETY audit passed, exit 0, and its five lexer regression tests passed. Complete source ledgers are in `evidence/counts-before.json` and `evidence/counts-after.json`.

## Every obstacle observed

1. **Integration test failure, not fixed:** `make rust-candidate-test` exits 2 at `test_saved_inventory_matches_live_sources`. B's committed saved inventory is stale after E's reviewed edits: 28 callback line locations and 50 Rust file hashes changed. The 170 callback records are identical when line numbers are excluded; every live callback is still guarded, and the native census/protected-token results are unchanged. This explains the mismatch, but does not turn the failed test into a pass. Evidence was not regenerated because no conflict required it and source/evidence fixes beyond conflict resolution were forbidden.
2. **Pointer-authentication work remains blocked:** B's standalone check exits 2 on all 170 direct/unresolved declarations. No C shims were added, hook names changed, guards removed, or native certification asserted.
3. **arm64e build remains blocked:** Cargo exits 101 on `xnu-bootargs`, `xnu-bsd-abi`, `xnu-bsd-lifecycle`, `xnu-iokit-memory`, `xnu-iokit-runtime`, `xnu-vfs-vnode`, `xnu-vm-map-store`, and `xnu-vm-pager`. The diagnostic attempt emitted 15 rlibs plus an integer witness, not an aggregate staticlib. Its conservative machine-code audit observed 73,183 instructions and 1,194 LR-saving symbol blocks: no missing prior PACIBSP, but 398 strict return-policy findings, including 357 blocks without literal RETAB. Zero other machine-code defects were reported by that checker. These are checker results, not a control-flow/ABI proof and not native approval. Existing compiler-runtime float-ABI/provider obligations remain open.
4. **Additional ABI checks blocked:** the following script exits are recorded exactly; guarded Apple AArch64 paths were not patched to pass:
   - `abi-xnu-bsd-abi-aarch64-apple-darwin`: exit 1; see `logs/abi-xnu-bsd-abi-aarch64-apple-darwin.log`.
   - `abi-xnu-bsd-lifecycle-aarch64-apple-darwin`: exit 1; see `logs/abi-xnu-bsd-lifecycle-aarch64-apple-darwin.log`.
   - `abi-xnu-iokit-memory-aarch64-apple-darwin`: exit 101; see `logs/abi-xnu-iokit-memory-aarch64-apple-darwin.log`.
   - `abi-xnu-vfs-vnode-aarch64-apple-darwin`: exit 1; see `logs/abi-xnu-vfs-vnode-aarch64-apple-darwin.log`.
   - `abi-xnu-vm-map-store-aarch64-apple-darwin`: exit 101; see `logs/abi-xnu-vm-map-store-aarch64-apple-darwin.log`.
   - `abi-xnu-bootargs-aarch64-apple-darwin`: exit 1; see `logs/abi-xnu-bootargs-aarch64-apple-darwin.log`.
   - `abi-xnu-logmem-abi-aarch64-apple-darwin`: exit 1; see `logs/abi-xnu-logmem-abi-aarch64-apple-darwin.log`.
   - `abi-xnu-libkern-aarch64-apple-darwin`: exit 1; see `logs/abi-xnu-libkern-aarch64-apple-darwin.log`.
5. **Formatting check nonzero:** `cargo fmt --all --check` exits 1 on inherited single-line B compile-error guards in five files. No formatter or source rewrite was applied:
   - `rust-xnu/crates/xnu-bootargs/src/ffi.rs`
   - `rust-xnu/crates/xnu-bsd-abi/src/lib.rs`
   - `rust-xnu/crates/xnu-vfs-vnode/src/ffi.rs`
   - `rust-xnu/crates/xnu-vm-map-store/src/ffi.rs`
   - `rust-xnu/crates/xnu-vm-pager/src/ffi.rs`
6. **Inherited raw-evidence whitespace:** full `git diff --check` exits 2 on six existing B log entries. Excluding those raw evidence directories it exits 0. The exact paths/lines are `arm64e-softfloat/elf-candidate-gate.log:1`, `arm64e/build.log:10`, `arm64e/elf-arm64.log:1`, `arm64e/elf-x86.log:1`, `arm64e/target-spec-error.log:5`, and `arm64e/workspace-tests.log:1236`, all under `rust-xnu/kernel/verification/`. Reviewed historical logs were preserved.
7. **Apple environment absent:** ordinary default Make dry-run exits 2; no SDK/KDK ABI, native linker placement, PAC/PPL/SPTM, hardware, boot, or weak-memory proof is available on this Linux runner. The intentional native and arm64e candidate rejection commands also exit 2, not pass.
8. **Resolved tool discovery:** initial preflight exited 1 only when `command -v clang` ran without the supplied wrapper; all branch/base assertions had passed. Re-running through `../../with-rust` found the existing Clang/LLVM toolchain and exited 0. No toolchain or source changes were required.
9. **Nonfatal existing compiler warnings:** AArch64 bare-target builds report `core` future incompatibility; some protected-target Clang probes warn about an unknown platform/soft float ABI. Logs retain these warnings. They were not treated as Apple ABI validation or fixed.
10. **Resolved report preparation issue:** an initial report-helper construction had a quoting SyntaxError before writing a file; only the report-generation helper was corrected. Source, index and refs were unaffected. Disk pressure was managed by discarding only regenerable host-test build cache after its logs/counts were retained; no out-of-space failure occurred.

No merge conflicts, dropped sides, permission failures, push, deployment, activation, or Worker C changes occurred. Generated Cargo lockfiles are not part of the merged source; final cleanup/status is recorded separately. Large test/build caches are excluded from the export.

## Exact commands and output tails

The following are actual captured command tails, not reconstructed success messages. Full stdout/stderr, exit and elapsed time are in the corresponding `logs/` file. User-facing copies shorten private runner path prefixes and redact its hostname; command structure and other output remain unchanged. Original local logs remain intact. The Git bundle/patch are byte-exact and not sanitized.

### cargo-workspace: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/review/merge-reviewed-bde/../../cargo-home ../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml --workspace
```

```text

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

   Doc-tests xnu_wkdm

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


EXIT=0
ELAPSED_SECONDS=28.875
```

### candidate-test: exit 2

```sh
../../with-rust make rust-candidate-test
```

```text
test_multiline_fields_aliases_and_stored_copies (__main__.PtrauthBoundary.test_multiline_fields_aliases_and_stored_copies) ... ok
test_named_c_shim_only_is_not_a_callback_load (__main__.PtrauthBoundary.test_named_c_shim_only_is_not_a_callback_load) ... ok
test_new_unreviewed_callback_fails_guard (__main__.PtrauthBoundary.test_new_unreviewed_callback_fails_guard) ... ok
test_real_rustc_guard_rejects_apple_aarch64_even_without_callback (__main__.PtrauthBoundary.test_real_rustc_guard_rejects_apple_aarch64_even_without_callback) ... ok
test_saved_inventory_matches_live_sources (__main__.PtrauthBoundary.test_saved_inventory_matches_live_sources) ... FAIL
test_target_constraints_are_not_silently_relaxed (__main__.PtrauthBoundary.test_target_constraints_are_not_silently_relaxed) ... ok

======================================================================
FAIL: test_saved_inventory_matches_live_sources (__main__.PtrauthBoundary.test_saved_inventory_matches_live_sources)
----------------------------------------------------------------------
Traceback (most recent call last):
  File "<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/tools/test_ptrauth_guard.py", line 65, in test_saved_inventory_matches_live_sources
    self.assertEqual(json.loads(saved.read_text()), self.report)
AssertionError: {'sch[823 chars]e': 153, 'owner': '<type alias>', 'name': 'All[75704 chars]er']} != {'sch[823 chars]e': 177, 'owner': '<type alias>', 'name': 'All[75704 chars]er']}
Diff is 149226 characters long. Set self.maxDiff to None to see it.

----------------------------------------------------------------------
Ran 14 tests in 2.481s

FAILED (failures=1)
make: *** [<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/Makefile:27: rust-candidate-test] Error 1

EXIT=2
ELAPSED_SECONDS=6.841
```

### abi-ipc-right: exit 0

```sh
../../with-rust sh rust-xnu/crates/xnu-ipc/tests/check-right-abi.sh
```

```text
CWD=<workspace>/astra-xnu/review/merge-reviewed-bde
START=2026-12-19T11:29:24.824441+00:00

private bridge declaration ABI: aarch64-none-elf passed
private bridge declaration ABI: x86_64-none-elf passed
private bridge declaration ABI: arm64-apple-darwin passed
private bridge declaration ABI: arm64e-apple-darwin passed
private bridge declaration ABI: x86_64-apple-darwin passed
private bridge declaration ABI: i686-unknown-linux-gnu passed

EXIT=0
ELAPSED_SECONDS=0.071
```

### abi-scheduler: exit 0

```sh
../../with-rust python3 rust-xnu/crates/xnu-scheduler/tools/check_target_abi.py
```

```text
PASS C declaration/layout gate aarch64-none-elf tagged=1
PASS C declaration/layout gate x86_64-none-elf tagged=0
PASS C declaration/layout gate x86_64-none-elf tagged=1
PASS C declaration/layout gate arm64-apple-darwin tagged=0
PASS C declaration/layout gate arm64-apple-darwin tagged=1
PASS C declaration/layout gate arm64e-apple-darwin tagged=0
PASS C declaration/layout gate arm64e-apple-darwin tagged=1
PASS C declaration/layout gate x86_64-apple-darwin tagged=0
PASS C declaration/layout gate x86_64-apple-darwin tagged=1

EXIT=0
ELAPSED_SECONDS=0.213
```

### ptrauth-check: exit 2

```sh
../../with-rust make rust-ptrauth-check
```

```text
rust-xnu/crates/xnu-vm-pager/src/ffi.rs:12: Hooks.occupied: blocked-needs-C-call-shim
rust-xnu/crates/xnu-vm-pager/src/ffi.rs:13: Hooks.compressed: blocked-needs-C-call-shim
rust-xnu/crates/xnu-vm-pager/src/ffi.rs:14: Hooks.read: blocked-needs-C-call-shim
rust-xnu/crates/xnu-vm-pager/src/ffi.rs:15: Hooks.write: blocked-needs-C-call-shim
rust-xnu/crates/xnu-vm-pager/src/ffi.rs:16: Hooks.free: blocked-needs-C-call-shim
rust-xnu/crates/xnu-vm-pager/src/ffi.rs:17: Hooks.triage: blocked-needs-C-call-shim
rust-xnu/crates/xnu-vm-pager/src/ffi.rs:18: Hooks.assert_dont_block: blocked-needs-C-call-shim
ptrauth-guard: 170 direct/unresolved PAC boundary declarations; C-owned call/access shims required
make: *** [<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/Makefile:32: rust-ptrauth-check] Error 1

EXIT=2
ELAPSED_SECONDS=2.371
```

### arm64e-check: exit 2

```sh
env CARGO_HOME=<workspace>/astra-xnu/review/merge-reviewed-bde/../../cargo-home ../../with-rust make rust-arm64e-check
```

```text
+ llvm-readobj --file-headers --sections <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/arm64e-probe/run-eszoawu_/cargo/arm64e-apple-xnu/release/deps/libxnu_utfconv-2e162b66c427a1a9.rlib
+ llvm-objdump --disassemble --disassemble-zeroes --no-show-raw-insn --mcpu=apple-m1 --mattr=+pauth <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/arm64e-probe/run-eszoawu_/cargo/arm64e-apple-xnu/release/deps/libxnu_utfconv-2e162b66c427a1a9.rlib
DISASSEMBLY libxnu_utfconv-2e162b66c427a1a9.rlib: 1955 instructions; 15 LR-saving symbol blocks; 0 FP/SIMD/x18 hits; 3 strict LR policy violations; 0 other defects
+ llvm-readobj --file-headers --sections <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/arm64e-probe/run-eszoawu_/integer-witness.o
+ llvm-objdump --disassemble --disassemble-zeroes --no-show-raw-insn --mcpu=apple-m1 --mattr=+pauth <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/arm64e-probe/run-eszoawu_/integer-witness.o
DISASSEMBLY integer-witness.o: 13 instructions; 2 LR-saving symbol blocks; 0 FP/SIMD/x18 hits; 0 strict LR policy violations; 0 other defects
Evidence: <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/arm64e-probe/run-eszoawu_
BLOCKED: cargo exit 101; staticlib exists: False; no native link/boot performed
make: *** [<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/Makefile:35: rust-arm64e-check] Error 1

EXIT=2
ELAPSED_SECONDS=19.779
```

### Expanded ABI matrix

| Invocation | Exit | Meaning |
|---|---:|---|
| `abi-ipc-right` | 0 | Candidate/declaration check completed; not native approval |
| `abi-scheduler` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-bsd-abi-x86_64-unknown-none` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-bsd-abi-aarch64-unknown-none-softfloat` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-bsd-abi-x86_64-apple-darwin` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-arm64-platform-aarch64-unknown-none-softfloat` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-bsd-abi-aarch64-apple-darwin` | 1 | BLOCKED/failed; not a pass |
| `abi-xnu-arm64-platform-aarch64-apple-darwin` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-bsd-lifecycle-x86_64-unknown-none` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-iokit-memory-x86_64-unknown-none` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-bsd-lifecycle-aarch64-unknown-none-softfloat` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-iokit-memory-aarch64-unknown-none-softfloat` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-bsd-lifecycle-x86_64-apple-darwin` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-iokit-memory-x86_64-apple-darwin` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-bsd-lifecycle-aarch64-apple-darwin` | 1 | BLOCKED/failed; not a pass |
| `abi-xnu-iokit-memory-aarch64-apple-darwin` | 101 | BLOCKED/failed; not a pass |
| `abi-xnu-vfs-vnode-x86_64-unknown-none` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-vm-map-store-x86_64-unknown-none` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-vfs-vnode-aarch64-unknown-none-softfloat` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-vm-map-store-aarch64-unknown-none-softfloat` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-vfs-vnode-x86_64-apple-darwin` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-vm-map-store-x86_64-apple-darwin` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-vfs-vnode-aarch64-apple-darwin` | 1 | BLOCKED/failed; not a pass |
| `abi-xnu-vm-map-store-aarch64-apple-darwin` | 101 | BLOCKED/failed; not a pass |
| `abi-xnu-bootargs-x86_64-unknown-none` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-net-buffer-x86_64-unknown-none` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-bootargs-aarch64-unknown-none-softfloat` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-net-buffer-aarch64-unknown-none-softfloat` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-bootargs-x86_64-apple-darwin` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-net-buffer-x86_64-apple-darwin` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-bootargs-aarch64-apple-darwin` | 1 | BLOCKED/failed; not a pass |
| `abi-xnu-net-buffer-aarch64-apple-darwin` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-logmem-abi-x86_64-unknown-none` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-logmem-abi-aarch64-unknown-none-softfloat` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-logmem-abi-x86_64-apple-darwin` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-logmem-abi-aarch64-apple-darwin` | 1 | BLOCKED/failed; not a pass |
| `abi-xnu-libkern-x86_64-unknown-none` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-libkern-aarch64-unknown-none-softfloat` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-libkern-x86_64-apple-darwin` | 0 | Candidate/declaration check completed; not native approval |
| `abi-xnu-libkern-aarch64-apple-darwin` | 1 | BLOCKED/failed; not a pass |

### Remaining command tails

#### audit-ledger: exit 0

```sh
python3 rust-xnu/tools/audit_unsafe_panics.py --check
```

```text
| xnu-utfconv | 0 | 0 | 1 |
| xnu-vfs-vnode | 14 | 0 | 5 |
| xnu-vm-compressor | 0 | 0 | 0 |
| xnu-vm-map-store | 22 | 0 | 18 |
| xnu-vm-pager | 14 | 0 | 10 |
| xnu-wkdm | 4 | 0 | 0 |
| **Total** | **458** | **0** | **160** |

EXIT=0
ELAPSED_SECONDS=0.200
```

#### audit-tests: exit 0

```sh
python3 rust-xnu/tools/test_audit_unsafe_panics.py
```

```text
START=2026-12-19T11:29:25.702203+00:00

.....
----------------------------------------------------------------------
Ran 5 tests in 0.001s

OK

EXIT=0
ELAPSED_SECONDS=0.051
```

#### candidate-x86-assert0: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/review/merge-reviewed-bde/../../cargo-home ../../with-rust make rust-candidate MACH_ASSERT=0 RUST_OUTPUT=rust-xnu/target/reviewed-merge-x86-assert0
```

```text
  "archive_sha256": "e324b7a70480530fccc3911847143c31c29f450d774e59c07b15575e3170375f",
  "link_input_archive_sha256": "96d6060cf3ce6e5594f14944892feee892d3d2bf42dd53b2d33f06c6757a09d9",
  "excluded_compiler_builtins_members": [
    "compiler_builtins-5ed3e2d2095ec6ac.compiler_builtins.29872e6d14c8a30e-cgu.0.rcgu.o"
  ]
}
PASS: selected aggregate and all reachable Rust runtime code audited; not an Apple kernel link/boot

EXIT=0
ELAPSED_SECONDS=19.398
```

#### candidate-x86-assert1: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/review/merge-reviewed-bde/../../cargo-home ../../with-rust make rust-candidate MACH_ASSERT=1 RUST_OUTPUT=rust-xnu/target/reviewed-merge-x86-assert1
```

```text
  "archive_sha256": "b0f56345dc6aa0af21f0b3e4a414ea787718a1fa3fe2bdcad0521b9914646efe",
  "link_input_archive_sha256": "da0aa6e09351e34221a8f71cb47b4cf86fd1c27e16b0f11c0a6770d86babffde",
  "excluded_compiler_builtins_members": [
    "compiler_builtins-5ed3e2d2095ec6ac.compiler_builtins.29872e6d14c8a30e-cgu.0.rcgu.o"
  ]
}
PASS: selected aggregate and all reachable Rust runtime code audited; not an Apple kernel link/boot

EXIT=0
ELAPSED_SECONDS=17.051
```

#### abi-xnu-bsd-abi-x86_64-unknown-none: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-bsd-abi/tools/check-targets.py --target x86_64-unknown-none --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none
```

```text
+ clang --target=x86_64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -mno-red-zone -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/inet_aton_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/libkern/net -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/x86_64-unknown-none-inet_aton.o
+ clang --target=x86_64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -mno-red-zone -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/inet_ntoa_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/libkern/net -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/x86_64-unknown-none-inet_ntoa.o
+ clang --target=x86_64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -mno-red-zone -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/inet_pton_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/libkern/net -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/x86_64-unknown-none-inet_pton.o
+ clang --target=x86_64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -mno-red-zone -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/inet_ntop_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/libkern/net -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/x86_64-unknown-none-inet_ntop.o
+ ld.lld -r <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/x86_64-unknown-none-vfs_utfconv.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/x86_64-unknown-none-inet_aton.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/x86_64-unknown-none-inet_ntoa.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/x86_64-unknown-none-inet_pton.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/x86_64-unknown-none-inet_ntop.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/cargo/x86_64-unknown-none/release/libxnu_bsd_kernel.a -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-unknown-none/x86_64-unknown-none-candidate-relocatable.o
Relocatable candidate link; remaining external services: ['bsd_harness_allocate', 'bsd_harness_deallocate', 'panic']
x86_64-unknown-none archive exports and actual C-to-Rust references verified; not kernel-linked

EXIT=0
ELAPSED_SECONDS=14.791
```

#### candidate-arm64-assert0: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/review/merge-reviewed-bde/../../cargo-home ../../with-rust make rust-candidate RUST_TARGET=aarch64-unknown-none-softfloat MACH_ASSERT=0 RUST_OUTPUT=rust-xnu/target/reviewed-merge-arm64-assert0
```

```text
  "archive_sha256": "49db62cb303a4184a33f0ad8b215df311118ab007a478ad6f2156ff3811fda49",
  "link_input_archive_sha256": "ebc4878b62b18dbc8372233ec390cd9e42aec0aedd78d8391bb3d4657431672b",
  "excluded_compiler_builtins_members": [
    "compiler_builtins-f28051d7dcdc2eba.compiler_builtins.c6fbe21cede6a39d-cgu.0.rcgu.o"
  ]
}
PASS: selected aggregate and all reachable Rust runtime code audited; not an Apple kernel link/boot

EXIT=0
ELAPSED_SECONDS=17.052
```

#### native-arm64e-gate: exit 2

```sh
../../with-rust make rust-kernel RUST_TARGET=arm64e-apple-xnu
```

```text
$ ../../with-rust make rust-kernel RUST_TARGET=arm64e-apple-xnu
CWD=<workspace>/astra-xnu/review/merge-reviewed-bde
START=2026-12-19T11:30:36.843157+00:00

python3 <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/tools/aggregate.py native --target "arm64e-apple-xnu"
aggregate: Native kernel activation rejected: no target has SDK/KDK ABI, PAC/PPL/SPTM, linker placement, hardware and boot validation. Keep original implementations; do not disable protections.
make: *** [<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/Makefile:38: rust-kernel] Error 1

EXIT=2
ELAPSED_SECONDS=0.053
```

#### candidate-arm64e-gate: exit 2

```sh
../../with-rust make rust-candidate RUST_TARGET=arm64e-apple-xnu
```

```text
$ ../../with-rust make rust-candidate RUST_TARGET=arm64e-apple-xnu
CWD=<workspace>/astra-xnu/review/merge-reviewed-bde
START=2026-12-19T11:30:36.924767+00:00

python3 <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/tools/aggregate.py build --target "arm64e-apple-xnu" --components "all" --out "<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/aggregate-arm64e-apple-xnu" --mach-assert "0" 
aggregate: No approved candidate ABI for arm64e-apple-xnu; native Apple/arm64e/security targets remain closed
make: *** [<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/Makefile:23: rust-candidate] Error 1

EXIT=2
ELAPSED_SECONDS=0.059
```

#### default-dry-run: exit 2

```sh
../../with-rust make -n
```

```text
make[1]: Entering directory '<workspace>/astra-xnu/review/merge-reviewed-bde'
sysctl: cannot stat /proc/sys/hw/memsize: No such file or directory
/bin/sh: 1: [: -le: unexpected operator
/bin/sh: 1: arithmetic expression: expecting primary: " * 4294967296"
<workspace>/astra-xnu/review/merge-reviewed-bde/makedefs/MakeInc.cmd:567: *** invalid second argument to 'wordlist' function: empty value.  Stop.
make[1]: Leaving directory '<workspace>/astra-xnu/review/merge-reviewed-bde'
make: *** [Makefile:248: all] Error 2

EXIT=2
ELAPSED_SECONDS=0.044
```

#### abi-xnu-bsd-abi-aarch64-unknown-none-softfloat: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-bsd-abi/tools/check-targets.py --target aarch64-unknown-none-softfloat --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat
```

```text
+ clang --target=aarch64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -mgeneral-regs-only -ffixed-x18 -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/inet_aton_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/libkern/net -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-inet_aton.o
+ clang --target=aarch64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -mgeneral-regs-only -ffixed-x18 -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/inet_ntoa_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/libkern/net -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-inet_ntoa.o
+ clang --target=aarch64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -mgeneral-regs-only -ffixed-x18 -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/inet_pton_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/libkern/net -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-inet_pton.o
+ clang --target=aarch64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -mgeneral-regs-only -ffixed-x18 -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/inet_ntop_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/libkern/net -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-inet_ntop.o
+ ld.lld -r <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-vfs_utfconv.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-inet_aton.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-inet_ntoa.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-inet_pton.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-inet_ntop.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/cargo/aarch64-unknown-none-softfloat/release/libxnu_bsd_kernel.a -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-candidate-relocatable.o
Relocatable candidate link; remaining external services: ['bsd_harness_allocate', 'bsd_harness_deallocate', 'panic']
aarch64-unknown-none-softfloat archive exports and actual C-to-Rust references verified; not kernel-linked

EXIT=0
ELAPSED_SECONDS=17.348
```

#### export-bundle: exit 0

```sh
git bundle create ../../reports/reviewed-merge/integration.bundle f6217f891ac0bb64f3d375211650a4c1ff8ca1ea..merge-reviewed-bde
```

```text
$ git bundle create ../../reports/reviewed-merge/integration.bundle f6217f891ac0bb64f3d375211650a4c1ff8ca1ea..merge-reviewed-bde
CWD=<workspace>/astra-xnu/review/merge-reviewed-bde
START=2026-12-19T11:31:02.296235+00:00


EXIT=0
ELAPSED_SECONDS=0.638
```

#### verify-bundle: exit 0

```sh
git bundle verify ../../reports/reviewed-merge/integration.bundle
```

```text

../../reports/reviewed-merge/integration.bundle is okay
The bundle contains this ref:
ce1d06095efb98beacbc64f79ac21a58a870e890 refs/heads/merge-reviewed-bde
The bundle requires this ref:
f6217f891ac0bb64f3d375211650a4c1ff8ca1ea 
The bundle uses this hash algorithm: sha1

EXIT=0
ELAPSED_SECONDS=0.011
```

#### verify-patch: exit 0

```sh
bash -c 'set -eu; index=$(mktemp ../../reports/reviewed-merge/.patch-index.XXXXXX); rm "$index"; trap '"'"'rm -f "$index"'"'"' EXIT; export GIT_INDEX_FILE="$PWD/$index"; git read-tree f6217f891ac0bb64f3d375211650a4c1ff8ca1ea; git apply --check --cached ../../reports/reviewed-merge/integration.patch; git apply --cached --whitespace=nowarn ../../reports/reviewed-merge/integration.patch; expected=$(git rev-parse HEAD^{tree}); actual=$(git write-tree); echo "expected_tree=$expected"; echo "patched_tree=$actual"; test "$actual" = "$expected"'
```

```text
$ bash -c 'set -eu; index=$(mktemp ../../reports/reviewed-merge/.patch-index.XXXXXX); rm "$index"; trap '"'"'rm -f "$index"'"'"' EXIT; export GIT_INDEX_FILE="$PWD/$index"; git read-tree f6217f891ac0bb64f3d375211650a4c1ff8ca1ea; git apply --check --cached ../../reports/reviewed-merge/integration.patch; git apply --cached --whitespace=nowarn ../../reports/reviewed-merge/integration.patch; expected=$(git rev-parse HEAD^{tree}); actual=$(git write-tree); echo "expected_tree=$expected"; echo "patched_tree=$actual"; test "$actual" = "$expected"'
CWD=<workspace>/astra-xnu/review/merge-reviewed-bde
START=2026-12-19T11:31:03.142202+00:00

expected_tree=bc54a10a4185a91f52adb9d04559f85a3fb2fc7c
patched_tree=bc54a10a4185a91f52adb9d04559f85a3fb2fc7c

EXIT=0
ELAPSED_SECONDS=0.204
```

#### abi-xnu-bsd-abi-x86_64-apple-darwin: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-bsd-abi/tools/check-targets.py --target x86_64-apple-darwin --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-apple-darwin
```

```text
    Finished `release` profile [optimized] target(s) in 14.58s
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -fno-strict-aliasing -mno-red-zone -mkernel -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-apple-darwin/vfs_utfconv_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/vfs -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-apple-darwin/x86_64-apple-darwin-vfs_utfconv.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -mno-red-zone -mkernel -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-apple-darwin/inet_aton_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/libkern/net -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-apple-darwin/x86_64-apple-darwin-inet_aton.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -mno-red-zone -mkernel -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-apple-darwin/inet_ntoa_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/libkern/net -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-apple-darwin/x86_64-apple-darwin-inet_ntoa.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -mno-red-zone -mkernel -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-apple-darwin/inet_pton_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/libkern/net -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-apple-darwin/x86_64-apple-darwin-inet_pton.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-sign-compare -mno-red-zone -mkernel -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-apple-darwin/inet_ntop_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/libkern/net -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-x86_64-apple-darwin/x86_64-apple-darwin-inet_ntop.o
x86_64-apple-darwin archive exports and actual C-to-Rust references verified; not kernel-linked

EXIT=0
ELAPSED_SECONDS=14.851
```

#### abi-xnu-arm64-platform-aarch64-unknown-none-softfloat: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust sh rust-xnu/crates/xnu-arm64-platform/tools/check_codegen.sh aarch64-unknown-none-softfloat
```

```text
   Compiling core v0.0.0 (<workspace>/astra-xnu/toolchain/llvm-22.1.8-rust-1.97.0-x86_64/lib/rustlib/src/rust/library/core)
   Compiling xnu-arm64-platform v0.1.0 (<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-arm64-platform)
    Finished `release` profile [optimized] target(s) in 16.41s
warning: the following packages contain code that will be rejected by a future version of Rust: core v0.0.0 (<workspace>/astra-xnu/toolchain/llvm-22.1.8-rust-1.97.0-x86_64/lib/rustlib/src/rust/library/core)
note: to see what the problems were, use the option `--future-incompat-report`, or run `cargo report future-incompatibilities --id 1`
Object audit: seven C exports, no undefined symbols, no FP/SIMD/SVE/SME/x18 operands
Concrete integer-only C ABI object checked: <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/arm64-platform-codegen/aarch64-unknown-none-softfloat/platform.o

EXIT=0
ELAPSED_SECONDS=16.632
```

#### cargo-allfeatures-assert0: exit 0

```sh
env MACH_ASSERT=0 CARGO_HOME=<workspace>/astra-xnu/review/merge-reviewed-bde/../../cargo-home ../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml --workspace --all-features --offline
```

```text

   Doc-tests xnu_wkdm

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


EXIT=0
ELAPSED_SECONDS=81.792
```

#### abi-xnu-bsd-abi-aarch64-apple-darwin: exit 1

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-bsd-abi/tools/check-targets.py --target aarch64-apple-darwin --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-abi-aarch64-apple-darwin
```

```text
    run(['cargo', 'build', '--manifest-path', here/'kernel/Cargo.toml', '--release', '--target', target, '-Z', 'build-std=core', '--offline'], env=env)
  File "<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-bsd-abi/tools/check-targets.py", line 18, in run
    return subprocess.run(list(map(str, command)), check=True, **kwargs)
           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "<python-runtime>/lib/python3.12/subprocess.py", line 571, in run
    raise CalledProcessError(retcode, process.args,
subprocess.CalledProcessError: Command '['cargo', 'build', '--manifest-path', '<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-bsd-abi/kernel/Cargo.toml', '--release', '--target', 'aarch64-apple-darwin', '-Z', 'build-std=core', '--offline']' returned non-zero exit status 101.

EXIT=1
ELAPSED_SECONDS=15.568
```

#### abi-xnu-arm64-platform-aarch64-apple-darwin: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust sh rust-xnu/crates/xnu-arm64-platform/tools/check_codegen.sh aarch64-apple-darwin
```

```text

   Compiling compiler_builtins v0.1.160 (<workspace>/astra-xnu/toolchain/llvm-22.1.8-rust-1.97.0-x86_64/lib/rustlib/src/rust/library/compiler-builtins/compiler-builtins)
   Compiling core v0.0.0 (<workspace>/astra-xnu/toolchain/llvm-22.1.8-rust-1.97.0-x86_64/lib/rustlib/src/rust/library/core)
   Compiling xnu-arm64-platform v0.1.0 (<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-arm64-platform)
    Finished `release` profile [optimized] target(s) in 16.34s
Object audit: seven C exports, no undefined symbols, no FP/SIMD/SVE/SME/x18 operands
Concrete integer-only C ABI object checked: <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/arm64-platform-codegen/aarch64-apple-darwin/platform.o

EXIT=0
ELAPSED_SECONDS=16.507
```

#### abi-xnu-bsd-lifecycle-x86_64-unknown-none: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-bsd-lifecycle/tools/check-targets.py --target x86_64-unknown-none --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-unknown-none
```

```text
                 U proc_unlock
                 U reap_child_locked
                 U thread_set_pending_block_hint
                 U wait_audit_pid
                 U wakeup

x86_64-unknown-none candidate codegen and C→Rust symbol references passed; native layouts/link/boot remain open

EXIT=0
ELAPSED_SECONDS=15.475
```

#### abi-xnu-iokit-memory-x86_64-unknown-none: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust sh rust-xnu/crates/xnu-iokit-memory/tools/check_codegen.sh x86_64-unknown-none
```

```text
   Compiling core v0.0.0 (<workspace>/astra-xnu/toolchain/llvm-22.1.8-rust-1.97.0-x86_64/lib/rustlib/src/rust/library/core)
    Finished `release` profile [optimized] target(s) in 14.66s
Eleven C exports; no undefined symbols or vector/reserved-register operands
clang: warning: unknown platform, assuming -mfloat-abi=soft
clang: warning: unknown platform, assuming -mfloat-abi=soft
clang: warning: unknown platform, assuming -mfloat-abi=soft
Integer-only C ABI candidate object checked: <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/iokit-memory-codegen/x86_64-unknown-none/iokit_memory.o

EXIT=0
ELAPSED_SECONDS=14.961
```

#### abi-xnu-bsd-lifecycle-aarch64-unknown-none-softfloat: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-bsd-lifecycle/tools/check-targets.py --target aarch64-unknown-none-softfloat --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-aarch64-unknown-none-softfloat
```

```text
                 U proc_unlock
                 U reap_child_locked
                 U thread_set_pending_block_hint
                 U wait_audit_pid
                 U wakeup

aarch64-unknown-none-softfloat candidate codegen and C→Rust symbol references passed; native layouts/link/boot remain open

EXIT=0
ELAPSED_SECONDS=17.019
```

#### abi-xnu-iokit-memory-aarch64-unknown-none-softfloat: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust sh rust-xnu/crates/xnu-iokit-memory/tools/check_codegen.sh aarch64-unknown-none-softfloat
```

```text
warning: the following packages contain code that will be rejected by a future version of Rust: core v0.0.0 (<workspace>/astra-xnu/toolchain/llvm-22.1.8-rust-1.97.0-x86_64/lib/rustlib/src/rust/library/core)
note: to see what the problems were, use the option `--future-incompat-report`, or run `cargo report future-incompatibilities --id 1`
Eleven C exports; no undefined symbols or vector/reserved-register operands
clang: warning: unknown platform, assuming -mfloat-abi=soft
clang: warning: unknown platform, assuming -mfloat-abi=soft
clang: warning: unknown platform, assuming -mfloat-abi=soft
Integer-only C ABI candidate object checked: <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/iokit-memory-codegen/aarch64-unknown-none-softfloat/iokit_memory.o

EXIT=0
ELAPSED_SECONDS=16.633
```

#### abi-xnu-bsd-lifecycle-x86_64-apple-darwin: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-bsd-lifecycle/tools/check-targets.py --target x86_64-apple-darwin --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin
```

```text
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -mkernel -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin/candidate-trans1-fork0-cfg0.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin/x86_64-apple-darwin-trans1-fork0-cfg0.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -mkernel -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin/candidate-trans1-fork0-cfg1.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin/x86_64-apple-darwin-trans1-fork0-cfg1.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -mkernel -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin/wait4-gate0-mac0.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin/x86_64-apple-darwin-wait4-gate0-mac0.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -mkernel -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin/wait4-gate0-mac1.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin/x86_64-apple-darwin-wait4-gate0-mac1.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -mkernel -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin/wait4-gate1-mac0.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin/x86_64-apple-darwin-wait4-gate1-mac0.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -mkernel -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin/wait4-gate1-mac1.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-x86_64-apple-darwin/x86_64-apple-darwin-wait4-gate1-mac1.o
x86_64-apple-darwin candidate codegen and C→Rust symbol references passed; native layouts/link/boot remain open

EXIT=0
ELAPSED_SECONDS=15.655
```

#### abi-xnu-iokit-memory-x86_64-apple-darwin: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust sh rust-xnu/crates/xnu-iokit-memory/tools/check_codegen.sh x86_64-apple-darwin
```

```text
   Compiling xnu-iokit-memory v0.1.0 (<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-iokit-memory)
    Finished `release` profile [optimized] target(s) in 16.09s
Eleven C exports; no undefined symbols or vector/reserved-register operands
clang: warning: unknown platform, assuming -mfloat-abi=soft
clang: warning: unknown platform, assuming -mfloat-abi=soft
clang: warning: unknown platform, assuming -mfloat-abi=soft
Integer-only C ABI candidate object checked: <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/iokit-memory-codegen/x86_64-apple-darwin/iokit_memory.o

EXIT=0
ELAPSED_SECONDS=16.622
```

#### rustfmt-check: exit 1

```sh
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml --all --check
```

```text
 
 #[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
-compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
+compile_error!(
+    "Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads"
+);
 

EXIT=1
ELAPSED_SECONDS=0.355
```

#### whitespace-check: exit 2

```sh
git diff --check 681ecdb1a52b5e9dd364fac897e257c7237c84f2 HEAD
```

```text
rust-xnu/kernel/verification/arm64e/build.log:10: new blank line at EOF.
rust-xnu/kernel/verification/arm64e/elf-arm64.log:1: trailing whitespace.
+python3 <workspace>/astra-xnu/review/vphase-b/rust-xnu/tools/aggregate.py build --target "aarch64-unknown-none-softfloat" --components "all" --out "<workspace>/astra-xnu/review/vphase-b/rust-xnu/target/b-elf-arm64" 
rust-xnu/kernel/verification/arm64e/elf-x86.log:1: trailing whitespace.
+python3 <workspace>/astra-xnu/review/vphase-b/rust-xnu/tools/aggregate.py build --target "x86_64-unknown-none" --components "all" --out "<workspace>/astra-xnu/review/vphase-b/rust-xnu/target/b-elf-x86" 
rust-xnu/kernel/verification/arm64e/target-spec-error.log:5: new blank line at EOF.
rust-xnu/kernel/verification/arm64e/workspace-tests.log:1236: new blank line at EOF.

EXIT=2
ELAPSED_SECONDS=0.019
```

#### source-whitespace-check: exit 0

```sh
git diff --check 681ecdb1a52b5e9dd364fac897e257c7237c84f2 HEAD -- . ':!rust-xnu/kernel/verification/arm64e/**' ':!rust-xnu/kernel/verification/arm64e-softfloat/**'
```

```text
$ git diff --check 681ecdb1a52b5e9dd364fac897e257c7237c84f2 HEAD -- . ':!rust-xnu/kernel/verification/arm64e/**' ':!rust-xnu/kernel/verification/arm64e-softfloat/**'
CWD=<workspace>/astra-xnu/review/merge-reviewed-bde
START=2026-12-19T11:32:23.358968+00:00


EXIT=0
ELAPSED_SECONDS=0.017
```

#### abi-xnu-bsd-lifecycle-aarch64-apple-darwin: exit 1

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-bsd-lifecycle/tools/check-targets.py --target aarch64-apple-darwin --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-bsd-lifecycle-aarch64-apple-darwin
```

```text
    run(['cargo','build','--manifest-path',HERE/'kernel/Cargo.toml','--release','--target',target,'-Z','build-std=core','--offline'],env=env)
  File "<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-bsd-lifecycle/tools/check-targets.py", line 14, in run
    return subprocess.run(list(map(str,command)),check=True,**kwargs)
           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "<python-runtime>/lib/python3.12/subprocess.py", line 571, in run
    raise CalledProcessError(retcode, process.args,
subprocess.CalledProcessError: Command '['cargo', 'build', '--manifest-path', '<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-bsd-lifecycle/kernel/Cargo.toml', '--release', '--target', 'aarch64-apple-darwin', '-Z', 'build-std=core', '--offline']' returned non-zero exit status 101.

EXIT=1
ELAPSED_SECONDS=15.462
```

#### abi-xnu-iokit-memory-aarch64-apple-darwin: exit 101

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust sh rust-xnu/crates/xnu-iokit-memory/tools/check_codegen.sh aarch64-apple-darwin
```

```text
   --> crates/xnu-iokit-memory/src/lib.rs:399:1
    |
399 | compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error: could not compile `xnu-iokit-memory` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...

EXIT=101
ELAPSED_SECONDS=15.693
```

#### cargo-allfeatures-assert1: exit 0

```sh
env MACH_ASSERT=1 CARGO_HOME=<workspace>/astra-xnu/review/merge-reviewed-bde/../../cargo-home ../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml --workspace --all-features --offline
```

```text

   Doc-tests xnu_wkdm

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


EXIT=0
ELAPSED_SECONDS=74.842
```

#### abi-xnu-vfs-vnode-x86_64-unknown-none: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-vfs-vnode/tools/check-targets.py --target x86_64-unknown-none --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-x86_64-unknown-none
```

```text
   Compiling xnu-vfs-vnode v0.1.0 (<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-vfs-vnode)
   Compiling xnu-vfs-vnode-kernel v0.1.0 (<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-vfs-vnode/kernel)
    Finished `release` profile [optimized] target(s) in 15.05s
+ clang --target=x86_64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-unused-function -mno-red-zone -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-x86_64-unknown-none/vnode_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/vfs -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-x86_64-unknown-none/x86_64-unknown-none-vnode.o
+ ld.lld -r <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-x86_64-unknown-none/x86_64-unknown-none-vnode.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-x86_64-unknown-none/cargo/x86_64-unknown-none/release/libxnu_vfs_vnode_kernel.a -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-x86_64-unknown-none/x86_64-unknown-none-vnode-linked.o
ELF relocatable link and FP/SIMD/reserved-register scan passed. Remaining native services: ['VNOP_INACTIVE', 'current_thread', 'lck_mtx_assert', 'msleep', 'panic', 'record_vp', 'ubc_cs_free_and_vnode_unlock', 'vfs_context_current', 'vfs_isunmount', 'vnode_async_list_add', 'vnode_drop_and_unlock', 'vnode_hold', 'vnode_istty', 'vnode_list_add', 'vnode_list_remove', 'vnode_lock_convert', 'vnode_lock_spin', 'vnode_reclaim_internal', 'vnode_unlock', 'wakeup']
x86_64-unknown-none private ABI + actual entry codegen passed; native SDK/link/boot OPEN

EXIT=0
ELAPSED_SECONDS=15.212
```

#### abi-xnu-vm-map-store-x86_64-unknown-none: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust sh rust-xnu/crates/xnu-vm-map-store/tools/check_codegen.sh x86_64-unknown-none
```

```text
   Compiling core v0.0.0 (<workspace>/astra-xnu/toolchain/llvm-22.1.8-rust-1.97.0-x86_64/lib/rustlib/src/rust/library/core)
    Finished `release` profile [optimized] target(s) in 15.06s
Six C exports; no undefined symbols or vector/reserved-register operands
clang: warning: unknown platform, assuming -mfloat-abi=soft
clang: warning: unknown platform, assuming -mfloat-abi=soft
clang: warning: unknown platform, assuming -mfloat-abi=soft
Integer-only C ABI candidate object checked: <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/vm-map-codegen/x86_64-unknown-none/map_store.o

EXIT=0
ELAPSED_SECONDS=15.290
```

#### abi-xnu-vfs-vnode-aarch64-unknown-none-softfloat: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-vfs-vnode/tools/check-targets.py --target aarch64-unknown-none-softfloat --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-aarch64-unknown-none-softfloat
```

```text
    Finished `release` profile [optimized] target(s) in 17.10s
warning: the following packages contain code that will be rejected by a future version of Rust: core v0.0.0 (<workspace>/astra-xnu/toolchain/llvm-22.1.8-rust-1.97.0-x86_64/lib/rustlib/src/rust/library/core)
note: to see what the problems were, use the option `--future-incompat-report`, or run `cargo report future-incompatibilities --id 1`
+ clang --target=aarch64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-unused-function -mgeneral-regs-only -ffixed-x18 -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-aarch64-unknown-none-softfloat/vnode_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/vfs -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-vnode.o
+ ld.lld -r <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-vnode.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-aarch64-unknown-none-softfloat/cargo/aarch64-unknown-none-softfloat/release/libxnu_vfs_vnode_kernel.a -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-vnode-linked.o
ELF relocatable link and FP/SIMD/reserved-register scan passed. Remaining native services: ['VNOP_INACTIVE', 'current_thread', 'lck_mtx_assert', 'msleep', 'panic', 'record_vp', 'ubc_cs_free_and_vnode_unlock', 'vfs_context_current', 'vfs_isunmount', 'vnode_async_list_add', 'vnode_drop_and_unlock', 'vnode_hold', 'vnode_istty', 'vnode_list_add', 'vnode_list_remove', 'vnode_lock_convert', 'vnode_lock_spin', 'vnode_reclaim_internal', 'vnode_unlock', 'wakeup']
aarch64-unknown-none-softfloat private ABI + actual entry codegen passed; native SDK/link/boot OPEN

EXIT=0
ELAPSED_SECONDS=17.271
```

#### abi-xnu-vm-map-store-aarch64-unknown-none-softfloat: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust sh rust-xnu/crates/xnu-vm-map-store/tools/check_codegen.sh aarch64-unknown-none-softfloat
```

```text
warning: the following packages contain code that will be rejected by a future version of Rust: core v0.0.0 (<workspace>/astra-xnu/toolchain/llvm-22.1.8-rust-1.97.0-x86_64/lib/rustlib/src/rust/library/core)
note: to see what the problems were, use the option `--future-incompat-report`, or run `cargo report future-incompatibilities --id 1`
Six C exports; no undefined symbols or vector/reserved-register operands
clang: warning: unknown platform, assuming -mfloat-abi=soft
clang: warning: unknown platform, assuming -mfloat-abi=soft
clang: warning: unknown platform, assuming -mfloat-abi=soft
Integer-only C ABI candidate object checked: <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/vm-map-codegen/aarch64-unknown-none-softfloat/map_store.o

EXIT=0
ELAPSED_SECONDS=16.544
```

#### abi-xnu-vfs-vnode-x86_64-apple-darwin: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-vfs-vnode/tools/check-targets.py --target x86_64-apple-darwin --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-x86_64-apple-darwin
```

```text
   Compiling compiler_builtins v0.1.160 (<workspace>/astra-xnu/toolchain/llvm-22.1.8-rust-1.97.0-x86_64/lib/rustlib/src/rust/library/compiler-builtins/compiler-builtins)
   Compiling xnu-vfs-vnode v0.1.0 (<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-vfs-vnode)
   Compiling core v0.0.0 (<workspace>/astra-xnu/toolchain/llvm-22.1.8-rust-1.97.0-x86_64/lib/rustlib/src/rust/library/core)
   Compiling xnu-vfs-vnode-kernel v0.1.0 (<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-vfs-vnode/kernel)
    Finished `release` profile [optimized] target(s) in 16.86s
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -std=c11 -O2 -Wall -Wextra -Werror -Wno-unused-function -mno-red-zone -mkernel -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-x86_64-apple-darwin/vnode_candidate.c -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/vfs -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-x86_64-apple-darwin/x86_64-apple-darwin-vnode.o
x86_64-apple-darwin private ABI + actual entry codegen passed; native SDK/link/boot OPEN

EXIT=0
ELAPSED_SECONDS=17.269
```

#### abi-xnu-vm-map-store-x86_64-apple-darwin: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust sh rust-xnu/crates/xnu-vm-map-store/tools/check_codegen.sh x86_64-apple-darwin
```

```text
   Compiling xnu-vm-map-store v0.1.0 (<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-vm-map-store)
    Finished `release` profile [optimized] target(s) in 16.88s
Six C exports; no undefined symbols or vector/reserved-register operands
clang: warning: unknown platform, assuming -mfloat-abi=soft
clang: warning: unknown platform, assuming -mfloat-abi=soft
clang: warning: unknown platform, assuming -mfloat-abi=soft
Integer-only C ABI candidate object checked: <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/vm-map-codegen/x86_64-apple-darwin/map_store.o

EXIT=0
ELAPSED_SECONDS=17.201
```

#### abi-xnu-vfs-vnode-aarch64-apple-darwin: exit 1

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-vfs-vnode/tools/check-targets.py --target aarch64-apple-darwin --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-vfs-vnode-aarch64-apple-darwin
```

```text
    run(['cargo', 'build', '--manifest-path', here/'kernel/Cargo.toml', '--release', '--target', target, '-Z', 'build-std=core', '--offline'], env=env)
  File "<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-vfs-vnode/tools/check-targets.py", line 19, in run
    return subprocess.run(list(map(str, command)), check=True, **kw)
           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "<python-runtime>/lib/python3.12/subprocess.py", line 571, in run
    raise CalledProcessError(retcode, process.args,
subprocess.CalledProcessError: Command '['cargo', 'build', '--manifest-path', '<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-vfs-vnode/kernel/Cargo.toml', '--release', '--target', 'aarch64-apple-darwin', '-Z', 'build-std=core', '--offline']' returned non-zero exit status 101.

EXIT=1
ELAPSED_SECONDS=16.122
```

#### abi-xnu-vm-map-store-aarch64-apple-darwin: exit 101

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust sh rust-xnu/crates/xnu-vm-map-store/tools/check_codegen.sh aarch64-apple-darwin
```

```text
   --> crates/xnu-vm-map-store/src/ffi.rs:259:1
    |
259 | compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
    | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^

error: could not compile `xnu-vm-map-store` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...

EXIT=101
ELAPSED_SECONDS=16.166
```

#### abi-xnu-bootargs-x86_64-unknown-none: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-bootargs/tools/check_codegen.py x86_64-unknown-none
```

```text
  "rustc": "rustc 1.97.0 (2d8144b78 2026-07-07)",
  "clang": "ClangBuiltLinux clang version 22.1.8 (https://github.com/llvm/llvm-project.git ca7933e47d3a3451d81e72ac174dcb5aa28b59d1)",
  "object_sha256": "0299b9a8b63aa8243c279f212f12a21e71f5c49c443d760ee93ebb6749fa5a16",
  "native_sha256": "0916e13cbc1145132f4c3de72c59b9e1479f462ae99b7faf5fb99ad96fd26544",
  "sdk_declarations": "explicit_test_shims",
  "kernel_boot_or_apple_sdk_link": false
}

EXIT=0
ELAPSED_SECONDS=15.530
```

#### abi-xnu-net-buffer-x86_64-unknown-none: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-net-buffer/tools/check-targets.py --target x86_64-unknown-none --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none
```

```text
+ clang --target=x86_64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/uipc_socket2-cf1-gate0.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/x86_64-unknown-none-uipc_socket2-cf1-gate0.o
+ clang --target=x86_64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/uipc_socket2-cf1-gate1.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/x86_64-unknown-none-uipc_socket2-cf1-gate1.o
+ ld.lld -r <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/x86_64-unknown-none-uipc_mbuf-cf0-gate1.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/x86_64-unknown-none-uipc_socket2-cf0-gate1.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/cargo/x86_64-unknown-none/release/libxnu_net_buffer_kernel.a -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/x86_64-unknown-none-cf0-candidate.o
Relocatable candidate link unresolved native services: ['bcopy', 'inp_decr_sndbytes_total', 'inp_incr_sndbytes_total', 'inp_incr_sndbytes_unsent', 'm_copy_pkthdr', 'm_free', 'm_freem', 'm_get', 'm_get_common', 'm_mclhasreference', 'max_protohdr', 'os_log_info', 'panic', 'proto_memacct_add', 'proto_memacct_sub', 'sb_efficiency', 'sb_max']
+ ld.lld -r <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/x86_64-unknown-none-uipc_mbuf-cf1-gate1.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/x86_64-unknown-none-uipc_socket2-cf1-gate1.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/cargo/x86_64-unknown-none/release/libxnu_net_buffer_kernel.a -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-unknown-none/x86_64-unknown-none-cf1-candidate.o
Relocatable candidate link unresolved native services: ['bcopy', 'cfil_sock_data_space', 'inp_decr_sndbytes_total', 'inp_incr_sndbytes_total', 'inp_incr_sndbytes_unsent', 'm_copy_pkthdr', 'm_free', 'm_freem', 'm_get', 'm_get_common', 'm_mclhasreference', 'max_protohdr', 'os_log_info', 'panic', 'proto_memacct_add', 'proto_memacct_sub', 'sb_efficiency', 'sb_max']
x86_64-unknown-none codegen/ABI references passed; no SDK link or execution

EXIT=0
ELAPSED_SECONDS=16.219
```

#### abi-xnu-bootargs-aarch64-unknown-none-softfloat: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-bootargs/tools/check_codegen.py aarch64-unknown-none-softfloat
```

```text
  "rustc": "rustc 1.97.0 (2d8144b78 2026-07-07)",
  "clang": "ClangBuiltLinux clang version 22.1.8 (https://github.com/llvm/llvm-project.git ca7933e47d3a3451d81e72ac174dcb5aa28b59d1)",
  "object_sha256": "4d2dd54f48f5eafce987ec778934350dd1417bc20a41cbdd981defcfd03f4940",
  "native_sha256": "9f6e82bbfca5b933c44b24df57654b41af9a193deb9aab1f8a05d847e35ee479",
  "sdk_declarations": "explicit_test_shims",
  "kernel_boot_or_apple_sdk_link": false
}

EXIT=0
ELAPSED_SECONDS=15.666
```

#### discard-host-build-cache: exit 0

```sh
python3 -c 'from pathlib import Path; import shutil; p=Path("rust-xnu/target/debug"); assert p.resolve().parent == (Path.cwd()/"rust-xnu/target").resolve(); print("Removing only regenerable debug build cache after all host tests completed:",p); shutil.rmtree(p); print("Source, logs, audit data, bundle and patch untouched")'
```

```text
$ python3 -c 'from pathlib import Path; import shutil; p=Path("rust-xnu/target/debug"); assert p.resolve().parent == (Path.cwd()/"rust-xnu/target").resolve(); print("Removing only regenerable debug build cache after all host tests completed:",p); shutil.rmtree(p); print("Source, logs, audit data, bundle and patch untouched")'
CWD=<workspace>/astra-xnu/review/merge-reviewed-bde
START=2026-12-19T11:34:02.918211+00:00

Removing only regenerable debug build cache after all host tests completed: rust-xnu/target/debug
Source, logs, audit data, bundle and patch untouched

EXIT=0
ELAPSED_SECONDS=0.213
```

#### abi-xnu-net-buffer-aarch64-unknown-none-softfloat: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-net-buffer/tools/check-targets.py --target aarch64-unknown-none-softfloat --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat
```

```text
+ clang --target=aarch64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mgeneral-regs-only -ffixed-x18 -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/uipc_socket2-cf1-gate0.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-uipc_socket2-cf1-gate0.o
+ clang --target=aarch64-none-elf -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mgeneral-regs-only -ffixed-x18 -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/uipc_socket2-cf1-gate1.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-uipc_socket2-cf1-gate1.o
+ ld.lld -r <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-uipc_mbuf-cf0-gate1.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-uipc_socket2-cf0-gate1.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/cargo/aarch64-unknown-none-softfloat/release/libxnu_net_buffer_kernel.a -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-cf0-candidate.o
Relocatable candidate link unresolved native services: ['bcopy', 'inp_decr_sndbytes_total', 'inp_incr_sndbytes_total', 'inp_incr_sndbytes_unsent', 'm_copy_pkthdr', 'm_free', 'm_freem', 'm_get', 'm_get_common', 'm_mclhasreference', 'max_protohdr', 'os_log_info', 'panic', 'proto_memacct_add', 'proto_memacct_sub', 'sb_efficiency', 'sb_max']
+ ld.lld -r <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-uipc_mbuf-cf1-gate1.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-uipc_socket2-cf1-gate1.o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/cargo/aarch64-unknown-none-softfloat/release/libxnu_net_buffer_kernel.a -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-unknown-none-softfloat/aarch64-unknown-none-softfloat-cf1-candidate.o
Relocatable candidate link unresolved native services: ['bcopy', 'cfil_sock_data_space', 'inp_decr_sndbytes_total', 'inp_incr_sndbytes_total', 'inp_incr_sndbytes_unsent', 'm_copy_pkthdr', 'm_free', 'm_freem', 'm_get', 'm_get_common', 'm_mclhasreference', 'max_protohdr', 'os_log_info', 'panic', 'proto_memacct_add', 'proto_memacct_sub', 'sb_efficiency', 'sb_max']
aarch64-unknown-none-softfloat codegen/ABI references passed; no SDK link or execution

EXIT=0
ELAPSED_SECONDS=17.501
```

#### abi-xnu-bootargs-x86_64-apple-darwin: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-bootargs/tools/check_codegen.py x86_64-apple-darwin
```

```text
  "rustc": "rustc 1.97.0 (2d8144b78 2026-07-07)",
  "clang": "ClangBuiltLinux clang version 22.1.8 (https://github.com/llvm/llvm-project.git ca7933e47d3a3451d81e72ac174dcb5aa28b59d1)",
  "object_sha256": "bc247f71459fcd756fd8797a43d96b44c267d15f6c5a127d12374ccb7bd33f03",
  "native_sha256": "1af02dbeb66dfbebca9b3eff4783e31bbe84317b4c974d9b796f08f6600c186c",
  "sdk_declarations": "explicit_test_shims",
  "kernel_boot_or_apple_sdk_link": false
}

EXIT=0
ELAPSED_SECONDS=16.919
```

#### abi-xnu-net-buffer-x86_64-apple-darwin: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-net-buffer/tools/check-targets.py --target x86_64-apple-darwin --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin
```

```text
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -mkernel -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/uipc_mbuf-cf1-gate0.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/x86_64-apple-darwin-uipc_mbuf-cf1-gate0.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -mkernel -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/uipc_mbuf-cf1-gate1.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/x86_64-apple-darwin-uipc_mbuf-cf1-gate1.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -mkernel -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/uipc_socket2-cf0-gate0.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/x86_64-apple-darwin-uipc_socket2-cf0-gate0.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -mkernel -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/uipc_socket2-cf0-gate1.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/x86_64-apple-darwin-uipc_socket2-cf0-gate1.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -mkernel -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/uipc_socket2-cf1-gate0.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/x86_64-apple-darwin-uipc_socket2-cf1-gate0.o
+ clang --target=x86_64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mno-red-zone -mkernel -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/uipc_socket2-cf1-gate1.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-x86_64-apple-darwin/x86_64-apple-darwin-uipc_socket2-cf1-gate1.o
x86_64-apple-darwin codegen/ABI references passed; no SDK link or execution

EXIT=0
ELAPSED_SECONDS=18.144
```

#### abi-xnu-bootargs-aarch64-apple-darwin: exit 1

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-bootargs/tools/check_codegen.py aarch64-apple-darwin
```

```text
    run(["cargo", "rustc", "--manifest-path", ROOT / "rust-xnu/Cargo.toml", "-p", "xnu-bootargs", "--no-default-features", "--release", "--target", target, "-Zbuild-std=core,compiler_builtins", "--offline", "--", f"--emit=obj={rust_obj}"], env=env)
  File "<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/tools/aggregate.py", line 37, in run
    return subprocess.run(list(map(str, args)), check=True, **kwargs)
           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "<python-runtime>/lib/python3.12/subprocess.py", line 571, in run
    raise CalledProcessError(retcode, process.args,
subprocess.CalledProcessError: Command '['cargo', 'rustc', '--manifest-path', '<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/Cargo.toml', '-p', 'xnu-bootargs', '--no-default-features', '--release', '--target', 'aarch64-apple-darwin', '-Zbuild-std=core,compiler_builtins', '--offline', '--', '--emit=obj=<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/target/bootargs-codegen/aarch64-apple-darwin/bootargs.o']' returned non-zero exit status 101.

EXIT=1
ELAPSED_SECONDS=16.587
```

#### abi-xnu-net-buffer-aarch64-apple-darwin: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-net-buffer/tools/check-targets.py --target aarch64-apple-darwin --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin
```

```text
+ clang --target=aarch64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mgeneral-regs-only -ffixed-x18 -mkernel -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/uipc_mbuf-cf1-gate0.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/aarch64-apple-darwin-uipc_mbuf-cf1-gate0.o
+ clang --target=aarch64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mgeneral-regs-only -ffixed-x18 -mkernel -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/uipc_mbuf-cf1-gate1.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/aarch64-apple-darwin-uipc_mbuf-cf1-gate1.o
+ clang --target=aarch64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mgeneral-regs-only -ffixed-x18 -mkernel -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/uipc_socket2-cf0-gate0.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/aarch64-apple-darwin-uipc_socket2-cf0-gate0.o
+ clang --target=aarch64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mgeneral-regs-only -ffixed-x18 -mkernel -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/uipc_socket2-cf0-gate1.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/aarch64-apple-darwin-uipc_socket2-cf0-gate1.o
+ clang --target=aarch64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mgeneral-regs-only -ffixed-x18 -mkernel -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/uipc_socket2-cf1-gate0.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/aarch64-apple-darwin-uipc_socket2-cf1-gate0.o
+ clang --target=aarch64-apple-darwin -ffreestanding -fno-builtin -fno-stack-protector -fno-strict-aliasing -std=c11 -O2 -Wall -Wextra -Werror -mgeneral-regs-only -ffixed-x18 -mkernel -I <workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-net-buffer/tests -I <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/host-harness/debug/build/xnu-net-buffer-436cde8fac4bd492/out -I <workspace>/astra-xnu/review/merge-reviewed-bde/bsd/kern -c <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/uipc_socket2-cf1-gate1.c -o <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-net-buffer-aarch64-apple-darwin/aarch64-apple-darwin-uipc_socket2-cf1-gate1.o
aarch64-apple-darwin codegen/ABI references passed; no SDK link or execution

EXIT=0
ELAPSED_SECONDS=19.570
```

#### abi-xnu-logmem-abi-x86_64-unknown-none: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-logmem-abi/tools/check-targets.py --target x86_64-unknown-none --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-logmem-abi-x86_64-unknown-none
```

```text
    "libkern/os/log_mem_rust.h": "beb3c3d82e793d90574e74c784aa72b6a6407801a12e22c2365890a1aede3b4d",
    "rust-xnu/crates/xnu-logmem-abi/src/lib.rs": "dff4eac4865e3f8dc9ac3413ae0abe102f47cf6daf8b7024d103d8c46464d213",
    "rust-xnu/crates/xnu-logmem/src/tree.rs": "ec642c9278420d6bc5be78a3a287db9d5de22c58f87c22f229aac0afe6e3d16d",
    "rust-xnu/kernel/runtime.rs": "26ec4b28df2311c222b4d9ef0f19f6ef374460fbc5a44dcaa75410d6f8f4708b",
    "rust-xnu/tools/aggregate.py": "b7b2bb9f295083a36adeeaa3d5c277135e136b5a35e8ddc84cc4d455d44c694c"
  }
}

EXIT=0
ELAPSED_SECONDS=17.899
```

#### abi-xnu-logmem-abi-aarch64-unknown-none-softfloat: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-logmem-abi/tools/check-targets.py --target aarch64-unknown-none-softfloat --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-logmem-abi-aarch64-unknown-none-softfloat
```

```text
    "libkern/os/log_mem_rust.h": "beb3c3d82e793d90574e74c784aa72b6a6407801a12e22c2365890a1aede3b4d",
    "rust-xnu/crates/xnu-logmem-abi/src/lib.rs": "dff4eac4865e3f8dc9ac3413ae0abe102f47cf6daf8b7024d103d8c46464d213",
    "rust-xnu/crates/xnu-logmem/src/tree.rs": "ec642c9278420d6bc5be78a3a287db9d5de22c58f87c22f229aac0afe6e3d16d",
    "rust-xnu/kernel/runtime.rs": "26ec4b28df2311c222b4d9ef0f19f6ef374460fbc5a44dcaa75410d6f8f4708b",
    "rust-xnu/tools/aggregate.py": "b7b2bb9f295083a36adeeaa3d5c277135e136b5a35e8ddc84cc4d455d44c694c"
  }
}

EXIT=0
ELAPSED_SECONDS=17.446
```

#### abi-xnu-logmem-abi-x86_64-apple-darwin: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-logmem-abi/tools/check-targets.py --target x86_64-apple-darwin --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-logmem-abi-x86_64-apple-darwin
```

```text
    "libkern/os/log_mem_rust.h": "beb3c3d82e793d90574e74c784aa72b6a6407801a12e22c2365890a1aede3b4d",
    "rust-xnu/crates/xnu-logmem-abi/src/lib.rs": "dff4eac4865e3f8dc9ac3413ae0abe102f47cf6daf8b7024d103d8c46464d213",
    "rust-xnu/crates/xnu-logmem/src/tree.rs": "ec642c9278420d6bc5be78a3a287db9d5de22c58f87c22f229aac0afe6e3d16d",
    "rust-xnu/kernel/runtime.rs": "26ec4b28df2311c222b4d9ef0f19f6ef374460fbc5a44dcaa75410d6f8f4708b",
    "rust-xnu/tools/aggregate.py": "b7b2bb9f295083a36adeeaa3d5c277135e136b5a35e8ddc84cc4d455d44c694c"
  }
}

EXIT=0
ELAPSED_SECONDS=16.022
```

#### abi-xnu-logmem-abi-aarch64-apple-darwin: exit 1

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-logmem-abi/tools/check-targets.py --target aarch64-apple-darwin --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-logmem-abi-aarch64-apple-darwin
```

```text
    run(['cargo','build','--manifest-path',out/'project/Cargo.toml','--release','--target',target,'-Zbuild-std=core,compiler_builtins','--offline'],env=env)
  File "<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-logmem-abi/tools/check-targets.py", line 26, in run
    return subprocess.run(list(map(str,args)),check=True,**kwargs)
           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "<python-runtime>/lib/python3.12/subprocess.py", line 571, in run
    raise CalledProcessError(retcode, process.args,
subprocess.CalledProcessError: Command '['cargo', 'build', '--manifest-path', '<tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-logmem-abi-aarch64-apple-darwin/project/Cargo.toml', '--release', '--target', 'aarch64-apple-darwin', '-Zbuild-std=core,compiler_builtins', '--offline']' returned non-zero exit status 101.

EXIT=1
ELAPSED_SECONDS=16.385
```

#### abi-xnu-libkern-x86_64-unknown-none: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-libkern/tools/check-kext-targets.py --target x86_64-unknown-none --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-libkern-x86_64-unknown-none
```

```text
    "rustc": "rustc 1.97.0 (2d8144b78 2026-07-07)",
    "cargo": "cargo 1.97.0 (c980f4866 2026-06-30)",
    "clang": "ClangBuiltLinux clang version 22.1.8 (https://github.com/llvm/llvm-project.git ca7933e47d3a3451d81e72ac174dcb5aa28b59d1)",
    "llvm-nm": "llvm-nm, compatible with GNU nm",
    "ld.lld": "ClangBuiltLinux LLD 22.1.8 (https://github.com/llvm/llvm-project.git ca7933e47d3a3451d81e72ac174dcb5aa28b59d1) (compatible with GNU linkers)"
  }
}

EXIT=0
ELAPSED_SECONDS=16.326
```

#### abi-xnu-libkern-aarch64-unknown-none-softfloat: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-libkern/tools/check-kext-targets.py --target aarch64-unknown-none-softfloat --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-libkern-aarch64-unknown-none-softfloat
```

```text
    "rustc": "rustc 1.97.0 (2d8144b78 2026-07-07)",
    "cargo": "cargo 1.97.0 (c980f4866 2026-06-30)",
    "clang": "ClangBuiltLinux clang version 22.1.8 (https://github.com/llvm/llvm-project.git ca7933e47d3a3451d81e72ac174dcb5aa28b59d1)",
    "llvm-nm": "llvm-nm, compatible with GNU nm",
    "ld.lld": "ClangBuiltLinux LLD 22.1.8 (https://github.com/llvm/llvm-project.git ca7933e47d3a3451d81e72ac174dcb5aa28b59d1) (compatible with GNU linkers)"
  }
}

EXIT=0
ELAPSED_SECONDS=17.924
```

#### abi-xnu-libkern-x86_64-apple-darwin: exit 0

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-libkern/tools/check-kext-targets.py --target x86_64-apple-darwin --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-libkern-x86_64-apple-darwin
```

```text
    "rustc": "rustc 1.97.0 (2d8144b78 2026-07-07)",
    "cargo": "cargo 1.97.0 (c980f4866 2026-06-30)",
    "clang": "ClangBuiltLinux clang version 22.1.8 (https://github.com/llvm/llvm-project.git ca7933e47d3a3451d81e72ac174dcb5aa28b59d1)",
    "llvm-nm": "llvm-nm, compatible with GNU nm",
    "ld.lld": "ClangBuiltLinux LLD 22.1.8 (https://github.com/llvm/llvm-project.git ca7933e47d3a3451d81e72ac174dcb5aa28b59d1) (compatible with GNU linkers)"
  }
}

EXIT=0
ELAPSED_SECONDS=15.819
```

#### abi-xnu-libkern-aarch64-apple-darwin: exit 1

```sh
env CARGO_HOME=<workspace>/astra-xnu/cargo-home CARGO_BUILD_JOBS=2 ../../with-rust python3 rust-xnu/crates/xnu-libkern/tools/check-kext-targets.py --target aarch64-apple-darwin --out <tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-libkern-aarch64-apple-darwin
```

```text
    run(['cargo','build','--manifest-path',out/'project/Cargo.toml','--release','--target',target,'-Zbuild-std=core,compiler_builtins','--offline'],env=env)
  File "<workspace>/astra-xnu/review/merge-reviewed-bde/rust-xnu/crates/xnu-libkern/tools/check-kext-targets.py", line 27, in run
    return subprocess.run(list(map(str,args)),check=True,**kwargs)
           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
  File "<python-runtime>/lib/python3.12/subprocess.py", line 571, in run
    raise CalledProcessError(retcode, process.args,
subprocess.CalledProcessError: Command '['cargo', 'build', '--manifest-path', '<tmp>/reviewed-merge-abi-rho0n68j/abi-xnu-libkern-aarch64-apple-darwin/project/Cargo.toml', '--release', '--target', 'aarch64-apple-darwin', '-Zbuild-std=core,compiler_builtins', '--offline']' returned non-zero exit status 101.

EXIT=1
ELAPSED_SECONDS=15.456
```

#### cleanup-generated-lockfile: exit 0

```sh
python3 -c 'import pathlib,subprocess,shutil; found=subprocess.check_output(["git","ls-files","--others","--exclude-standard","-z"]).decode().split("\0"); found=[x for x in found if x]; assert found==["rust-xnu/Cargo.lock"], found; p=pathlib.Path(found[0]); dest=pathlib.Path("../../reports/reviewed-merge/evidence/generated-Cargo.lock"); shutil.copyfile(p,dest); p.unlink(); print("Preserved test-generated Cargo.lock in report evidence and removed only that untracked file.")'
```

```text
$ python3 -c 'import pathlib,subprocess,shutil; found=subprocess.check_output(["git","ls-files","--others","--exclude-standard","-z"]).decode().split("\0"); found=[x for x in found if x]; assert found==["rust-xnu/Cargo.lock"], found; p=pathlib.Path(found[0]); dest=pathlib.Path("../../reports/reviewed-merge/evidence/generated-Cargo.lock"); shutil.copyfile(p,dest); p.unlink(); print("Preserved test-generated Cargo.lock in report evidence and removed only that untracked file.")'
CWD=<workspace>/astra-xnu/review/merge-reviewed-bde
START=2026-12-19T11:37:11.631434+00:00

Preserved test-generated Cargo.lock in report evidence and removed only that untracked file.

EXIT=0
ELAPSED_SECONDS=0.053
```

#### final-source-state: exit 0

```sh
bash -c 'set -eu; test "$(git branch --show-current)" = merge-reviewed-bde; test "$(git rev-parse HEAD)" = ce1d06095efb98beacbc64f79ac21a58a870e890; test "$(git rev-parse rust-integration)" = 681ecdb1a52b5e9dd364fac897e257c7237c84f2; test -z "$(git status --porcelain)"; git diff --quiet HEAD; git diff --cached --quiet; outside=$(git diff --name-only 681ecdb1a52b5e9dd364fac897e257c7237c84f2 HEAD -- . ":!rust-xnu/**"); test "$outside" = Makefile; git diff --exit-code 681ecdb1a52b5e9dd364fac897e257c7237c84f2 HEAD -- makedefs; echo "Final worktree/index clean; only Makefile changed outside rust-xnu; rust-integration unchanged"; git status --short --branch; git log --first-parent -3 --format="%H %P %s"; echo "MakeInc.rust blob:"; git rev-parse HEAD:makedefs/MakeInc.rust; git diff 681ecdb1a52b5e9dd364fac897e257c7237c84f2 HEAD -- Makefile'
```

```text
 
 # Rust aggregate checks are explicit and isolated from the Apple build bootstrap.
-RUST_CANDIDATE_GOALS := rust-inventory rust-candidate rust-candidate-test rust-kernel
+RUST_CANDIDATE_GOALS := rust-inventory rust-candidate rust-candidate-test rust-kernel rust-ptrauth-check rust-arm64e-check
 ifneq ($(filter $(RUST_CANDIDATE_GOALS),$(MAKECMDGOALS)),)
 ifneq ($(filter-out $(RUST_CANDIDATE_GOALS),$(MAKECMDGOALS)),)
 $(error Do not mix candidate Rust checks and native XNU build goals)

EXIT=0
ELAPSED_SECONDS=0.052
```

## Export and integrity

- `MERGED_COMMIT.txt`: `ce1d06095efb98beacbc64f79ac21a58a870e890`.
- `integration.bundle`: exact incremental Git history requiring `f6217f891ac0bb64f3d375211650a4c1ff8ca1ea`, exports `refs/heads/merge-reviewed-bde`; `git bundle verify` exited 0.
- `integration.patch`: binary/full-index patch from that same base to the merged commit. Applying it in an isolated index reproduced tree `bc54a10a4185a91f52adb9d04559f85a3fb2fc7c` exactly; verification exit 0. The real worktree/index was not changed by that check.
- `counts-before-after.md`, per-site JSON inventories, command result records, report and textual logs are included. Test/build caches and machine credentials are excluded.
- `SHA256SUMS` verifies the exported files; the archive checksum is supplied beside the archive.

This artifact is an auditable merge plus honest verification evidence, not a release or native kernel readiness certification.
