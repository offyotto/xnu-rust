#!/usr/bin/env python3
"""Positive/negative tests of the conservative boundary rejection, not PAC emulation."""
import copy
import json
from pathlib import Path
import subprocess
import tempfile
import unittest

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

    def test_comments_are_not_accesses(self):
        code = '// ie_object\n/* nested /* ie_object */ comment */\nfn f() {}'
        self.assertEqual(p.direct_native_tokens(code, 'fixture.rs', {'ie_object'}), [])
        self.assertEqual(p.direct_native_tokens('entry.ie_object = x;', 'fixture.rs', {'ie_object'})[0]['name'], 'ie_object')
        self.assertEqual(p.rust_callbacks('// type F = unsafe extern "C" fn();', 'fixture.rs'), [])

    def test_named_c_shim_only_is_not_a_callback_load(self):
        self.assertEqual(p.rust_callbacks('unsafe extern "C" { fn read_entry(p: *mut core::ffi::c_void); }', 'fixture.rs'), [])

    def test_every_current_callback_module_has_hard_rejection(self):
        self.assertEqual(len(self.report['callbacks']), 170)
        self.assertEqual(self.report['native_protected_tokens'], [])
        self.assertTrue(all(row['guarded'] for row in self.report['callbacks']))
        self.assertEqual(len({row['path'] for row in self.report['callbacks']}), 12)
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
        for key, value in [('code-model', 'small'), ('binary-format', 'elf'), ('panic-strategy', 'unwind'),
                           ('disable-redzone', False), ('default-uwtable', True), ('rustc-abi', 'softfloat'),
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


if __name__ == '__main__':
    unittest.main(verbosity=2)
