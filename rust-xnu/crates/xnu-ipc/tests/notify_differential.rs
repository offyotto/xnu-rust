#![cfg(feature = "c-oracle")]
use core::ffi::c_void;
use xnu_ipc as _;
unsafe extern "C" {
    fn xnu26_notify_new() -> *mut c_void;
    fn xnu26_notify_free(p: *mut c_void);
    fn xnu26_notify_setup(p: *mut c_void, flags: u32, count: u32, reply: u64, send_result: i32);
    fn xnu26_notify_dump(p: *mut c_void, out: *mut u64) -> u32;
    fn xnu26_notify_reference_dispatch(p: *mut c_void, op: u32, value: u32, die: u32);
    fn xnu26_notify_bridge_dispatch(p: *mut c_void, op: u32, value: u32, die: u32);
    fn xnu26_notify_default_dispatch(p: *mut c_void, op: u32, value: u32, die: u32);
}
struct Trio([*mut c_void; 3]);
impl Trio {
    fn new() -> Self {
        Self(core::array::from_fn(|_| unsafe { xnu26_notify_new() }))
    }
    fn dump(&self, p: *mut c_void) -> Vec<u64> {
        let mut out = vec![0; 256];
        let n = unsafe { xnu26_notify_dump(p, out.as_mut_ptr()) } as usize;
        assert!(n <= out.len());
        out.truncate(n);
        out
    }
    fn call(
        &self,
        flags: u32,
        value: u32,
        reply: u64,
        send_result: i32,
        op: u32,
        die: bool,
    ) -> Vec<u64> {
        for p in self.0 {
            unsafe { xnu26_notify_setup(p, flags, value, reply, send_result) }
        }
        unsafe {
            xnu26_notify_reference_dispatch(self.0[0], op, value, u32::from(die));
            xnu26_notify_bridge_dispatch(self.0[1], op, value, u32::from(die));
            xnu26_notify_default_dispatch(self.0[2], op, value, u32::from(die));
        }
        let expected = self.dump(self.0[0]);
        assert_eq!(
            expected,
            self.dump(self.0[1]),
            "flags={flags} value={value} reply={reply} send_result={send_result} op={op} die={die}"
        );
        assert_eq!(expected, self.dump(self.0[2]));
        expected
    }
}
impl Drop for Trio {
    fn drop(&mut self) {
        for p in self.0 {
            unsafe { xnu26_notify_free(p) }
        }
    }
}

#[test]
fn notification_eligibility_and_consumption_even_when_mig_returns_error() {
    let t = Trio::new();
    for flags in 0..256 {
        for value in [0, 1, 0xffff, 0x80000000, u32::MAX] {
            for result in [0, -1, 0x10000003] {
                for op in [0, 1, 2, 3, 4, 6] {
                    let s = t.call(flags, value, 0xabcddcba, result, op, false);
                    assert_eq!(s[7], 1, "one reference consumed");
                    assert_eq!(
                        s[8],
                        u64::from(op == 6),
                        "kobject token is ref-only; others consume a send-once"
                    );
                    assert_eq!(
                        s[19],
                        if op == 4 { 1 } else { 2 },
                        "only port-destroyed consumes the receive ref"
                    );
                    assert_eq!(s[5], 0);
                    assert_eq!(
                        s[13], 0xabcddcba,
                        "ordinary notifications never clear reply context"
                    );
                    if op == 6 && flags & 1 != 0 && flags & 128 != 0 {
                        assert_eq!(s[4], 0);
                    }
                }
            }
        }
    }
}

#[test]
fn send_once_clear_before_release_kernel_callback_or_message() {
    let t = Trio::new();
    for flags in 0..256 {
        for reply in [0, 1, 0xabcdef12345678, u64::MAX] {
            for result in [0, -1, 0x10000003] {
                let s = t.call(flags, 1, reply, result, 7, false);
                assert_eq!(s[5], 0);
                assert_eq!(s[7], 1);
                assert_eq!(s[8], 0);
                assert_eq!(s[13], 0);
                let last = s.len() - 3;
                let expected = if flags & 1 == 0 {
                    12
                } else if flags & 16 != 0 {
                    15
                } else if flags & 32 != 0 {
                    12
                } else {
                    17
                };
                assert_eq!(s[last], expected);
            }
        }
    }
}

#[test]
fn prepare_emit_preserves_token_kind_and_death_between_phases() {
    let t = Trio::new();
    for flags in 0..256 {
        // Only internally valid native policy/request states are executed in C.
        if flags & 2 == 0 && flags & 4 != 0 && flags & 8 == 0 {
            continue;
        }
        for value in [0, 1, 0xffff, 0x80000000, u32::MAX] {
            for op in [5, 8] {
                for die in [false, true] {
                    let s = t.call(flags, value, 0x1122334455667788, -7, op, die);
                    let kobject = flags & 2 != 0;
                    let token = if kobject {
                        if flags & 1 != 0 && flags & 8 != 0 {
                            1
                        } else {
                            0
                        }
                    } else if flags & 4 != 0 {
                        2
                    } else {
                        0
                    };
                    assert_eq!(s[0], token);
                    assert_eq!(s[1], if token != 0 { u64::from(value) } else { 0 });
                    assert_eq!(s[2], u64::from(token == 1));
                    assert_eq!(s[5], u64::from(op == 5));
                    assert_eq!(s[13], 0x1122334455667788);
                    assert_eq!(s[7], if token == 1 && op == 5 { 3 } else { 2 });
                    assert_eq!(s[19], if token == 2 && op == 8 { 1 } else { 2 });
                    assert_eq!(s[20], if token == 2 && op == 8 { 0 } else { 1 });
                    assert_eq!(
                        s[11],
                        if kobject && flags & 4 != 0 { 2 } else { 0 },
                        "ordinary token transfers stored request; kobject ignores it"
                    );
                }
            }
        }
    }
}

#[test]
fn empty_token_is_noop() {
    let t = Trio::new();
    for flags in 0..256 {
        let s = t.call(flags, u32::MAX, u64::MAX, -1, 9, false);
        assert_eq!(&s[..3], &[0, 0, 0]);
        assert_eq!(s[7], 2);
        assert_eq!(s[19], 2);
        assert_eq!(s[27], 0);
    }
}
