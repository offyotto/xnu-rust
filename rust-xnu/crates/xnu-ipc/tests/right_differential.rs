#![cfg(feature = "c-oracle")]
use core::ffi::c_void;
use xnu_ipc as _;
use xnu_ipc_hash::{entry_generation, make_name};

unsafe extern "C" {
    fn xnu26_right_new() -> *mut c_void;
    fn xnu26_right_free(f: *mut c_void);
    fn xnu26_right_setup(
        f: *mut c_void,
        bits: u32,
        flags: u32,
        request: u32,
        reqtype: u32,
        context: u64,
        srights: u32,
        phase: u32,
    );
    fn xnu26_right_dump(f: *mut c_void, out: *mut u64) -> u32;
    fn xnu26_right_reference_dispatch(
        f: *mut c_void,
        op: u32,
        name: u32,
        other: u32,
        reason: u16,
    ) -> i32;
    fn xnu26_right_bridge_dispatch(
        f: *mut c_void,
        op: u32,
        name: u32,
        other: u32,
        reason: u16,
    ) -> i32;
    fn xnu26_right_default_dispatch(
        f: *mut c_void,
        op: u32,
        name: u32,
        other: u32,
        reason: u16,
    ) -> i32;
    fn xnu26_right_layout(index: u32) -> u64;
}
const SEND: u32 = 1 << 16;
const RECV: u32 = 1 << 17;
const SONCE: u32 = 1 << 18;
const PSET: u32 = 1 << 19;
const DEAD: u32 = 1 << 20;
const PINNED: u32 = 0x400000;
const BASE: u32 = 1 | 2 | 16;
#[derive(Clone, Copy, Debug)]
struct Config {
    bits: u32,
    flags: u32,
    request: u32,
    reqtype: u32,
    context: u64,
    srights: u32,
    phase: u32,
}
impl Config {
    fn new(kind: u32, urefs: u32) -> Self {
        Self {
            bits: 0xb1000000 | kind | urefs,
            flags: BASE
                | if kind & RECV != 0 {
                    8
                } else if kind == SEND {
                    64
                } else if kind == DEAD || kind == 0 {
                    256
                } else {
                    0
                },
            request: 0,
            reqtype: 0,
            context: 0,
            srights: 1,
            phase: 0,
        }
    }
    fn name(self) -> u32 {
        make_name(1, entry_generation(self.bits))
    }
}
struct Trio([*mut c_void; 3]);
impl Trio {
    fn new() -> Self {
        Self(core::array::from_fn(|_| unsafe { xnu26_right_new() }))
    }
    fn setup(&self, c: Config) {
        for p in self.0 {
            unsafe {
                xnu26_right_setup(
                    p, c.bits, c.flags, c.request, c.reqtype, c.context, c.srights, c.phase,
                )
            }
        }
    }
    fn dump(&self, p: *mut c_void) -> Vec<u64> {
        let mut out = vec![0; 512];
        let len = unsafe { xnu26_right_dump(p, out.as_mut_ptr()) } as usize;
        assert!(len <= out.len());
        out.truncate(len);
        out
    }
    fn call(&self, c: Config, op: u32, name: u32, other: u32, reason: u16) -> (i32, Vec<u64>) {
        self.setup(c);
        let results = unsafe {
            [
                xnu26_right_reference_dispatch(self.0[0], op, name, other, reason),
                xnu26_right_bridge_dispatch(self.0[1], op, name, other, reason),
                xnu26_right_default_dispatch(self.0[2], op, name, other, reason),
            ]
        };
        assert_eq!(
            results[0], results[1],
            "{c:?} op={op} name={name:#x} reason={reason}"
        );
        assert_eq!(results[0], results[2]);
        let state = self.dump(self.0[0]);
        assert_eq!(
            state,
            self.dump(self.0[1]),
            "{c:?} op={op} name={name:#x} reason={reason}"
        );
        assert_eq!(state, self.dump(self.0[2]));
        (results[0], state)
    }
}
impl Drop for Trio {
    fn drop(&mut self) {
        for p in self.0 {
            unsafe { xnu26_right_free(p) }
        }
    }
}

#[test]
fn rights_bridge_record_abi() {
    #[repr(C)]
    struct Record {
        port: *mut c_void,
        count: u32,
        kobject: i32,
    }
    let values = [
        size_of::<Record>(),
        align_of::<Record>(),
        core::mem::offset_of!(Record, port),
        core::mem::offset_of!(Record, count),
        core::mem::offset_of!(Record, kobject),
    ];
    for (i, v) in values.into_iter().enumerate() {
        assert_eq!(unsafe { xnu26_right_layout(i as u32) }, v as u64);
    }
}

#[test]
fn lookup_outputs_lock_handoffs_and_scheduled_smr_transitions() {
    let t = Trio::new();
    for generation in 0..256 {
        let mut c = Config::new(SEND, 7);
        c.bits = (c.bits & 0x00ffffff) | (generation << 24);
        let name = c.name();
        let second = make_name(2, entry_generation(c.bits));
        for n in [
            name,
            0,
            255,
            make_name(127, entry_generation(c.bits)),
            name ^ 4,
        ] {
            for active in [true, false] {
                let c = Config {
                    flags: if active { c.flags } else { c.flags & !1 },
                    ..c
                };
                for op in [0, 1] {
                    let (r, s) = t.call(c, op, n, 0, 0);
                    if n == name && active {
                        assert_eq!(r, 0);
                    } else {
                        assert_ne!(r, 0);
                    }
                    assert_eq!(s[5], 0, "SMR must be left on all paths");
                    if op == 1 {
                        assert_eq!(s[1], u64::from(r == 0));
                    } else {
                        assert_eq!(s[114], u64::from(r == 0));
                    }
                    if op == 0 && n >> 8 == 0 {
                        assert_eq!(s[7], 0);
                        assert_eq!(s[12], 0);
                    } else if r != 0 && op == 0 {
                        assert_eq!(s[7], 0x5a5a5a5a);
                        assert_eq!(s[12], 4);
                    }
                }
            }
            for other in [second, 0, second ^ 4] {
                for op in [2, 10] {
                    let (r, s) = t.call(c, op, n, other, 0);
                    assert_eq!(s[1], u64::from(r == 0));
                    if n == name && other == second {
                        assert_eq!(r, 0);
                        if op == 10 {
                            assert_eq!(s[10], 3);
                        }
                    }
                }
            }
        }
        for phase in 0..=5 {
            let c = Config { phase, ..c };
            let (r, s) = t.call(c, 0, name, 0, 0);
            assert_eq!(
                r,
                match phase {
                    0 | 1 => 0,
                    2 => 16,
                    _ => 15,
                }
            );
            assert_eq!(s[5], 0);
        }
        let (r, s) = t.call(
            Config {
                flags: c.flags & !16,
                ..c
            },
            0,
            name,
            0,
            0,
        );
        assert_eq!(r, 15);
        assert_eq!(s[114], 0);
        let (r, _) = t.call(
            Config {
                flags: c.flags | 256,
                ..c
            },
            0,
            name,
            0,
            0,
        );
        assert_eq!(r, 15);
    }
}

#[test]
fn dead_name_conversion_preserves_urefs_and_exact_reference_obligations() {
    let t = Trio::new();
    for generation in 0..256 {
        for kind in [SEND, SONCE] {
            for urefs in [1, 2, 0xfffe, 0xffff] {
                if kind == SONCE && urefs != 1 {
                    continue;
                }
                for request in [0, 7] {
                    for reqtype in [0, 0x80000000, 0x40000000] {
                        for active in [false, true] {
                            for reason in 0..8 {
                                let mut c = Config::new(kind, urefs);
                                c.bits = (generation << 24) | kind | urefs | 0x800000 | PINNED;
                                c.flags = if active { c.flags } else { c.flags & !2 };
                                c.request = request;
                                c.reqtype = reqtype;
                                let (r, s) = t.call(c, 6, c.name(), 0, reason);
                                let converted =
                                    !active && !(kind == SONCE && request == 0 && reason == 1);
                                assert_eq!(r, i32::from(converted));
                                assert_eq!(s[1], 1);
                                assert_eq!(s[114], u64::from(!converted));
                                if converted {
                                    let expected_urefs = if request != 0 && reqtype != 0 {
                                        urefs.saturating_add(1).min(0xffff)
                                    } else {
                                        urefs
                                    };
                                    let expected = (c.bits & !(0x1f0000 | PINNED | 0xffff))
                                        | DEAD
                                        | expected_urefs;
                                    assert_eq!(s[22], u64::from(expected));
                                    assert_eq!(s[23], 0);
                                    assert_eq!(s[24], 0);
                                    assert_eq!(
                                        s[119], 2,
                                        "check keeps dead object reference for caller"
                                    );
                                    assert_eq!(s[2], 0);
                                    assert_eq!(s[3], 1);
                                } else {
                                    assert_eq!(s[22], u64::from(c.bits));
                                    assert_eq!(s[23], u64::from(request));
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn reverse_cancel_and_inuse_cover_native_paths() {
    let t = Trio::new();
    for kind in [SEND, RECV, SEND | RECV] {
        let mut c = Config::new(kind, 1);
        let (r, s) = t.call(c, 3, c.name(), 0, 0);
        assert_eq!(r, 1);
        assert_eq!(s[9], u64::from(c.name()));
        assert_eq!(s[10], 2);
        if kind == SEND {
            c.flags &= !64;
            let (r, s) = t.call(c, 3, c.name(), 0, 0);
            assert_eq!(r, 0);
            assert_eq!(s[9], 0x12345678);
            assert_eq!(s[10], 8);
        }
        for request in [0, 1, 500, u32::MAX] {
            let c = Config { request, ..c };
            let (_, s) = t.call(c, 4, c.name(), 0, 0);
            assert_eq!(s[23], 0);
            assert_eq!(s[12], if request == 0 { 0 } else { 2 });
        }
    }
    for kind in [0, SEND, RECV, SEND | RECV, SONCE, PSET, DEAD] {
        let c = Config::new(kind, u32::from(kind != 0));
        assert_eq!(t.call(c, 5, c.name(), 0, 0).0, i32::from(kind != 0));
    }
}

#[test]
fn destruction_termination_guard_pinned_and_notification_order() {
    let t = Trio::new();
    for generation in 0..64 {
        for kind in [SEND, RECV, SEND | RECV, SONCE, PSET, DEAD] {
            for active in [false, true] {
                if !active && kind & (RECV | PSET) != 0 {
                    continue;
                }
                for request in [0, 9] {
                    if request != 0 && (kind == PSET || kind == DEAD) {
                        continue;
                    }
                    for srights in [1, 2, 99] {
                        for guarded in [false, true] {
                            for context in [0, 0x00abcdef12345678] {
                                for pinned in [false, true] {
                                    let mut c = Config::new(
                                        kind,
                                        if kind == RECV || kind == PSET { 0 } else { 1 },
                                    );
                                    c.bits = (generation << 26)
                                        | kind
                                        | (c.bits & 0xffff)
                                        | if pinned { PINNED } else { 0 };
                                    c.flags |= 32 | 128;
                                    if !active {
                                        c.flags &= !2;
                                    }
                                    if guarded {
                                        c.flags |= 4;
                                    }
                                    c.context = context;
                                    c.request = request;
                                    c.srights = srights;
                                    let (r, s) = t.call(c, 8, c.name(), 0, 0);
                                    let expected = if kind & RECV != 0 && guarded && context != 0 {
                                        17
                                    } else if kind & (SEND | RECV | SONCE) != 0 && pinned && active
                                    {
                                        20
                                    } else {
                                        0
                                    };
                                    assert_eq!(r, expected);
                                    assert_eq!(s[1], 0);
                                    assert_eq!(s[114], 0);
                                    if r != 0 {
                                        assert_eq!(s[4], 0);
                                        assert_eq!(s[22], u64::from(c.bits));
                                        assert_eq!(s[119], 2);
                                    } else {
                                        assert_eq!(s[4], 1);
                                        assert_eq!(s[24], 0);
                                    }
                                    let (r, s) = t.call(
                                        Config {
                                            flags: c.flags & !1,
                                            ..c
                                        },
                                        7,
                                        c.name(),
                                        0,
                                        0,
                                    );
                                    assert_eq!(r, 0);
                                    assert_eq!(s[22], u64::from(c.bits & 0xff000000));
                                    assert_eq!(s[24], 0);
                                    assert_eq!(s[114], 0);
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn right_info_combines_request_types_and_releases_only_dead_references() {
    let t = Trio::new();
    for kind in [SEND, RECV, SEND | RECV, SONCE, PSET, DEAD] {
        for active in [false, true] {
            if !active && kind & RECV != 0 {
                continue;
            }
            for request in [0, 17] {
                if request != 0 && (kind == PSET || kind == DEAD) {
                    continue;
                }
                for reqtype in [0, 0x80000000, 0x40000000, 0x60000000] {
                    for urefs in [1, 0xfffe, 0xffff] {
                        if kind == SONCE && urefs != 1 {
                            continue;
                        }
                        let mut c = Config::new(kind, urefs);
                        if !active {
                            c.flags &= !2;
                        }
                        c.request = request;
                        c.reqtype = reqtype;
                        for op in [9, 11] {
                            let (r, s) = t.call(c, op, c.name(), 0, 0);
                            assert_eq!(r, 0);
                            assert_eq!(s[1], 0);
                            assert_eq!(s[114], 0);
                            let dead = !active && kind & (SEND | SONCE) != 0;
                            assert_eq!(s[119], if dead { 1 } else { 2 });
                            let expected_refs = if dead && request != 0 && reqtype != 0 {
                                (urefs + 1).min(0xffff)
                            } else {
                                urefs
                            };
                            if op == 11 {
                                assert_eq!(s[7], u64::from(expected_refs));
                            } else {
                                assert_eq!(s[8], u64::from(expected_refs));
                                assert_eq!(
                                    s[7],
                                    u64::from(if dead {
                                        DEAD
                                    } else {
                                        kind | if request != 0 { reqtype } else { 0 }
                                    })
                                );
                            }
                        }
                    }
                }
            }
        }
    }
}
