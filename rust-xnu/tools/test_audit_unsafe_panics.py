#!/usr/bin/env python3
"""Regression tests for source-site inventory scope (not a safety proof)."""
import unittest
import audit_unsafe_panics as a


class Scope(unittest.TestCase):
    def kinds(self, source):
        return [m[0].split()[0] for m in a.SITE.finditer(a.non_test(source))]

    def test_comments_and_literals_are_not_code(self):
        self.assertEqual(self.kinds(r'''// unsafe { panic!() }
/* nested /* assert!() */ unwrap() */
const T: &str = r##"unsafe { panic!() }"##;
const B: &[u8] = b"assert!(false)";
fn f<'a>(x: &'a ()) { unsafe { read() } }
'''), ['unsafe'])

    def test_inline_tests_do_not_hide_later_production(self):
        self.assertEqual(self.kinds('''#[cfg(test)] mod tests { fn t() { panic!(); } }
fn f() { assert!(true); }
#[cfg(all(test, feature = "c-oracle"))] mod oracle { unsafe { fail() } }
fn g() { x.unwrap(); }
'''), ['assert!', '.unwrap('])

    def test_standalone_test_item_and_extra_attribute(self):
        self.assertEqual(self.kinds('''#[cfg(test)] #[test] fn t() { panic!(); }
#[cfg(test)] mod tests;
fn f() { expect("ordinary identifier"); }
'''), [])

    def test_const_fn_is_not_a_compile_time_assert(self):
        source = 'const _: () = { assert!(true); }; const fn new() { assert!(true); }'
        masked = a.non_test(source)
        ranges = a.const_ranges(masked)
        sites = list(a.SITE.finditer(masked))
        self.assertEqual([any(lo <= m.start() < hi for lo, hi in ranges) for m in sites], [True, False])

    def test_mach_assert_is_not_debug_assertions(self):
        source = '#[cfg(xnu_mach_assert)]\n assert!(false);'
        site = next(a.SITE.finditer(source))
        self.assertTrue(a.mach_assert_gated(source, site.start()))
        self.assertFalse(a.mach_assert_gated('debug_assert!(false)', 0))


if __name__ == '__main__':
    unittest.main()
