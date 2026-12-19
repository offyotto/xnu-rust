#!/usr/bin/env python3
"""Fail-closed and concrete-object regression tests; no Apple SDK assumed."""
import copy
import importlib.util
from pathlib import Path
import subprocess
import tempfile
import unittest

HERE = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("aggregate", HERE / "aggregate.py")
a = importlib.util.module_from_spec(spec)
spec.loader.exec_module(a)


class AggregateContract(unittest.TestCase):
    def setUp(self):
        self.manifest = a.load_manifest()
        self.directory = tempfile.TemporaryDirectory(prefix="xnu-aggregate-test-")
        self.out = Path(self.directory.name)

    def tearDown(self):
        self.directory.cleanup()

    def test_inventory_is_complete(self):
        rows = a.inventory(self.manifest)
        self.assertGreaterEqual(len(rows), len(self.manifest["components"]))
        self.assertEqual(len(rows), len(set(rows)))
        modified = copy.deepcopy(self.manifest)
        modified["components"].pop()
        with self.assertRaisesRegex(ValueError, "Unregistered"):
            a.inventory(modified)
        modified = copy.deepcopy(self.manifest)
        modified["components"][0]["sources"] = []
        with self.assertRaisesRegex(ValueError, "source path"):
            a.inventory(modified)
        modified = copy.deepcopy(self.manifest)
        modified["components"][0]["sources"].append("bsd/kern/kern_proc.c")
        with self.assertRaisesRegex(ValueError, "no matching numeric conditions"):
            a.inventory(modified)

    def test_inventory_logical_line_and_numeric_gate_rules(self):
        source = ("/*\n#if XNU_RUST_NOT_A_GATE\n*/\n"
                  "#ifndef XNU_RUST_DEFAULT\n#define XNU_RUST_DEFAULT 0\n#endif\n"
                  "#if defined(XNU_RUST_REAL) && \\\n XNU_RUST_REAL\n#endif\n")
        self.assertEqual(list(a.gate_conditionals("fixture.h", source)), [(7, "XNU_RUST_REAL")])
        self.assertEqual(list(a.gate_conditionals("fixture.h", "#ifndef XNU_RUST_FIXTURE_H\n#define XNU_RUST_FIXTURE_H\n#endif")), [])
        self.assertEqual(list(a.gate_conditionals("fixture.h", '#if XNU_RUST_PROTECTED_ABI\n#error "unsupported"\n#endif')), [])
        with self.assertRaisesRegex(ValueError, "must reject"):
            list(a.gate_conditionals("fixture.h", "#if XNU_RUST_PROTECTED_ABI\nint entry;\n#endif"))
        for bad in ("#ifdef XNU_RUST_REAL", "#if defined(XNU_RUST_REAL)", "#elifndef XNU_RUST_REAL"):
            with self.assertRaisesRegex(ValueError, "numeric value"):
                list(a.gate_conditionals("fixture.h", bad))

    def test_product_inputs_must_exist(self):
        for key, value, error in (("crate", "xnu-not-present", "missing product crate"),
                                  ("features", ["unavailable-ffi"], "absent product feature"),
                                  ("interfaces", ["bsd/not-present.h"], "missing production input"),
                                  ("architecture", "mach-o", "unknown candidate architecture")):
            modified = copy.deepcopy(self.manifest)
            modified["components"][0][key] = value
            with self.assertRaisesRegex(ValueError, error):
                a.validate_manifest(modified)

    def test_selection_is_explicit(self):
        with self.assertRaisesRegex(ValueError, "Unknown"):
            a.select(self.manifest, "missing", "x86_64-unknown-none", False)
        with self.assertRaisesRegex(ValueError, "incompatible"):
            a.select(self.manifest, "arm64-platform", "x86_64-unknown-none", False)
        for target in ("aarch64-apple-darwin", "aarch64-apple-ios", "arm64e-apple-darwin", "x86_64-apple-darwin", "i686-unknown-linux-gnu", "armv7-unknown-none", "x86_64h-apple-darwin"):
            with self.assertRaisesRegex(ValueError, "remain closed"):
                a.select(self.manifest, "all", target, False)
        with self.assertRaisesRegex(ValueError, "Tagged"):
            a.select(self.manifest, "all", "x86_64-unknown-none", True)
        with self.assertRaisesRegex(ValueError, "isolated AArch64"):
            a.select(self.manifest, "scheduler,bootargs", "aarch64-unknown-none-softfloat", True)
        self.assertEqual([c["name"] for c in a.select(self.manifest, "scheduler", "aarch64-unknown-none-softfloat", True)], ["scheduler"])

    def test_generated_config_rejects_unsupported_variants(self):
        for target, clang_target in a.ELF_TARGETS.items():
            selected = a.select(self.manifest, "all", target, False)
            header = self.out / "config.h"
            header.write_text(a.config_header(self.manifest, selected, target, False))
            command = ["clang", "--target=" + clang_target, "-x", "c", "-fsyntax-only", "-ffreestanding", "-DXNU_RUST_CANDIDATE_ONLY=1", "-DCONFIG_SCHED_TIMESHARE_CORE=1", "-include", str(header), "-"]
            def compile(extra=()):
                return subprocess.run([*command, *extra], input="int xnu_abi_check;\n", text=True, capture_output=True)
            self.assertEqual(compile().returncode, 0)
            for extra in (("-UKERNEL", "-DKERNEL=1"), ("-DKERNEL_PRIVATE=1",), ("-D__APPLE__=1",), ("-D__arm64e__=1",), ("-D__x86_64h__=1",), ("-DXNU_MONITOR=1",), ("-DCONFIG_SPTM=1",), ("-DXNU_RUST_PROTECTED_ABI=1",), ("-DCONFIG_KERNEL_TAGGING=1",), ("-DKASAN=1",), ("-DKCSAN=1",), ("-DUBSAN=1",), ("-DKCOV=1",), ("-U__LP64__",), ("-UXNU_RUST_CANDIDATE_ONLY",), ("-UCONFIG_SCHED_TIMESHARE_CORE",), ("-DXNU_RUST_INET=0",)):
                result = compile(extra)
                self.assertNotEqual(result.returncode, 0, (target, extra, result.stderr))
                self.assertIn("error:", result.stderr)
            for triple in ("arm64e-apple-macos11", "x86_64-apple-macos11"):
                result = compile(("--target=" + triple,))
                self.assertNotEqual(result.returncode, 0, triple)
                self.assertIn("Native kernel/Apple activation", result.stderr)

    def test_mach_assert_contract(self):
        selected = a.select(self.manifest, "ipc-right", "x86_64-unknown-none", False)
        debug_hooks = {"xnu_ipc_right_port_valid", "xnu_ipc_right_pset_active"}
        self.assertTrue(debug_hooks.isdisjoint(a.required_native_hooks(selected, 0)))
        self.assertTrue(debug_hooks <= a.required_native_hooks(selected, 1))
        for value in (0, 1):
            header = self.out / "assert-config.h"
            header.write_text(a.config_header(self.manifest, selected, "x86_64-unknown-none", False, value))
            command = ["clang", "--target=x86_64-none-elf", "-x", "c", "-fsyntax-only", "-ffreestanding",
                       "-DXNU_RUST_CANDIDATE_ONLY=1", "-include", str(header), "-"]
            for actual in (value, 1 - value):
                result = subprocess.run([*command, "-DMACH_ASSERT=" + str(actual)], input="int probe;\n", text=True, capture_output=True)
                self.assertEqual(result.returncode == 0, actual == value)
                if actual != value:
                    self.assertIn("C/Rust MACH_ASSERT mismatch", result.stderr)

    def object(self, text, target="x86_64-none-elf", extra=()):
        source = self.out / "probe.c"
        source.write_text(text)
        obj = self.out / "probe.o"
        subprocess.run(["clang", "--target="+target, "-c", "-O2", "-ffreestanding", "-fno-stack-protector", "-fno-unwind-tables", "-fno-asynchronous-unwind-tables", *extra, str(source), "-o", str(obj)], check=True, capture_output=True)
        return obj

    def test_real_object_missing_and_unexpected_symbols(self):
        obj = self.object("extern void unwanted(void); void entry(void) { unwanted(); }")
        with self.assertRaisesRegex(ValueError, "Missing selected"):
            a.audit_object(obj, ["absent"], set(), "x86_64-unknown-none")
        with self.assertRaisesRegex(ValueError, "unresolved"):
            a.audit_object(obj, ["entry"], set(), "x86_64-unknown-none")
        with self.assertRaisesRegex(ValueError, "hook no longer referenced"):
            a.audit_object(obj, ["entry"], {"unwanted", "missing_hook"}, "x86_64-unknown-none", {"missing_hook"})

    def test_real_object_rejects_data_and_weak_exports(self):
        for source in ("int entry = 1;", "__attribute__((weak)) void entry(void) {}"):
            obj = self.object(source)
            with self.assertRaisesRegex(ValueError, "strong ELF function definition"):
                a.audit_object(obj, ["entry"], set(), "x86_64-unknown-none")

    def test_real_object_rejects_vector_and_reserved_registers(self):
        obj = self.object('void entry(void) { __asm__ volatile("pxor %xmm0, %xmm0"); }')
        with self.assertRaisesRegex(ValueError, "Forbidden FP"):
            a.audit_object(obj, ["entry"], set(), "x86_64-unknown-none")
        obj = self.object('void entry(void) { __asm__ volatile("mov x18, x0"); }', "aarch64-none-elf")
        with self.assertRaisesRegex(ValueError, "Forbidden FP"):
            a.audit_object(obj, ["entry"], set(), "aarch64-unknown-none-softfloat")

    def test_real_object_rejects_wrong_architecture_and_redzone(self):
        obj = self.object("void entry(void) {}")
        with self.assertRaisesRegex(ValueError, "format/architecture"):
            a.audit_object(obj, ["entry"], set(), "aarch64-unknown-none-softfloat")
        obj = self.object('void entry(void) { __asm__ volatile("movb $0, -1(%rsp)"); }')
        with self.assertRaisesRegex(ValueError, "Red-zone"):
            a.audit_object(obj, ["entry"], set(), "x86_64-unknown-none")
        obj = self.object('void entry(void) { __asm__ volatile("fldz"); }')
        with self.assertRaisesRegex(ValueError, "Forbidden FP"):
            a.audit_object(obj, ["entry"], set(), "x86_64-unknown-none")

    def test_real_object_rejects_unwind_and_tls(self):
        obj = self.object("void entry(void) {}", extra=("-funwind-tables",))
        with self.assertRaisesRegex(ValueError, "unwind or thread-local"):
            a.audit_object(obj, ["entry"], set(), "x86_64-unknown-none")

    def test_real_archive_retains_native_service_ownership(self):
        # Tiny real objects, solely for checking linker-input policy.
        provider = self.object("__attribute__((weak)) void service(void) {}")
        builtins = provider.rename(self.out / "compiler_builtins-test.o")
        user = self.object("extern void service(void); void xnu_entry(void) { service(); }")
        archive = self.out / "raw.a"
        filtered = self.out / "filtered.a"
        subprocess.run(["llvm-ar", "rcs", archive, builtins, user], check=True)
        original = archive.read_bytes()
        with self.assertRaisesRegex(ValueError, "Unregistered pre-link XNU exports"):
            a.prepare_link_input(archive, filtered, set(), {"service"})
        removed = a.prepare_link_input(archive, filtered, {"xnu_entry"}, {"service"})
        self.assertEqual(removed, [builtins.name])
        self.assertEqual(archive.read_bytes(), original)
        elf = self.out / "link.o"
        subprocess.run(["ld.lld", "-r", "--gc-sections", "--undefined=xnu_entry", filtered, "-o", elf], check=True)
        self.assertEqual(a.symbol_table(elf), ({"xnu_entry"}, {"service"}))
        copied_provider = self.object("void service(void) {}").rename(self.out / "unapproved.o")
        subprocess.run(["llvm-ar", "r", archive, copied_provider], check=True)
        with self.assertRaisesRegex(ValueError, "defines native kernel service"):
            a.prepare_link_input(archive, filtered, {"xnu_entry"}, {"service"})
        obj = self.object("_Thread_local int state; int entry(void) { return state; }")
        with self.assertRaisesRegex(ValueError, "unwind or thread-local"):
            a.audit_object(obj, ["entry"], set(), "x86_64-unknown-none")

    def test_native_make_is_closed(self):
        for args in (("rust-kernel",), ("XNU_RUST_ENABLE=1",), ("XNU_RUST_COMPONENTS=all",), ("rust-inventory", "all"), ("rust-candidate", "RUST_TAGGED=invalid")):
            result = subprocess.run(["make", "-C", str(a.ROOT), *args], capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0, args)
            self.assertNotIn("xcrun", result.stderr)


if __name__ == "__main__":
    unittest.main(verbosity=2)
