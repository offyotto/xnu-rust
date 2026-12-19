#![cfg(feature = "c-integration")]
use std::sync::Mutex;
static LOCK: Mutex<()> = Mutex::new(());
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Child {
    pid: i32,
    pgrp: i32,
    state: i32,
    shadow: i32,
    lflags: u32,
    flags: u32,
    listflags: u32,
    xstat: u32,
    has_rusage: i32,
}
impl Default for Child {
    fn default() -> Self {
        Self {
            pid: 111,
            pgrp: 7,
            state: 2,
            shadow: 0,
            lflags: 0,
            flags: 0,
            listflags: 0,
            xstat: 0x12345678,
            has_rusage: 1,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Input {
    operation: i32,
    pid: i32,
    options: i32,
    parent_pgrp: i32,
    caller64: i32,
    mac_error: i32,
    status_error: i32,
    rusage_error: i32,
    want_status: i32,
    want_rusage: i32,
    child_count: i32,
    sigblocked: i32,
    continuation_error: i32,
    sleep_error: i32,
    sleep_action: i32,
    collision_action: i32,
    partial: i32,
    children: [Child; 3],
}
impl Default for Input {
    fn default() -> Self {
        Self {
            operation: 0,
            pid: -1,
            options: 1,
            parent_pgrp: 7,
            caller64: 1,
            mac_error: 0,
            status_error: 0,
            rusage_error: 0,
            want_status: 1,
            want_rusage: 1,
            child_count: 1,
            sigblocked: 1,
            continuation_error: 0,
            sleep_error: 4,
            sleep_action: 0,
            collision_action: 0,
            partial: 0,
            children: [
                Child::default(),
                Child {
                    pid: 112,
                    ..Child::default()
                },
                Child {
                    pid: 113,
                    pgrp: 8,
                    ..Child::default()
                },
            ],
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Event {
    kind: i32,
    arg: i32,
    lflags: [u32; 3],
    flags: [u32; 3],
    listflags: [u32; 3],
    siglist: u32,
    listlock: i32,
    proclock: i32,
}
#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
struct Output {
    error: i32,
    retval0: i32,
    retval1: i32,
    pid: i32,
    listlock: i32,
    proclock: i32,
    sleeps: i32,
    collisions: i32,
    args_saved: i32,
    retval_saved: i32,
    reaped: i32,
    reap_flags: i32,
    lflags: [u32; 3],
    flags: [u32; 3],
    listflags: [u32; 3],
    siglist: u32,
    event_count: u32,
    events: [Event; 128],
    status: [u8; 16],
    usage: [u8; 256],
}
impl Default for Output {
    fn default() -> Self {
        Self {
            error: 0,
            retval0: 0,
            retval1: 0,
            pid: 0,
            listlock: 0,
            proclock: 0,
            sleeps: 0,
            collisions: 0,
            args_saved: 0,
            retval_saved: 0,
            reaped: 0,
            reap_flags: 0,
            lflags: [0; 3],
            flags: [0; 3],
            listflags: [0; 3],
            siglist: 0,
            event_count: 0,
            events: [Event::default(); 128],
            status: [0; 16],
            usage: [0; 256],
        }
    }
}
type Run = unsafe extern "C" fn(*const Input, *mut Output);
extern "C" {
    fn wait_reference0_run_wait(i: *const Input, o: *mut Output);
    fn wait_integrated0_run_wait(i: *const Input, o: *mut Output);
    fn wait_disabled0_run_wait(i: *const Input, o: *mut Output);
    fn wait_reference1_run_wait(i: *const Input, o: *mut Output);
    fn wait_integrated1_run_wait(i: *const Input, o: *mut Output);
    fn wait_disabled1_run_wait(i: *const Input, o: *mut Output);
    fn wait_integrated0_wait_abi_size() -> usize;
    fn wait_integrated1_wait_abi_size() -> usize;
    fn wait_integrated0_wait_abi_offset() -> usize;
    fn wait_integrated1_wait_abi_offset() -> usize;
}
const RUNS: [[Run; 3]; 2] = [
    [
        wait_reference0_run_wait,
        wait_integrated0_run_wait,
        wait_disabled0_run_wait,
    ],
    [
        wait_reference1_run_wait,
        wait_integrated1_run_wait,
        wait_disabled1_run_wait,
    ],
];
fn compare(mac: usize, input: &Input) -> Output {
    let mut expected = Output::default();
    unsafe {
        RUNS[mac][0](input, &mut expected);
    }
    for variant in [1, 2] {
        let mut actual = Output::default();
        unsafe {
            RUNS[mac][variant](input, &mut actual);
        }
        assert_eq!(
            expected, actual,
            "mac={mac} variant={variant} input={input:?}"
        );
    }
    assert_eq!(expected.listlock, 0);
    assert_eq!(expected.proclock, 0);
    expected
}
#[test]
fn wait4_bridge_abi_matches_c() {
    use std::mem::{offset_of, size_of};
    use xnu_bsd_lifecycle::wait4::Wait4Ops;
    unsafe {
        assert_eq!(wait_integrated0_wait_abi_size(), size_of::<Wait4Ops>());
        assert_eq!(wait_integrated1_wait_abi_size(), size_of::<Wait4Ops>());
        assert_eq!(
            wait_integrated0_wait_abi_offset(),
            offset_of!(Wait4Ops, zombie)
        );
        assert_eq!(
            wait_integrated1_wait_abi_offset(),
            offset_of!(Wait4Ops, zombie)
        );
    }
}
#[test]
fn wait4_selection_cancellation_and_continuation() {
    let _guard = LOCK.lock().unwrap();
    for mac in 0..2 {
        for operation in 0..3 {
            for child_count in 0..4 {
                for pid in [i32::MIN, -999, -8, -7, -1, 0, 111, 112, 113, 999] {
                    for options in [0, 1, 2, 3, 0x10, 0x11, 0x12, 0x7fffffff] {
                        let input = Input {
                            operation,
                            child_count,
                            pid,
                            options,
                            ..Input::default()
                        };
                        let result = compare(mac, &input);
                        assert_eq!(result.retval1, -88);
                        if pid == i32::MIN {
                            assert_eq!(result.error, 22);
                            assert_eq!(result.retval0, -77);
                        } else if child_count == 0 {
                            assert_eq!(result.error, 10);
                        }
                        if pid == 0 {
                            assert_eq!(result.pid, -7);
                        }
                        if operation == 1 {
                            assert_eq!(result.events[0].kind, 20);
                        }
                    }
                }
            }
        }
        let result = compare(
            mac,
            &Input {
                operation: 2,
                continuation_error: 4,
                ..Input::default()
            },
        );
        assert_eq!(result.error, 4);
        assert_eq!(result.event_count, 0);
        assert_eq!(result.retval0, -77);
    }
}
#[test]
fn wait4_status_copyout_reap_and_error_order() {
    let _guard = LOCK.lock().unwrap();
    for mac in 0..2 {
        for state in [2, 4, 5] {
            for variation in 0..512 {
                let mut input = Input {
                    caller64: variation & 1,
                    mac_error: if variation & 2 != 0 { 13 } else { 0 },
                    status_error: if variation & 4 != 0 { 14 } else { 0 },
                    rusage_error: if variation & 8 != 0 { 14 } else { 0 },
                    want_status: (variation >> 4) & 1,
                    want_rusage: (variation >> 5) & 1,
                    sigblocked: (variation >> 6) & 1,
                    options: 0x13,
                    partial: (variation >> 7) & 1,
                    ..Input::default()
                };
                input.children[0] = Child {
                    state,
                    lflags: 0x400,
                    flags: 0x80,
                    listflags: if variation & 256 != 0 { 0x800 } else { 0 },
                    ..Child::default()
                };
                let result = compare(mac, &input);
                if mac == 1 && input.mac_error != 0 {
                    assert_eq!(result.retval0, -77);
                    assert_eq!(result.reaped, 0);
                } else {
                    assert_eq!(result.retval0, 111);
                    if state == 4 {
                        assert_ne!(result.lflags[0] & 0x80000, 0);
                    }
                    if state == 2 {
                        assert_eq!(result.flags[0] & 0x80, 0);
                    }
                    if state == 5 && result.error == 0 {
                        assert_eq!(result.reaped, 1);
                        assert_eq!(result.reap_flags, if variation & 256 != 0 { 2 } else { 0 });
                        if input.sigblocked != 0 {
                            assert_eq!(result.siglist, 0x80000000);
                        }
                    }
                }
                if result.reaped == 0 {
                    assert_eq!(result.listflags[0] & 0x10, 0);
                }
            }
        }
        let mut input = Input::default();
        input.children[0].state = 5;
        input.children[0].has_rusage = 0;
        let result = compare(mac, &input);
        assert_eq!(result.error, 12);
        assert_eq!(result.retval0, 111);
        assert_eq!(result.reaped, 0);
    }
}
#[test]
fn wait4_collision_rescan_sleep_restart_and_sigchld_siblings() {
    let _guard = LOCK.lock().unwrap();
    for mac in 0..2 {
        for collision_action in 0..3 {
            for sleep_action in 0..2 {
                for child_count in 1..4 {
                    let mut input = Input {
                        collision_action,
                        sleep_action,
                        child_count,
                        options: 0,
                        ..Input::default()
                    };
                    for child in &mut input.children {
                        child.listflags = 0x10;
                    }
                    let result = compare(mac, &input);
                    assert!(result.collisions > 0);
                    assert_eq!(result.args_saved, 1);
                    if result.sleeps > 0 {
                        assert_eq!(result.retval_saved, 1);
                    }
                }
            }
        }
        let mut input = Input {
            child_count: 2,
            ..Input::default()
        };
        input.children[0].state = 5;
        input.children[1].shadow = 1;
        let result = compare(mac, &input);
        assert_eq!(result.reaped, 1);
        assert_ne!(result.siglist & (1 << 19), 0);
        input.child_count = 1;
        let result = compare(mac, &input);
        assert_eq!(result.siglist & (1 << 19), 0);
    }
}
#[test]
fn seeded_wait4_mixed_children_full_state_parity() {
    let _guard = LOCK.lock().unwrap();
    let mut seed = 0x226577252u64;
    fn step(seed: &mut u64) -> u32 {
        *seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (*seed >> 32) as u32
    }
    for n in 0..40000 {
        let x = step(&mut seed);
        let mut input = Input {
            operation: (x % 3) as i32,
            child_count: ((x >> 2) % 4) as i32,
            pid: [-1, 0, 111, -7, 112, -8, 999][((x >> 4) % 7) as usize],
            options: ((x >> 7) & 0x13) as i32,
            caller64: ((x >> 12) & 1) as i32,
            mac_error: if x & 0x2000 != 0 { 13 } else { 0 },
            status_error: if x & 0x4000 != 0 { 14 } else { 0 },
            rusage_error: if x & 0x8000 != 0 { 14 } else { 0 },
            want_status: ((x >> 16) & 1) as i32,
            want_rusage: ((x >> 17) & 1) as i32,
            sleep_action: ((x >> 18) & 1) as i32,
            collision_action: ((x >> 19) % 3) as i32,
            partial: ((x >> 21) & 1) as i32,
            ..Input::default()
        };
        for child in &mut input.children {
            let x = step(&mut seed);
            child.state = [2, 4, 5][(x % 3) as usize];
            child.shadow = ((x >> 2) & 1) as i32;
            child.lflags =
                if x & 8 != 0 { 0x400 } else { 0 } | if x & 16 != 0 { 0x80000 } else { 0 };
            child.flags = if x & 32 != 0 { 0x80 } else { 0 };
            child.listflags =
                if x & 64 != 0 { 0x10 } else { 0 } | if x & 128 != 0 { 0x800 } else { 0 };
            child.has_rusage = ((x >> 8) & 1) as i32;
            child.xstat = step(&mut seed);
        }
        compare(n % 2, &input);
    }
}

#[test]
fn rusage_abi_bytes_are_zero_padded_and_tails_untouched() {
    let _guard = LOCK.lock().unwrap();
    for caller64 in [0, 1] {
        let mut input = Input {
            caller64,
            ..Input::default()
        };
        input.children[0].state = 5;
        let output = compare(1, &input);
        assert_eq!(&output.status[..4], &0x5678i32.to_ne_bytes());
        assert_eq!(&output.status[4..], &[0xa5; 12]);
        let length = if caller64 != 0 { 144 } else { 72 };
        assert!(output.usage[length..].iter().all(|&b| b == 0xa5));
        if caller64 != 0 {
            assert_eq!(&output.usage[..8], &0x123456789i64.to_ne_bytes());
            assert_eq!(&output.usage[12..16], &[0; 4]);
            assert_eq!(&output.usage[28..32], &[0; 4]);
        } else {
            assert_eq!(&output.usage[..4], &0x23456789i32.to_ne_bytes());
        }
    }
}
