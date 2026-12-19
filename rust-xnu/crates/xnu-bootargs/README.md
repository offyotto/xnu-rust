# Platform boot-input candidate

This checkpoint connects the existing XNU platform boot-input entry points to
an allocation-free `no_std` Rust implementation. **It is not a complete platform
rewrite, native kernel replacement, or bootable XNU.** Original C remains the
default under `CONFIG_XNU_RUST_BOOTARGS=0`; no shipping configuration enables it.

## Connected source paths

`pexpert/i386/pe_bootargs.c` and `pexpert/arm/pe_bootargs.c` retain their original
`boot_args.CommandLine` accessor and `PE_state` ownership. The existing public
`PE_parse_boot_argn` and `PE_parse_boot_arg_str` entries enter the Rust parser
through `PE_parse_boot_argn_internal`. `PE_boot_arg_uint64_eq` uses that same
entry. Their callers and the architecture's storage layout are not changed.

Under the gate, the six original static lexical/copy/numeric helper bodies are
not compiled. Rust performs the matching, numeric conversion and output writes,
not a copied helper sitting beside an unchanged parser. `get_range_bounds` and
`PE_get_default` also enter Rust through their original C public symbols.

Default-property lookup retains the real native services: SecureDT looks up
`/defaults`, validates the requested property, and supplies its data. Rust checks
the supplied size and copies exactly that extent. Only absence of the defaults
node falls back to `IODTGetDefault`. A missing property or oversized value must
not trigger that fallback. These services are never replaced by test stubs in
the candidate relocation/object audit. The C constant-return
`PE_imgsrc_mount_supported` and original XNUPOST test driver remain native.

`source-map.tsv` distinguishes bodies, wrappers, native dependencies and gates.
`domain-inventory.tsv` retains 481 pinned paths under pexpert and the ARM/ARM64,
i386/x86_64, machine and Mach architecture interfaces. Other owners' candidates
are not re-ported or declared complete. The global upstream ledger still owns
all paths outside this domain snapshot.

## Behavioral and ABI contract

- Three prefixed C exports, declared by `pexpert/pexpert/rust_bootargs.h`; no
  legacy/public symbols are redefined in Rust. No allocator, TLS, global parser
  state, panic handler or independent runtime is introduced by this crate.
- The only shared structure is a 24-byte, alignment-8 native callback table,
  with function pointers at offsets 0/8/16. C/C++ and Rust assert its layout.
  DT entries are opaque pointers; Rust never interprets their layout.
- Boolean arguments stop on their first match; ordinary value arguments retain
  the original repeated-match precedence. Space/tab/NUL are separators, not all
  Unicode or ASCII whitespace. A space before `=` keeps the original skip rule.
- Decimal, octal, lowercase `0x`/`0b`, signed values, empty-base forms and K/M/G
  suffix behavior match the pinned C. Accumulation/multiplication wraps at u64.
  Numeric widths 1/2/3/4/8 and the default four-byte width are preserved. The
  three-byte case preserves the fourth byte in caller storage.
- Legacy buffer rules are retained rather than silently redesigned: a forced
  boolean/bare string is `1` plus NUL; underscore names use the actual native
  `max(17,max_len)` rule; x86's `max_len=-1` copies a complete string value.
  Non-x86 rejects -1, and length zero reports presence without output access.
  Callers must provide the native-required capacity, not assume every branch
  interprets the length identically. Test buffers satisfy that contract.
- Lower range output is updated even if the underscore or upper bound fails.
  Null arguments leave outputs untouched; lower/upper may alias and retain the
  original final-write order. Reversed ranges are not silently reordered.
- Input strings must be immutable/readable and NUL-terminated, outputs must be
  live and disjoint from those strings. Data after the first NUL is not a parser
  contract. No equivalence is claimed for malformed storage, out-of-string reads,
  uninitialized C values or other undefined native behavior. A complete native
  caller-capacity/boot-buffer audit remains an activation requirement.

## Target and activation boundaries

`component.json` is the exact handoff contract for the shared aggregate owner.
It is not a second production build manifest. The local target test reuses the
shared aggregate runtime and object audit, with this one crate as a fixture;
whole-workspace aggregate registration/replay is the build owner's follow-up.
Do not force-load a fixture static archive or enable a macro as a substitute
for native target/link approval.

| Variant | Evidence / remaining gate |
|---|---|
| Bare x86_64 | Actual original-entry C and reachable Rust object audited; target instruction parity |
| Bare AArch64 softfloat | Same, including reserved x18 and disabled FP/SIMD in emulator |
| Apple x86_64 / ARM64 | Mach-O leaf and C/C++ ABI codegen only; stock Darwin Rust targets are not kernel-approved |
| x86_64h | Explicit rejection; specialization remains native/unverified |
| ARM64e / PAC, PPL, SPTM | Explicit rejection; authenticated callbacks and protected placement remain open |
| Native tagging / sanitizer / coverage configs | Explicit rejection; host ASan testing is not native configuration approval |
| i386 / ARM32 / arm64_32 / big-endian | Explicit non-LP64/architecture rejection; original paths remain in the ledger |
| DEBUG / DEVELOPMENT / RELEASE machines | No authentic Apple SDK/KDK full-TU build, native link or hardware boot verified |

No boot policy, fuse, firmware trust, protection setting, MMU/TLB, exception,
context-switch, interrupt or hardware action is changed. Worker19's ARM64
fault/aperture/geometry candidate remains independent and is reused unchanged.
The original ARM64 boot header references nonpublic `iBoot/boot_args_abi.h`;
no surrogate firmware ABI is invented. Native boot storage, driver/device-tree
lifecycle, authenticated callbacks, linker placement, compiler/runtime release
qualification, kernelcache, SMP, hardware and performance checks remain open.

## Reproducible checks

From the XNU worktree with this workspace's `../../with-rust` helper:

```sh
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bootargs --no-default-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bootargs --all-features
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml -p xnu-bootargs --all-features --release
../../with-rust cargo clippy --manifest-path rust-xnu/Cargo.toml -p xnu-bootargs --all-targets --all-features -- -D warnings
../../with-rust cargo fmt --manifest-path rust-xnu/Cargo.toml -p xnu-bootargs --check
```

Native reference tests compile the pinned upstream file and the actual current
file with the gate off/on, for both architecture selection branches. Only SDK
headers/declarations and test symbol names are substituted. Tests enter public
C functions, not reconstructed lookalike parsers. Four independent behavior
tests and five differential suites cover 180,000 seeded parser/numeric inputs,
20,000 seeded ranges plus edge cases, and 5,632 default-service scenarios,
including output guards, aliasing, callback order, return values and error paths.

```sh
for target in x86_64-unknown-none aarch64-unknown-none-softfloat \
              x86_64-apple-darwin aarch64-apple-darwin; do
  CARGO_HOME="$PWD/../../cargo-home" ../../with-rust python3 \
    rust-xnu/crates/xnu-bootargs/tools/check_codegen.py "$target"
done
# Requires existing Unicorn 2.1.4 on PYTHONPATH (this workspace: /tmp/xnu05-emulator).
for target in x86_64-unknown-none aarch64-unknown-none-softfloat; do
  PYTHONPATH=/tmp/xnu05-emulator ../../with-rust python3 \
    rust-xnu/crates/xnu-bootargs/tools/run_target.py "$target"
done
```

The ELF audit roots all three Rust exports and all six native public C entries.
It checks actual architecture, register use, red zone, runtime dependencies,
unwind/TLS sections and original-entry references. Only the four actual native
services remain unresolved. C/C++ ABI callsites compile on all four targets;
protected/specialized/32-bit selections fail via the intended header guard.
Unicorn compares pinned C, gate-off C and gate-on C-to-Rust: 8,401 calls per
architecture, including callback behavior and callee-saved/SP preservation.
The emulator contains clearly labeled fixture services, never kernel services.

```sh
ASAN_OPTIONS=detect_leaks=0 \
CC="$PWD/rust-xnu/crates/xnu-bootargs/tools/clang_asan.sh" \
RUSTC_BOOTSTRAP=1 RUSTFLAGS='-Zsanitizer=address' \
../../with-rust cargo test --manifest-path rust-xnu/Cargo.toml \
  --target-dir rust-xnu/target/bootargs-asan --target x86_64-unknown-linux-gnu \
  -p xnu-bootargs --all-features
```

Both the original C fixtures and Rust are address-instrumented. LeakSanitizer
cannot run under this host's ptrace environment; only leak detection is off.
The allocation-free product is not marked sanitizer-kernel-ready. The bundled
softfloat Rust core's existing future-compatibility warning remains disclosed.
Small committed `verification/*.json` records object/source hashes and results.
Generated objects, native fixture sources and disassemblies stay under target/.
