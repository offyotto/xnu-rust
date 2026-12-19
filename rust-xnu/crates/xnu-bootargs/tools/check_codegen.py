#!/usr/bin/env python3
"""Concrete object and original-entry ABI checks. Not a native XNU activation.
ELF fixtures reuse the existing aggregate's runtime and strict object audit;
they do NOT register/approve a component in the owner's shared manifest.
"""
from pathlib import Path
import hashlib
import json
import os
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parents[1]
ROOT = HERE.parents[2]
sys.path.insert(0, str(ROOT / "rust-xnu/tools"))
import aggregate as shared

TARGETS = {**shared.ELF_TARGETS, "aarch64-apple-darwin": "arm64-apple-macos11", "x86_64-apple-darwin": "x86_64-apple-macos11"}
PUBLIC = ["PE_parse_boot_argn", "PE_parse_boot_arg_str", "PE_boot_arg_uint64_eq", "get_range_bounds", "PE_get_default", "PE_imgsrc_mount_supported"]
NATIVE = {"PE_boot_args", "SecureDTLookupEntry", "SecureDTGetProperty", "IODTGetDefault"}
run = shared.run

def flags_for(target):
    flags = ["-Cpanic=abort", "-Cno-redzone=yes", "-Cforce-frame-pointers=yes", "-Ccodegen-units=1", "-Cforce-unwind-tables=no", "-Cno-vectorize-loops", "-Cno-vectorize-slp", "-Crelocation-model=static"]
    if target.startswith("aarch64"):
        flags += ["-Zfixed-x18"]
    return flags

def compile_flags(target):
    return ["--target=" + TARGETS[target], "-std=c11", "-O2", "-ffreestanding", "-fno-builtin", "-fno-stack-protector", "-fno-unwind-tables", "-fno-asynchronous-unwind-tables", "-ffunction-sections", "-fdata-sections", "-fno-omit-frame-pointer", "-mno-red-zone", "-mgeneral-regs-only", *(["-ffixed-x18"] if target.startswith("aarch64") else []), "-Wall", "-Wextra", "-Werror", "-Wno-unused-function", "-fno-strict-aliasing", "-I" + str(ROOT / "pexpert")]

def body():
    text = (ROOT / "pexpert/gen/bootargs.c").read_text()
    return re.sub(r"^#include <pexpert/(pexpert|device_tree)\.h>\n", "", text, flags=re.M)

def reject_protected(flags, out):
    flags = [f for f in flags if f.startswith(("--target=", "-I"))] + ["-std=c11", "-ffreestanding"]
    for variant, extra in [("ppl", ["-DXNU_MONITOR=1"]), ("sptm", ["-DCONFIG_SPTM=1"]), ("tagged", ["-DCONFIG_KERNEL_TAGGING=1"]), ("kasan", ["-DKASAN=1"]), ("x86_64h", ["--target=x86_64h-apple-macos11"]), ("arm64e", ["--target=arm64e-apple-macos11"]), ("i386", ["--target=i386-unknown-none", "-U__LP64__"]), ("arm32", ["--target=armv7-none-eabi", "-U__LP64__"])]:
        result = subprocess.run(["clang", *flags, *extra, "-DCONFIG_XNU_RUST_BOOTARGS=1", "-c", HERE / "tests/abi_caller.c", "-o", out / "rejected.o"], capture_output=True, text=True)
        (out / f"reject-{variant}.log").write_text(result.stdout + result.stderr)
        assert result.returncode != 0 and "integration is not verified" in result.stderr, (variant, result.stderr)

def main(target):
    assert target in TARGETS, "unsupported candidate target"
    for key in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"):
        assert not os.environ.get(key), f"Unset unreviewed override {key}"
    out = ROOT / "rust-xnu/target/bootargs-codegen" / target
    out.mkdir(parents=True, exist_ok=True)
    component = json.loads((HERE / "component.json").read_text())
    expected = component["exports"]
    flags = flags_for(target)
    env = dict(os.environ, RUSTC_BOOTSTRAP="1", CARGO_ENCODED_RUSTFLAGS="\x1f".join(flags), CARGO_INCREMENTAL="0")
    env["CARGO_TARGET_DIR"] = str(ROOT / "rust-xnu/target/bootargs-target-cache")
    if target in shared.ELF_TARGETS:
        shared.generate_project([component], out / "fixture-project", False)
        run(["cargo", "build", "--manifest-path", out / "fixture-project/Cargo.toml", "--release", "--target", target, "-Zbuild-std=core,compiler_builtins", "--offline"], env=env)
        archive = Path(env["CARGO_TARGET_DIR"]) / target / "release/libxnu_kernel_aggregate.a"
        rust_obj = out / "bootargs.o"
        run(["ld.lld", "-r", "--gc-sections", *[f"--undefined={n}" for n in expected], archive, "-o", rust_obj])
        report = shared.audit_object(rust_obj, expected, {"panic", "memcpy", "memset", "memcmp", "bcmp"}, target)
    else:
        rust_obj = out / "bootargs.o"
        run(["cargo", "rustc", "--manifest-path", ROOT / "rust-xnu/Cargo.toml", "-p", "xnu-bootargs", "--no-default-features", "--release", "--target", target, "-Zbuild-std=core,compiler_builtins", "--offline", "--", f"--emit=obj={rust_obj}"], env=env)
        defined, undefined = shared.symbol_table(rust_obj)
        assert {"_" + name for name in expected} <= defined
        listing = shared.output(["llvm-objdump", "--disassemble", "--no-show-raw-insn", rust_obj])
        register_pattern = r"\b(?:[vqdshbzp][0-9]+|za|x18|w18|fpcr|fpsr)\b" if target.startswith("aarch64") else r"%[xyzt]mm\d+|%mm\d+|%st\b"
        for line in listing.splitlines():
            if re.match(r"\s*[0-9a-f]+:\s", line):
                assert not re.search(register_pattern, line.split(":", 1)[1]), line
        report = {"exports_verified": len(expected), "unresolved_leaf_dependencies": sorted(undefined), "native_kernel_verified": False, "status": "MachO_leaf_only_no_runtime_or_native_link_approval"}
    cflags = compile_flags(target)
    for mode in ["c", "cpp"]:
        compiler = "clang" if mode == "c" else "clang++"
        language = [] if mode == "c" else ["-x", "c++", "-std=c++17"]
        run([compiler, *cflags, *language, "-DCONFIG_XNU_RUST_BOOTARGS=1", "-c", HERE / "tests/abi_caller.c", "-o", out / f"abi-{mode}.o"])
    # Actual full source with declaration-only SDK substitution, original public
    # symbol names and no service stubs. Every native entry remains an audit root.
    source = out / "bootargs-native.c"
    source.write_text((HERE / "tests/target_prelude.h").read_text() + "\n" + body())
    native = out / "bootargs-native.o"
    run(["clang", *cflags, "-DCONFIG_XNU_RUST_BOOTARGS=1", "-c", source, "-o", native])
    _, undefined = shared.symbol_table(native)
    prefix = "" if target in shared.ELF_TARGETS else "_"
    assert {prefix + name for name in expected} <= undefined, "not all original paths enter Rust"
    if target in shared.ELF_TARGETS:
        combined = out / "bootargs-with-native.o"
        run(["ld.lld", "-r", "--gc-sections", *[f"--undefined={n}" for n in [*expected, *PUBLIC, "xnu27_abi_caller"]], native, rust_obj, out / "abi-c.o", "-o", combined])
        report["actual_native_entry_audit"] = shared.audit_object(combined, [*expected, *PUBLIC, "xnu27_abi_caller"], NATIVE | {"panic", "memcpy", "memset", "memcmp", "bcmp"}, target)
    reject_protected(cflags, out)
    hashes = {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in [ROOT / "pexpert/gen/bootargs.c", ROOT / "pexpert/pexpert/rust_bootargs.h", ROOT / "rust-xnu/kernel/runtime.rs", *sorted((HERE / "src").glob("*.rs"))]}
    report.update(target=target, flags=flags, source_hashes=hashes, rustc=shared.output(["rustc", "--version"]).strip(), clang=shared.output(["clang", "--version"]).splitlines()[0], object_sha256=hashlib.sha256(rust_obj.read_bytes()).hexdigest(), native_sha256=hashlib.sha256(native.read_bytes()).hexdigest(), sdk_declarations="explicit_test_shims", kernel_boot_or_apple_sdk_link=False)
    (out / "audit.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps(report, indent=2))

if __name__ == "__main__":
    main(sys.argv[1])
