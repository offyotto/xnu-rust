#!/usr/bin/env python3
"""Positive/negative tests of the conservative boundary rejection, not PAC emulation."""
import copy
import json
from pathlib import Path
import subprocess
import tempfile
import unittest

import arm64e_audit
import arm64e_probe
import ptrauth_guard as p


class PtrauthBoundary(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.report = p.inventory()

    def test_multiline_fields_aliases_and_stored_copies(self):
        code = '''pub type Callback = unsafe extern "C" fn(u32);
struct Table {
    handler: Option<unsafe extern "C" fn(u32)>,
    other:
       unsafe extern "C" fn(),
    saved: Callback,
}
unsafe extern "C" { fn named_c_shim(x: *mut core::ffi::c_void); }
'''
        rows = p.rust_callbacks(code, 'fixture.rs')
        self.assertEqual([(r['owner'], r['name']) for r in rows],
                         [('<type alias>', 'Callback'), ('Table', 'handler'), ('Table', 'other'), ('Table', 'saved')])

    def test_optional_alias_and_explicit_cast_stay_blocked(self):
        code = """pub type Alloc = Option<unsafe extern "C" fn(u32)>;
struct Stream { alloc: Alloc, }
fn convert() { let _ = Some(f as unsafe extern "C" fn(u32)); }
"""
        rows = p.rust_callbacks(code, 'generated.rs')
        self.assertEqual([r['kind'] for r in rows],
                         ['function-pointer-type', 'function-pointer-cast', 'stored-function-pointer-alias'])
        self.assertEqual([r['name'] for r in rows], ['Alloc', '<explicit cast>', 'alloc'])
        self.assertTrue(all(not r['guarded'] for r in rows))
        with self.assertRaisesRegex(ValueError, '3 direct/unresolved'):
            p.require_c_shims({'callbacks': rows, 'native_protected_tokens': []})

    def test_unknown_function_pointer_spelling_fails_closed(self):
        with self.assertRaisesRegex(ValueError, 'unclassified'):
            p.rust_callbacks('fn f() { let _ = core::mem::size_of::<unsafe extern "C" fn()>(); }', 'unknown.rs')

    def test_comments_are_not_accesses(self):
        code = '// ie_object\n/* nested /* ie_object */ comment */\nfn f() {}'
        self.assertEqual(p.direct_native_tokens(code, 'fixture.rs', {'ie_object'}), [])
        self.assertEqual(p.direct_native_tokens('entry.ie_object = x;', 'fixture.rs', {'ie_object'})[0]['name'], 'ie_object')
        self.assertEqual(p.rust_callbacks('// type F = unsafe extern "C" fn();', 'fixture.rs'), [])

    def test_named_c_shim_only_is_not_a_callback_load(self):
        self.assertEqual(p.rust_callbacks('unsafe extern "C" { fn read_entry(p: *mut core::ffi::c_void); }', 'fixture.rs'), [])

    def test_every_current_callback_module_has_hard_rejection(self):
        self.assertEqual(len(self.report['callbacks']), 221)
        self.assertEqual(self.report['native_protected_tokens'], [])
        self.assertTrue(all(row['guarded'] for row in self.report['callbacks']))
        self.assertEqual(len({row['path'] for row in self.report['callbacks']}), 19)
        for row in self.report['callbacks']:
            self.assertIn(p.GUARD.strip(), (p.ROOT / row['path']).read_text())

    def test_new_unreviewed_callback_fails_guard(self):
        rows = p.rust_callbacks('struct New { f: unsafe extern "C" fn() }', 'new.rs')
        self.assertFalse(rows[0]['guarded'])
        with self.assertRaisesRegex(ValueError, 'C-owned'):
            p.require_c_shims({'callbacks': rows, 'native_protected_tokens': []})
        for spelling in ('extern fn()', 'unsafe extern "system" fn()', 'unsafe extern "C-unwind" fn()'):
            self.assertEqual(len(p.rust_callbacks('struct New { f: ' + spelling + ' }', 'new.rs')), 1)

    def test_empty_text_scan_never_opens_native_gate(self):
        with self.assertRaisesRegex(ValueError, 'certification absent'):
            p.require_c_shims({'callbacks': [], 'native_protected_tokens': []})

    def test_saved_inventory_matches_live_sources(self):
        saved = p.ROOT / 'rust-xnu/kernel/verification/arm64e/ptrauth-inventory.json'
        self.assertEqual(json.loads(saved.read_text()), self.report)

    def test_target_constraints_are_not_silently_relaxed(self):
        spec = json.loads(arm64e_probe.SPEC.read_text())
        arm64e_probe.validate_spec(spec)
        self.assertIn('-Zbranch-protection=pac-ret,b-key', arm64e_probe.FLAGS)
        for key, value in [('code-model', 'kernel'), ('binary-format', 'elf'), ('panic-strategy', 'unwind'),
                           ('disable-redzone', False), ('default-uwtable', True), ('rustc-abi', None),
                           ('abi', None), ('os', 'none'), ('llvm-floatabi', 'hard'),
                           ('features', '+v8.3a,+strict-align,+neon'),
                           ('features', spec['features'] + ',+neon'),
                           ('features', spec['features'] + ',-pauth')]:
            changed = copy.deepcopy(spec)
            changed[key] = value
            with self.assertRaises(ValueError):
                arm64e_probe.validate_spec(changed)

    def test_real_rustc_guard_rejects_apple_aarch64_even_without_callback(self):
        # no_core makes this a genuine compile-time gate test without requiring
        # target core artifacts or executing arm64e code. It is not ABI emulation.
        with tempfile.TemporaryDirectory() as temp:
            source = Path(temp) / 'guard.rs'
            source.write_text('#![feature(no_core)]\n#![no_core]\n' + p.GUARD)
            command = ['rustc', '--crate-type', 'rlib', '--target', 'arm64e-apple-darwin', str(source), '-o', str(Path(temp) / 'guard.rlib')]
            import os
            result = subprocess.run(command, env={**os.environ, 'RUSTC_BOOTSTRAP': '1'}, capture_output=True, text=True)
            self.assertNotEqual(result.returncode, 0)
            self.assertIn(p.GUARD_MESSAGE, result.stderr)
            self.assertFalse((Path(temp) / 'guard.rlib').exists())


class Arm64eMachineCode(unittest.TestCase):
    def inspect(self, instructions, extra_sections='', size=None):
        count = len(instructions) if size is None else size
        headers = f'''File: witness.o
Format: Mach-O arm64
Arch: aarch64
AddressSize: 64bit
MachHeader {{
  CpuSubType: CPU_SUBTYPE_ARM64E (0x2)
  FileType: Relocatable (0x1)
}}
Sections [
  Section {{
    Name: __text (0)
    Segment: __TEXT (0)
    Size: 0x{4*count:x}
    Attributes [ (0x800004)
      PureInstructions (0x800000)
    ]
  }}
{extra_sections}]
'''
        disasm = ('witness.o:\tfile format mach-o arm64\nDisassembly of section __TEXT,__text:\n'
                  '0000000000000000 <witness>:\n' + '\n'.join(f'{i * 4:x}:\t{x}' for i, x in enumerate(instructions)))
        return arm64e_audit.audit_listings(headers, disasm)

    def test_signed_lr_spill_and_authenticated_return(self):
        r = self.inspect(['pacibsp', 'stp x29, x30, [sp, #-0x10]!', 'ldp x29, x30, [sp], #0x10', 'retab'])
        self.assertTrue(r['strict_policy_pass'])
        self.assertEqual(r['counts']['lr_saving_symbol_blocks'], 1)

    def test_missing_or_late_signing_and_ret_without_retab(self):
        for instructions in (['stp x29, x30, [sp, #-0x10]!', 'pacibsp', 'retab'],
                             ['pacibsp', 'str x30, [sp, #-0x10]!', 'ret'],
                             ['pacibsp', 'mov x20, x30', 'autibsp', 'ret'],
                             ['pacibsp', 'str x30, [sp]', 'autibsp', 'b 0x80'],
                             ['pacibsp', 'str x30, [sp]', 'retab', 'ret']):
            r = self.inspect(instructions)
            self.assertEqual(len(r['strict_lr_violations']), 1)
            self.assertFalse(r['strict_policy_pass'])

    def test_rejects_fp_simd_x18_and_undecoded_bytes(self):
        for inst in ('fmov d0, x0', 'fadd s12, s12, s0', 'orr v0.16b, v0.16b, v0.16b',
                     'st1b { z12.b }, p0, [x0]', 'zero {za}', 'mrs x3, fpcr', 'mov x18, x0', '<unknown>'):
            r = self.inspect([inst, 'ret'])
            self.assertTrue(r['machine_code_defects'], inst)
            self.assertFalse(r['strict_policy_pass'], inst)
        self.assertFalse(self.inspect(['str x0, [sp, #-0x8]', 'ret'])['strict_policy_pass'])

    def test_requires_executable_byte_coverage_and_no_unwind(self):
        self.assertFalse(self.inspect(['ret'], size=2)['strict_policy_pass'])
        self.assertFalse(self.inspect(['ret'], '  Section {\n    Name: __compact_unwind (0)\n  }\n')['strict_policy_pass'])
        self.assertFalse(self.inspect([])['strict_policy_pass'])

    def test_ffi_float_gate_rejects_aliases_callbacks_and_c_headers(self):
        with tempfile.TemporaryDirectory() as temp:
            root = Path(temp)
            ffi = root / 'rust-xnu/crates/test/src/lib.rs'
            ffi.parent.mkdir(parents=True)
            bridge = root / 'bridge.h'
            bridge.write_text('unsigned entry(unsigned);\n')
            selected = [{'sources': [], 'interfaces': ['bridge.h']}]
            ffi.write_text('// f32 prohibited in product\nextern "C" fn entry(x: u32) -> u32 { x }\n')
            self.assertEqual(arm64e_audit.check_ffi_sources(root, selected, [])['source_type_violations'], 0)
            for sample in ('extern "C" fn entry(x: f32) {}',
                           'extern "C" fn entry() -> f64 { 0.0 }',
                           'type Hidden = core::ffi::c_double; unsafe extern "C" { fn f(x: Hidden); }',
                           'struct Table { fn_ptr: unsafe extern "C" fn(*mut f64) }',
                           '#[repr(C)] struct Pod { amount: f32 }'):
                ffi.write_text(sample)
                with self.assertRaisesRegex(ValueError, 'Floating-point'):
                    arm64e_audit.check_ffi_sources(root, selected, [])
            ffi.write_text('')
            bridge.write_text('typedef double hidden; void entry(hidden);\n')
            with self.assertRaisesRegex(ValueError, 'bridge.h:1: double'):
                arm64e_audit.check_ffi_sources(root, selected, [])


if __name__ == '__main__':
    unittest.main(verbosity=2)
