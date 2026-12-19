# Shared kernel Rust build boundary

This is the **one aggregate for connected production-callsite candidates**, not
another implementation of their algorithms. The normal XNU build still selects
the original C/C++/assembly. None of these files or architectures is a verified
kernel replacement. `components.json` is the source-gate/link contract, not a
completion score; `native_kernel_targets` is intentionally empty.

## Entry points

From the XNU source root, with Rust, Cargo, Clang, LLVM binutils and LLD on PATH:

```sh
make rust-inventory
make rust-candidate-test
make rust-candidate RUST_TARGET=x86_64-unknown-none
make rust-candidate RUST_TARGET=aarch64-unknown-none-softfloat
# Isolated packed-pointer codegen audit, NOT an enabled tagging configuration:
make rust-candidate RUST_TARGET=aarch64-unknown-none-softfloat RUST_TAGGED=1 \
  RUST_COMPONENTS=scheduler \
  RUST_OUTPUT="$PWD/rust-xnu/target/aggregate-arm64-tagged"
# Explicit subset; an incompatible/missing component is an error, never a skip:
make rust-candidate RUST_TARGET=x86_64-unknown-none RUST_COMPONENTS=inet
```

This workspace's installed toolchain can be selected with `../../with-rust`
in front of `make`; `CARGO_HOME="$PWD/../../cargo-home"` contains the offline
build-std dependencies. The tool does not install/download packages. It uses
bundled Rust source with `-Zbuild-std=core,compiler_builtins` and the supplied
compiler's `RUSTC_BOOTSTRAP=1` support. This experimental toolchain requirement
is itself an open native-release boundary. The supplied softfloat core emits
a known future-compatibility warning. Ambient `RUSTFLAGS`, encoded flags,
compiler wrappers and target overrides are rejected rather than silently mixed
with the audited recipe. Tagged candidates are restricted to the isolated
AArch64 scheduler ABI; do not combine tagging with bootargs or other gates.

`make rust-kernel` and native `make XNU_RUST_ENABLE=1` fail before any Apple SDK
bootstrap. There is **no approval flag or local verification bypass**. A later
review must change the native policy with actual evidence, not invent a success
file or disable a protection. Do not pass the historical source macros directly
to native builds: individual leaf adapters are not a complete target approval.

## What one build does

1. Validate every manifest crate, product feature, source and interface input.
   Enumerate logical production conditionals with Rust gate names once each and
   reject unregistered or stale source paths. Gates must test numeric 0/1, not
   just macro existence, because the candidate header defines disabled gates to 0.
   This covers already-gated callsites, **not**
   source paths with no Rust counterpart; the complete upstream ledger stays open.
2. Generate a private Cargo package under the output directory with only selected
   local rlib dependencies, default features off, and one shared abort-to-native
   `panic` handler from `runtime.rs`. Do not combine leaf `kernel/` staticlibs:
   those are standalone test fixtures with their own panic/core copies.
3. Build integer-only freestanding ELF candidates with no red zone, frame pointers,
   no auto-vectorization, no unwind tables, static relocation and AArch64 x18
   reserved, including rebuilt core/compiler_builtins. Never fake a float ABI by
   disabling required Apple target features. The stock target archive is an
   intermediate only: make a separate link input that excludes compiler_builtins
   objects, so its weak libc-named providers cannot silently replace native
   services. Scan that input before garbage collection for unregistered XNU
   exports and any definitions of native hooks or common kernel services.
4. Relocatably link **every selected C export as a root** and discard unreachable
   sections. Audit the resulting object, including reachable core code. Check all
   expected exports are strong ELF functions; match the exact named native hook
   set and allow only listed common external services. Reject unreviewed compiler
   helper references, FP/SIMD/SVE/SME/reserved-x18 use, undecoded instructions,
   unwind/TLS/dynamic-initializer sections and allocation/unwind/TLS runtime. One
   panic handler is required if its native panic boundary remains reachable.
5. For selected UTF/inet components, compile the actual changed C translation
   units using the existing worker's SDK-declaration shims, confirm their Rust
   references, and link them to this **same whole aggregate**. C allocator shim
   hooks remain unresolved and visible. This is not an authentic Apple-header TU
   compile. Other subsystems retain their separate exact-body/ABI tests; the
   aggregate does not claim their complete native TUs compile.
6. Write `audit.json` with exact source hashes, compiler/version/flags, exports,
   unresolved dependencies and concrete object hashes. `candidate-config.h`
   selects exactly the matching gates and rejects mismatched/unsupported ABI
   conditions. It is explicitly an isolated ELF harness header, not a production
   `config/MASTER` header. No executable or boot image is generated.

The generated `xnu-rust-candidate.o` is a checked **Rust-side dependency object**;
its unresolved kernel services are not stubbed. In particular, Rust's emitted
memory and `strlen` calls must be reviewed against the real Apple kernel
provider and execution context before activation. An allowed unresolved name
is not proof that the right implementation is present on every architecture.
`xnu-rust-with-callers.o` adds
the selected actual BSD C callers with documented declaration adaptations.
Neither is a native XNU link, and neither should be shipped or loaded.

## Component contract for the next worker

Add a manifest record only after its product inputs exist in the integration
checkout. Each record names:

- stable component name, normal rlib package and only product FFI features;
- every source gate and exact production source/header containing its conditionals;
  put additional bridge headers/includes without gate conditionals in `interfaces`;
- exact prefixed C exports (version ABI variants in their symbol names);
- exact unresolved native hook names, or none if immutable callback tables are used;
- architecture restriction and required original configuration values.

No worker should introduce a production panic handler, allocator, independent
core archive or exported unprefixed legacy definition without reconciling this
aggregate first. C/C++ continues to own authenticated storage, native object
layout, locks, allocator policies, entitlement/right checks, traps and all
unported control flow. A source gate's macro name is not a replacement claim.

For a registry refresh: start from the accepted integration tip, compare
gate/source changes and the worker's precise ABI handoff, then update or add
the component record. Reuse the existing component for additional exports and
hooks under its already-registered gate. Run its exact-source differential/ABI
tests, `make rust-inventory`, `make rust-candidate-test`, and both applicable
aggregate builds. Review the `audit.json` files for expected functions and exact
native hooks; retain the source commit, input fingerprint, and object hashes as
evidence. Only register landed code. Update hooks only after reviewing the
matching native declaration; do not wildcard runtime symbol names or weaken the
fail-closed audit for an unexplained reference.

## Architecture and security boundaries, all still open

| Variant | Current evidence / activation |
|---|---|
| Bare x86_64 ELF | Connected LP64 aggregate relocation/object checks only; ARM-only gates reported disabled |
| Bare AArch64 softfloat ELF | All applicable gates in the ordinary build; scheduler-only tagged codegen check; no native kernel execution |
| Apple x86_64 and ordinary ARM64 | Prior workers have Mach-O leaf codegen/ABI excerpts; stock Rust Darwin targets are user-space targets, **not approved kernel targets** |
| ARM64e / authenticated callbacks | Rejected; real PAC/ABI/compiler integration not verified |
| PPL / SPTM / protected text | Rejected; no protection or linker policy may be disabled to enable Rust |
| Native memory tagging / sanitizers / coverage | Rejected; isolated tagged symbol/layout evidence is not runtime approval |
| x86_64h | Not silently treated as ordinary x86_64; specialization/dispatch unverified |
| Historical ARM/i386/arm64_32 and non-LP64 | Not omitted from scope; no verified aggregate ABI or product input, rejected |
| XNU DEBUG / DEVELOPMENT / RELEASE and machines | No actual Apple SDK/KDK full native build/link verified in this environment |

Other open boundaries: actual native C/C++ headers and all whole translation
units, linker section placement and image construction, relocation policy,
loader/kernelcache, compiler runtime availability, stack bounds, object/layout
and callback ABI on Apple, scheduler/interrupt/exception context, concurrency,
performance, hardware memory ordering and boot/security regressions. Public
upstream source remains the reference, and unavailable proprietary input is not
replaced by a fabricated stub or declared complete.

## arm64e kernel target attempt (blocked)

`targets/arm64e-apple-xnu.json` requests Mach-O/Darwin arm64e, no red zone,
softfloat with NEON disabled, the small code model, abort panic, no unwind
tables, static relocation and no TLS. It retains `arm64e-apple-macosx` and
`os = "macos"`. This is an **unaccepted target experiment**, not evidence
that custom softfloat matches Apple's native C ABI. The probe explicitly uses
`-Zbranch-protection=pac-ret,b-key`, reserves x18 and rebuilds both sysroot
crates with `-Zbuild-std=core,compiler_builtins`.

```sh
make rust-ptrauth-check   # expected failure: direct signed callback boundaries
make rust-arm64e-check   # genuine aggregate staticlib attempt; expected failure
```

The original hard-float experiment failed on the mandatory NEON feature. The
softfloat spec parses and rebuilds `core` and `compiler_builtins` on the
supplied rustc 1.97. Its AArch64 backend rejects `-Ccode-model=kernel` on
actual code generation, even though the generic option list prints `kernel`.
The full aggregate still exits 101: eight selected crates fail their existing
Apple AArch64 PAC callback guards. No aggregate staticlib was emitted.

The driver rejects FP source types before Cargo, including Rust aliases,
callback types and record fields and registered C/C++ bridge header float
types. This conservative policy covers local product Rust sources and checked
headers, not generated/native ASTs or sysroot FFI. It disassembles the actual
Mach-O prerequisite rlibs and a separate two-function integer-only object;
neither replaces the missing aggregate. The object audit rejects missing
decoded byte coverage, FP/SIMD/x18 operands, unwind/TLS/init sections, below-SP
operands, and LR-saving blocks that fail the strict `PACIBSP`/`RETAB` policy.
The real integer object passes; other emitted blocks fail the exact opcode
policy, including non-returning functions and cases with `AUTIBSP; RET` or
authenticated tail exits. These patterns are not all unsigned returns. The
audit is symbol-local, not a control-flow or complete PAC ABI proof.

Each attempt has a fresh `target/arm64e-probe/run-*` directory with its exact
commands, logs, artifacts, disassembly and `result.json`. The top-level
`target/arm64e-probe/result.json` points to the recorded run. The driver never
creates a native activation config, C shim stubs, kernel image or success waiver.
The original hard-float evidence is retained in `verification/arm64e/`; new
evidence is in `verification/arm64e-softfloat/`.

[PTRAUTH.md](PTRAUTH.md) lists every identified Rust callback field/type and the
inspected native signed-data C boundaries. There are 170 callback declarations
or stored aliases in 12 source modules (166 in aggregate-relevant modules).
The named C call-thunk migration and complete native signed-data AST/alias
inventory remain open blockers. Both the aggregate and callback modules now
reject Apple AArch64 at compile time. The broader cfg is intentional: arm64e
does not have a distinct stable `target_arch`/`target_abi` value. The textual
tripwire is not a proof that hidden pointer-offset accesses cannot exist.

`make rust-candidate-test` includes real-compiler negative tests for the new
guard and tests preventing the probe from silently relaxing ABI/protection
requirements. Existing ELF checks remain isolated regressions, never substitutes
for the blocked arm64e kernel build.
