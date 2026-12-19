"""Relocatable ABI check of real BSD C callers against the shared Rust object.

Only absent SDK declarations/includes are adapted, as in xnu-bsd-abi's existing
check-targets.py. Algorithms and conditional callsites come from the worktree.
Allocator hooks are explicit test shims, not fake kernel implementations.
This is NOT an authentic Apple-header whole-TU compile, kernel link or boot.
"""
def no_platform_includes(text):
    return "\n".join(line for line in text.splitlines() if not line.startswith("#include <"))


def check(a, selected, target, out, tagging, expected, allowed, mach_assert=0):
    root = a.ROOT
    names = {c["name"] for c in selected}
    units = []
    native_entries = []
    sources = []
    if "utfconv" in names:
        crate = root / "rust-xnu/crates/xnu-bsd-abi"
        text = "#define PREFIX\n#define VARIANT 1\n"
        text += (crate / "tests/prelude.h").read_text() + "\n"
        text += no_platform_includes((root / "bsd/sys/utfconv.h").read_text()) + "\n"
        source = "bsd/vfs/vfs_utfconv.c"
        text += no_platform_includes((root / source).read_text())
        public = [s.removeprefix("xnu_rust_") for c in selected if c["name"] == "utfconv" for s in c["exports"]]
        units.append(("vfs_utfconv", text, root / "bsd/vfs", ["xnu_rust_" + s for s in public]))
        native_entries += public
        sources.append(source)
    if "inet" in names:
        prelude = """#include <stdint.h>
#include <stddef.h>
#include <limits.h>
extern size_t strlen(const char *);
extern void *memcpy(void *, const void *, size_t);
extern void *memset(void *, int, size_t);
extern char *strchr(const char *, int);
extern int snprintf(char *, size_t, const char *, ...);
""" + no_platform_includes((root / "rust-xnu/crates/xnu-inet/tests/reference_prelude.h").read_text())
        prelude = prelude.replace("reference_inet_", "inet_").replace("static inline size_t reference_strlcpy", "static inline __attribute__((unused)) size_t reference_strlcpy")
        for kind in ("aton", "ntoa", "ntop", "pton"):
            source = "libkern/net/inet_" + kind + ".c"
            text = prelude + "\n" + no_platform_includes((root / source).read_text())
            rust_entry = "xnu_rust_inet_" + ("ntoa_r" if kind == "ntoa" else kind)
            units.append(("inet_" + kind, text, root / "libkern/net", [rust_entry]))
            native_entries.append("inet_" + kind)
            sources.append(source)
        native_entries.append("inet_ntoa_r")
    if not units:
        return {"status": "no_selected_BSD_caller_check", "sources": []}
    caller_dir = out / "callers"
    caller_dir.mkdir(exist_ok=True)
    flags = ["-mgeneral-regs-only", "-ffixed-x18"] if target.startswith("aarch64") else ["-mno-red-zone", "-mgeneral-regs-only"]
    requirements = a.component_requirements(selected)
    objects = []
    for name, text, include, references in units:
        c = caller_dir / (name + ".c")
        obj = caller_dir / (name + ".o")
        c.write_text(text)
        a.run(["clang", "--target=" + a.ELF_TARGETS[target], "-ffreestanding", "-fno-builtin", "-fno-stack-protector", "-fno-unwind-tables", "-fno-asynchronous-unwind-tables", "-ffunction-sections", "-fdata-sections", "-std=c11", "-O2", "-Wall", "-Wextra", "-Werror", "-Wno-sign-compare", "-fno-strict-aliasing", *flags,
               "-DXNU_RUST_CANDIDATE_ONLY=1", f"-DCONFIG_KERNEL_TAGGING={int(tagging)}", *[f"-D{k}={v}" for k, v in requirements.items()], "-include", out / "candidate-config.h", "-I", include, "-c", c, "-o", obj])
        _, undefined = a.symbol_table(obj)
        if not set(references) <= undefined:
            a.fail(name + ": actual C callers do not reference selected Rust ABI")
        objects.append(obj)
    linked = out / "xnu-rust-with-callers.o"
    # All other selected Rust entries remain roots, so this is the SAME aggregate,
    # not a tiny ABI-only library with a separate panic or a partial link.
    a.run(["ld.lld", "-r", "--gc-sections", *[f"--undefined={s}" for s in [*expected, *native_entries]], *objects, out / "xnu-rust-candidate.o", "-o", linked])
    caller_allowed = allowed | {"bsd_harness_allocate", "bsd_harness_deallocate"}
    hooks = a.required_native_hooks(selected, mach_assert)
    result = a.audit_object(linked, [*expected, *native_entries], caller_allowed, target, hooks)
    result.update(status="actual_BSD_C_to_shared_aggregate_relocatable_link_not_SDK_kernel", sources=sources,
                  native_entries=native_entries, sdk_declarations="explicit_test_shims", allocator="unresolved_harness_hooks")
    return result
