#!/usr/bin/env python3
"""Build and audit the shared opt-in XNU Rust candidate, never a kernel image."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tomllib

import aggregate_callers

ROOT = Path(__file__).resolve().parents[2]
MANIFEST = ROOT / "rust-xnu/kernel/components.json"
ELF_TARGETS = {
    "aarch64-unknown-none-softfloat": "aarch64-none-elf",
    "x86_64-unknown-none": "x86_64-none-elf",
}
PRODUCTION_PATHS = ("bsd", "osfmk", "libkern", "libsa", "libkdd", "libsyscall", "iokit", "pexpert", "san", "security", "EXTERNAL_HEADERS", "config",
                    ":(glob)rust-xnu/crates/*/include/**")
GATE = re.compile(r"\b(?:CONFIG_XNU_RUST_\w+|CONFIG_RUST_\w+|XNU_USE_RUST_\w+|XNU_RUST_\w+)\b")
PP_CONDITION = re.compile(r"\s*#\s*(if|elif|ifdef|ifndef|elifdef|elifndef)\b(.*)")
PP_DEFINED = re.compile(r"\bdefined\s*(?:\(\s*\w+\s*\)|\w+)")
PP_LITERAL_OR_COMMENT = re.compile(r'''"(?:[^"\\]|\\.)*"|'(?:[^'\\]|\\.)*'|/\*.*?\*/|//[^\n]*''', re.S)
# This name is a rejection condition on the log allocator ABI, never a gate
# for enabling any Rust source. The shared header rejects it as well.
REJECTION_FLAGS = frozenset({"XNU_RUST_PROTECTED_ABI"})


def run(args, **kwargs):
    print("+", " ".join(map(str, args)), flush=True)
    return subprocess.run(list(map(str, args)), check=True, **kwargs)


def output(args):
    return subprocess.check_output(list(map(str, args)), text=True)


def fail(message):
    raise ValueError(message)


def load_manifest():
    manifest = json.loads(MANIFEST.read_text())
    validate_manifest(manifest)
    return manifest


def component_inputs(component):
    return component["sources"] + component.get("interfaces", [])


def validate_manifest(manifest):
    if manifest["schema"] != 1:
        fail("Unsupported component schema")
    if manifest["native_kernel_targets"]:
        fail("No native target approval is implemented")
    names, gates = set(), set()
    for component in manifest["components"]:
        name = component["name"]
        if name in names or not re.fullmatch(r"[a-z][a-z0-9-]*", name):
            fail("Duplicate or invalid component " + name)
        names.add(name)
        if component["status"] != "candidate_only":
            fail(name + ": no native kernel replacement is verified")
        if component["architecture"] not in ("lp64", "aarch64", "x86_64"):
            fail(name + ": unknown candidate architecture")
        if not component["gates"] or not component["sources"] or not component["exports"]:
            fail(name + ": missing gate, production source, or exported ABI")
        for gate in component["gates"]:
            if gate in gates or not GATE.fullmatch(gate):
                fail("Duplicate or invalid source gate " + gate)
            gates.add(gate)
        if not re.fullmatch(r"xnu-[a-z0-9-]+", component["crate"]):
            fail(name + ": invalid product crate name")
        crate = ROOT / "rust-xnu/crates" / component["crate"]
        if not (crate / "Cargo.toml").is_file():
            fail(f"{name}: missing product crate {crate}")
        cargo = tomllib.loads((crate / "Cargo.toml").read_text())
        if cargo["package"]["name"] != component["crate"]:
            fail(name + ": mismatched Cargo package")
        for feature in component["features"]:
            if feature not in cargo.get("features", {}):
                fail(name + ": absent product feature " + feature)
        if any("reference" in f or "oracle" in f or "integration" in f for f in component["features"]):
            fail(name + ": test-only feature forbidden in product")
        for source in component_inputs(component):
            if Path(source).is_absolute() or ".." in Path(source).parts or not (ROOT / source).is_file():
                fail(name + ": missing production input " + source)
        if not set(component.get("mach_assert_hooks", [])) <= set(component["hooks"]):
            fail(name + ": assertion-only hook absent from hook contract")
        for hook in component["hooks"]:
            if not re.fullmatch(r"[a-zA-Z_]\w*", hook):
                fail(name + ": invalid native hook name " + hook)


def gate_conditionals(source, text):
    """One row per numeric Rust gate per logical preprocessor conditional."""
    # Keep newlines for source locations; do not mistake string contents or
    # block/line comments for preprocessor directives or macro usages.
    text = PP_LITERAL_OR_COMMENT.sub(lambda m: " " + "\n" * m[0].count("\n"), text)
    lines = text.splitlines()
    first = next((i for i, line in enumerate(lines) if line.strip()), None)
    at = 0
    while at < len(lines):
        start = at
        line = lines[at]
        at += 1
        while line.endswith("\\") and at < len(lines):
            line = line[:-1] + lines[at]
            at += 1
        condition = PP_CONDITION.fullmatch(line)
        if condition is None:
            continue
        kind, expr = condition.groups()
        for gate in sorted(set(GATE.findall(expr))):
            if gate in REJECTION_FLAGS:
                if kind != "if" or at >= len(lines) or not re.match(r"\s*#\s*error\b", lines[at]):
                    fail(f"{source}:{start + 1}: {gate} must reject rather than select a candidate")
                continue
            if (kind == "ifndef" and start == first and Path(source).suffix in (".h", ".hpp")
                    and at < len(lines) and re.fullmatch(r"\s*#\s*define\s+" + gate + r"\s*", lines[at])):
                # An ordinary, valueless include guard is not a source gate.
                continue
            if kind == "ifndef" and at < len(lines) and re.fullmatch(r"\s*#\s*define\s+" + gate + r"\s+0\s*", lines[at]):
                # A conventional default-off definition isn't a callsite.
                continue
            if kind not in ("if", "elif") or gate not in GATE.findall(PP_DEFINED.sub("", expr)):
                fail(f"{source}:{start + 1}: {gate} must test a numeric value, not only existence")
            yield start + 1, gate


def inventory(manifest):
    """No source gate can silently disappear from the build contract."""
    owners = {gate: c for c in manifest["components"] for gate in c["gates"]}
    files = output(["git", "-C", ROOT, "ls-files", "-z", "--", *PRODUCTION_PATHS]).split("\0")
    rows = []
    for file in files:
        if not file or Path(file).suffix not in (".c", ".h", ".cpp", ".hpp", ".cc", ".cxx", ".S", ".s", ".inc"):
            continue
        for number, gate in gate_conditionals(file, (ROOT / file).read_text(errors="replace")):
            if gate not in owners:
                fail(f"Unregistered production gate {gate} in {file}:{number}")
            if file not in owners[gate]["sources"]:
                fail(f"Unregistered {gate} source path {file}:{number}")
            rows.append((file, number, gate, owners[gate]["name"]))
    missing = set(owners) - {r[2] for r in rows}
    if missing:
        fail("Manifest gates have no production callsites: " + ", ".join(sorted(missing)))
    unused = {(file, c["name"]) for c in manifest["components"] for file in c["sources"]} - {(r[0], r[3]) for r in rows}
    if unused:
        fail("Manifest sources have no matching numeric conditions: " + ", ".join(f"{name}:{file}" for file, name in sorted(unused)))
    return rows


def select(manifest, requested, target, tagging):
    if target not in ELF_TARGETS:
        fail("No approved candidate ABI for " + target + "; native Apple/arm64e/security targets remain closed")
    names = requested.split(",")
    if "all" in names:
        if names != ["all"]:
            fail("Use either all or a comma-separated component list")
        names = [c["name"] for c in manifest["components"] if c["architecture"] == "lp64" or target.startswith(c["architecture"])]
    if len(names) != len(set(names)) or not all(names):
        fail("Empty or duplicate component selection")
    by_name = {c["name"]: c for c in manifest["components"]}
    selected = []
    for name in names:
        if name not in by_name:
            fail("Unknown component " + name)
        component = by_name[name]
        if component["architecture"] != "lp64" and not target.startswith(component["architecture"]):
            fail(name + ": incompatible architecture, not silently omitted")
        selected.append(component)
    if tagging and (not target.startswith("aarch64") or names != ["scheduler"]):
        fail("Tagged pointer ABI requires an isolated AArch64 --components scheduler check; other tagged gates are unverified")
    return selected


def expected_symbols(selected, tagging):
    symbols = [s.replace("{tagging}", "tagged" if tagging else "untagged") for c in selected for s in c["exports"]]
    if len(symbols) != len(set(symbols)):
        fail("Duplicate exported ABI symbol")
    return sorted(symbols)


def component_requirements(selected):
    requirements = {}
    for component in selected:
        for macro, value in component["requires"].items():
            if macro in requirements and requirements[macro] != value:
                fail("Conflicting original configuration requirement for " + macro)
            requirements[macro] = value
    return requirements


def config_header(manifest, selected, target, tagging, mach_assert=0):
    enabled = {g for c in selected for g in c["gates"]}
    lines = ["/* Generated for an isolated ELF candidate audit. NOT a kernel config. */",
             "#ifndef XNU_RUST_GENERATED_CONFIG_H", "#define XNU_RUST_GENERATED_CONFIG_H",
             "#ifndef __has_feature", "#define __has_feature(x) 0", "#endif",
             "#if !defined(XNU_RUST_CANDIDATE_ONLY) || XNU_RUST_CANDIDATE_ONLY != 1",
             '#error "Candidate header cannot activate a native kernel"', "#endif",
             "#if defined(__APPLE__) || defined(KERNEL) || defined(KERNEL_PRIVATE)",
             '#error "Native kernel/Apple activation has no verified ABI and link approval"', "#endif",
             "#if !defined(__LP64__) || !__LP64__", '#error "Only LP64 candidate ABI is covered"', "#endif",
             "#if defined(__x86_64h__) || __BYTE_ORDER__ != __ORDER_LITTLE_ENDIAN__",
             '#error "Specialized x86_64h and non-little-endian ABI remain unverified"', "#endif",
             "#if defined(__arm64e__) || __has_feature(ptrauth_calls) || XNU_MONITOR || CONFIG_SPTM || XNU_RUST_PROTECTED_ABI",
             '#error "PAC/PPL/SPTM remain unverified; never disable protections to select Rust"', "#endif",
             "#if KASAN || KCSAN || UBSAN || KCOV || CONFIG_KCOV || __has_feature(address_sanitizer) || __has_feature(thread_sanitizer)",
             '#error "Instrumented configurations remain unverified"', "#endif"]
    architecture = "__aarch64__" if target.startswith("aarch64") else "__x86_64__"
    lines += [f"#if !defined({architecture})", '#error "C/Rust architecture selection mismatch"', "#endif"]
    lines += [f"#if CONFIG_KERNEL_TAGGING != {int(tagging)}", '#error "C/Rust packed pointer ABI mismatch"', "#endif"]
    lines += [f"#if defined(MACH_ASSERT) && MACH_ASSERT != {mach_assert}",
              '#error "C/Rust MACH_ASSERT mismatch"', "#endif",
              "#ifndef MACH_ASSERT", f"#define MACH_ASSERT {mach_assert}", "#endif"]
    requirements = component_requirements(selected)
    for macro, value in sorted(requirements.items()):
        lines += [f"#if !defined({macro}) || {macro} != {value}", f'#error "Required native condition {macro}={value} is absent"', "#endif"]
    for component in manifest["components"]:
        for gate in component["gates"]:
            value = int(gate in enabled)
            lines += [f"#if defined({gate}) && {gate} != {value}", f'#error "{gate} does not match linked aggregate"', "#endif", f"#ifndef {gate}", f"#define {gate} {value}", "#endif"]
    lines += ["#endif", ""]
    return "\n".join(lines)


def required_native_hooks(selected, mach_assert):
    return {hook for component in selected for hook in component["hooks"]
            if mach_assert or hook not in component.get("mach_assert_hooks", [])}


def generate_project(selected, directory, tagging):
    directory.mkdir(parents=True, exist_ok=True)
    deps = {}
    for component in selected:
        deps.setdefault(component["crate"], set()).update(component["features"])
    if tagging:
        deps["xnu-scheduler"].add("kernel-tagging")
    lines = ['[package]', 'name = "xnu-kernel-aggregate"', 'version = "0.1.0"', 'edition = "2024"',
             'publish = false', '[workspace]', '[lib]', 'crate-type = ["staticlib"]', 'path = "lib.rs"',
             '[profile.release]', 'panic = "abort"', 'codegen-units = 1', 'lto = false', '[dependencies]']
    for crate, features in sorted(deps.items()):
        path = ROOT / "rust-xnu/crates" / crate
        lines.append(f'{crate} = {{ path = {json.dumps(str(path))}, default-features = false, features = {json.dumps(sorted(features))} }}')
    (directory / "Cargo.toml").write_text("\n".join(lines) + "\n")
    runtime = (ROOT / "rust-xnu/kernel/runtime.rs").read_text()
    # Explicit crate references keep their public no_mangle exports in staticlib.
    runtime += "\n" + "\n".join(f"pub extern crate {c.replace('-', '_')};" for c in sorted(deps)) + "\n"
    (directory / "lib.rs").write_text(runtime)


def symbol_table(path):
    rows = output(["llvm-nm", "--format=posix", path]).splitlines()
    defined, undefined = set(), set()
    for line in rows:
        parts = line.split()
        if len(parts) < 2 or len(parts[1]) != 1:
            continue
        name, kind = parts[:2]
        if kind in ("U", "w", "v"):
            undefined.add(name)
        elif kind.isupper():
            defined.add(name)
    return defined, undefined


def prepare_link_input(archive, link_archive, known_exports, kernel_services):
    # Rust's -none target supplies weak libc-named intrinsics even without an
    # explicit Cargo feature. Their inclusion silently binds kernel services
    # to a Rust fallback. Keep the stock archive as provenance only, and fail
    # on any required compiler helper instead of shipping an implicit provider.
    members = output(["llvm-ar", "t", archive]).splitlines()
    builtins = [m for m in members if m.startswith("compiler_builtins-")]
    if not builtins:
        fail("Cannot identify the expected stock compiler_builtins archive members")
    shutil.copyfile(archive, link_archive)
    run(["llvm-ar", "dD", link_archive, *builtins])
    remaining = output(["llvm-ar", "t", link_archive]).splitlines()
    if remaining != [m for m in members if m not in builtins]:
        fail("Archive member filtering changed more than the known compiler_builtins inputs")
    defined, _ = symbol_table(link_archive)
    # Check before GC so expanding an existing gate cannot silently leave a
    # newly exported XNU ABI out of the registry and the linked candidate.
    unexpected = {name for name in defined if name.startswith("xnu_")} - known_exports
    if unexpected:
        fail("Unregistered pre-link XNU exports: " + ", ".join(sorted(unexpected)))
    conflicts = defined & kernel_services
    if conflicts:
        fail("Rust archive defines native kernel service(s): " + ", ".join(sorted(conflicts)))
    return builtins


def audit_object(obj, expected, allowed, target, required_hooks=()):
    headers = output(["llvm-readobj", "--file-headers", obj])
    architecture = "aarch64" if target.startswith("aarch64") else "x86_64"
    if f"Arch: {architecture}\n" not in headers or "Type: Relocatable (0x1)" not in headers or "AddressSize: 64bit" not in headers:
        fail("Object format/architecture does not match selected ELF LP64 ABI")
    defined, undefined = symbol_table(obj)
    missing = set(expected) - defined
    unexpected = undefined - allowed
    if missing:
        fail("Missing selected C exports: " + ", ".join(sorted(missing)))
    if unexpected:
        fail("Unexpected unresolved runtime/ABI dependency: " + ", ".join(sorted(unexpected)))
    absent_hooks = set(required_hooks) - undefined
    if absent_hooks:
        fail("Declared native hook no longer referenced: " + ", ".join(sorted(absent_hooks)))
    # A named data/weak symbol cannot satisfy a declared C function entry.
    symbols = json.loads(output(["llvm-readobj", "--symbols", "--elf-output-style=JSON", obj]))[0]["Symbols"]
    global_functions = {
        row["Name"]["Name"] for item in symbols if (row := item["Symbol"])["Type"]["Name"] == "Function"
        and row["Binding"]["Name"] == "Global" and row["Section"]["Value"] != 0
    }
    nonfunctions = set(expected) - global_functions
    if nonfunctions:
        fail("C entry is not a strong ELF function definition: " + ", ".join(sorted(nonfunctions)))
    # This audits every reachable section, including core bodies, not only
    # filenames belonging to product crates. Compiler_builtins is excluded.
    listing = output(["llvm-objdump", "--disassemble", "--no-show-raw-insn", obj])
    for line in listing.splitlines():
        if not re.match(r"\s*[0-9a-f]+:\s", line):
            continue
        instruction = line.split(":", 1)[1]
        if "<unknown>" in instruction:
            fail("Undecoded instruction in reachable object: " + line)
        if target.startswith("aarch64"):
            forbidden = r"\b(?:[vqdshbzp][0-9]+|za|x18|w18|fpcr|fpsr|smstart|smstop)\b"
        else:
            forbidden = r"%[xyzt]mm\d+|%mm\d+|%st(?:\(|\b)|\b(?:ldmxcsr|stmxcsr|emms|femms|vzeroall|vzeroupper|tile[a-z]+|wait|fxsave\w*|fxrstor\w*|xsave\w*|xrstor\w*|f(?:ld|st|add|sub|mul|div|com|ucom|sqrt|abs|chs|sin|cos|tan|yl2|scale|prem|rnd|incstp|decstp|free|xch|init|clex|save|rstor|wait)\w*)\b"
        if target.startswith("x86_64") and re.search(r"-(?:0x)?[0-9a-f]+\(%rsp", instruction):
            fail("Red-zone memory operand below stack pointer: " + line)
        if re.search(forbidden, instruction):
            fail("Forbidden FP/SIMD/reserved-register use: " + line)
    sections = output(["llvm-readobj", "--sections", obj])
    if re.search(r"Name: (?:\.eh_frame|\.gcc_except_table|\.tdata|\.tbss|\.init_array|\.fini_array|\.ctors|\.dtors)(?:\b|\.)", sections):
        fail("Reachable object contains unwind or thread-local storage sections, or dynamic initializers")
    panic_handlers = [s for s in defined if "rust_begin_unwind" in s]
    if len(panic_handlers) > 1 or ("panic" in undefined and len(panic_handlers) != 1):
        fail("Expected one aggregate Rust panic boundary when reachable")
    all_names = defined | undefined
    if any(re.search(r"(?:_Unwind|rust_eh_personality|__rust_alloc|__rust_dealloc|__rust_realloc|__tls_get_addr)", s) for s in all_names):
        fail("Reachable object contains forbidden allocation/unwind/TLS runtime")
    return {"exports_verified": len(expected), "native_hooks_verified": len(required_hooks),
            "reachable_global_definitions": len(defined), "panic_handlers": len(panic_handlers),
            "unresolved_kernel_services": sorted(undefined), "disassembly_sha256": hashlib.sha256(listing.encode()).hexdigest()}


def file_hashes(selected):
    paths = {MANIFEST, *(ROOT / p for p in ("Makefile", "makedefs/MakeInc.rust", "rust-xnu/Makefile", "rust-xnu/kernel/runtime.rs"))}
    for c in selected:
        paths.update(ROOT / p for p in component_inputs(c))
    paths.update((ROOT / "rust-xnu/tools").glob("*.py"))
    paths.update((ROOT / "rust-xnu/build_support").glob("*.rs"))
    # Entire product workspace source/config input rather than only handpicked files.
    for p in (ROOT / "rust-xnu/crates").glob("*/**/*"):
        if p.is_file() and p.suffix in (".rs", ".toml", ".h", ".inc") and not any(x in p.parts for x in ("target", ".git")):
            paths.add(p)
    return {str(p.relative_to(ROOT)): hashlib.sha256(p.read_bytes()).hexdigest() for p in sorted(paths)}


def build(args, manifest):
    # Ambient target flags/configs can invalidate the contract or inject linked code.
    forbidden = [k for k in os.environ if (k in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER") or (k.startswith("CARGO_TARGET_") and k != "CARGO_TARGET_DIR") or k.startswith("CARGO_PROFILE_")) and os.environ[k]]
    if forbidden:
        fail("Unset unreviewed build environment: " + ", ".join(sorted(forbidden)))
    selected = select(manifest, args.components, args.target, args.tagged)
    gate_rows = inventory(manifest)
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=True)
    generate_project(selected, out / "project", args.tagged)
    (out / "candidate-config.h").write_text(config_header(manifest, selected, args.target, args.tagged, args.mach_assert))
    flags = ["-C", "panic=abort", "-C", "no-redzone=yes", "-C", "force-frame-pointers=yes", "-C", "codegen-units=1",
             "-C", "force-unwind-tables=no", "-C", "no-vectorize-loops", "-C", "no-vectorize-slp", "-C", "relocation-model=static"]
    if args.target.startswith("aarch64"):
        flags += ["-Zfixed-x18"]
    env = os.environ.copy()
    env.update(MACH_ASSERT=str(args.mach_assert), RUSTC_BOOTSTRAP="1", CARGO_ENCODED_RUSTFLAGS="\x1f".join(flags), CARGO_TARGET_DIR=str(out / "cargo"), CARGO_INCREMENTAL="0")
    run(["cargo", "build", "--manifest-path", out / "project/Cargo.toml", "--release", "--target", args.target,
         "-Zbuild-std=core,compiler_builtins", "--offline"], env=env)
    archive = out / "cargo" / args.target / "release/libxnu_kernel_aggregate.a"
    expected = expected_symbols(selected, args.tagged)
    known_exports = set(expected_symbols(manifest["components"], False)) | set(expected_symbols(manifest["components"], True))
    hooks = required_native_hooks(selected, args.mach_assert)
    allowed = set(manifest["external_kernel_services"]) | {s for c in selected for s in c["hooks"]}
    link_archive = out / "xnu-rust-link-input.a"
    omitted = prepare_link_input(archive, link_archive, known_exports, allowed)
    # Anchor every selected production ABI entry, discard only unreachable sections.
    # No C hook stub is supplied: real native services remain unresolved and visible.
    obj = out / "xnu-rust-candidate.o"
    run(["ld.lld", "-r", "--gc-sections", *[f"--undefined={s}" for s in expected], link_archive, "-o", obj])
    report = audit_object(obj, expected, allowed, args.target, hooks)
    defined, _ = symbol_table(obj)
    if defined & known_exports != set(expected):
        fail("Unselected or wrong-variant public exports survived the aggregate link")
    report["native_caller_check"] = aggregate_callers.check(sys.modules[__name__], selected, args.target, out, args.tagged, expected, allowed, args.mach_assert)
    disabled = [c["name"] for c in manifest["components"] if c not in selected]
    report.update(schema=1, status="candidate_object_audited_not_kernel_linked", target=args.target,
                  components=[c["name"] for c in selected], disabled_components=disabled, tagged=args.tagged, mach_assert=args.mach_assert,
                  production_gate_conditionals=len(gate_rows), expected_native_hooks=sorted(hooks),
                  native_kernel_verified=False, rustc=output(["rustc", "--version", "--verbose"]),
                  clang=output(["clang", "--version"]).splitlines()[0], linker=output(["ld.lld", "--version"]).strip(),
                  flags=flags, source_commit=output(["git", "-C", ROOT, "rev-parse", "HEAD"]).strip(),
                  source_hashes=file_hashes(selected), expected_exports=expected,
                  object_sha256=hashlib.sha256(obj.read_bytes()).hexdigest(),
                  archive_sha256=hashlib.sha256(archive.read_bytes()).hexdigest(),
                  link_input_archive_sha256=hashlib.sha256(link_archive.read_bytes()).hexdigest(),
                  excluded_compiler_builtins_members=omitted)
    (out / "audit.json").write_text(json.dumps(report, indent=2) + "\n")
    print(json.dumps({k: v for k, v in report.items() if k not in ("source_hashes", "rustc", "flags", "expected_exports", "expected_native_hooks")}, indent=2))
    print("PASS: selected aggregate and all reachable Rust runtime code audited; not an Apple kernel link/boot")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    sub = parser.add_subparsers(dest="command", required=True)
    sub.add_parser("inventory", help="fail if a production gate/path lacks a component contract")
    native = sub.add_parser("native", help="fail closed; there is no verified native kernel target")
    native.add_argument("--target", default="unspecified")
    b = sub.add_parser("build", help="build, relocatably link and audit an isolated ELF candidate")
    b.add_argument("--target", required=True)
    b.add_argument("--components", default="all")
    b.add_argument("--tagged", action="store_true")
    b.add_argument("--mach-assert", type=int, choices=(0, 1), default=0,
                   help="native MACH_ASSERT value; independent of Rust debug/release")
    b.add_argument("--out", type=Path, required=True)
    args = parser.parse_args()
    manifest = load_manifest()
    if args.command == "native":
        fail("Native kernel activation rejected: no target has SDK/KDK ABI, PAC/PPL/SPTM, linker placement, hardware and boot validation. Keep original implementations; do not disable protections.")
    if args.command == "inventory":
        print("source\tline\tgate\tcomponent\tstate")
        for row in inventory(manifest):
            print("\t".join(map(str, row)) + "\tcandidate_disabled_by_default")
    else:
        build(args, manifest)


if __name__ == "__main__":
    try:
        main()
    except (ValueError, subprocess.CalledProcessError) as error:
        print("aggregate: " + str(error), file=sys.stderr)
        sys.exit(1)
