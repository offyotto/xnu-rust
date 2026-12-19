#![cfg(feature = "c-integration")]
use std::sync::Mutex;
static LOCK: Mutex<()> = Mutex::new(());
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct Input {
    operation: i32,
    locked: i32,
    nonblock: i32,
    flags: u32,
    holder: i32,
    current: i32,
    sleep_count: u32,
    sleep_flags: [u32; 4],
    uid: u32,
    nprocs: i32,
    maxproc: i32,
    user_count: u64,
    limit: u64,
    mac_error: i32,
    clone_fail: i32,
    parent_dead: i32,
    thread_inactive: i32,
    dtrace_hook: i32,
    kind: i32,
}
impl Default for Input {
    fn default() -> Self {
        Self {
            operation: 4,
            locked: 0,
            nonblock: 0,
            flags: 0x40,
            holder: 1,
            current: 0,
            sleep_count: 0,
            sleep_flags: [0; 4],
            uid: 501,
            nprocs: 20,
            maxproc: 100,
            user_count: 7,
            limit: 100,
            mac_error: 0,
            clone_fail: 0,
            parent_dead: 0,
            thread_inactive: 0,
            dtrace_hook: 0,
            kind: 0,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Event {
    kind: u32,
    arg: i32,
    flags: u32,
    acflag: u32,
    listflag: u32,
    holder: u32,
    proc_lock: u32,
    list_lock: u32,
}
#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
struct Output {
    error: i32,
    retval0: i32,
    retval1: i32,
    child_out: i32,
    flags: u32,
    acflag: u32,
    listflag: u32,
    holder: u32,
    process_lock: i32,
    list_lock: i32,
    task_refs: i32,
    thread_refs: i32,
    signal_owned: i32,
    sleep_count: u32,
    user_count: u64,
    event_count: u32,
    events: [Event; 128],
}
impl Default for Output {
    fn default() -> Self {
        Self {
            error: 0,
            retval0: 0,
            retval1: 0,
            child_out: 0,
            flags: 0,
            acflag: 0,
            listflag: 0,
            holder: 0,
            process_lock: 0,
            list_lock: 0,
            task_refs: 0,
            thread_refs: 0,
            signal_owned: 0,
            sleep_count: 0,
            user_count: 0,
            event_count: 0,
            events: [Event::default(); 128],
        }
    }
}
type Run = unsafe extern "C" fn(*const Input, *mut Output);
extern "C" {
    fn fork_only0_run(i: *const Input, o: *mut Output);
    fn transition_only0_run(i: *const Input, o: *mut Output);
    fn reference0_run(i: *const Input, o: *mut Output);
    fn integrated0_run(i: *const Input, o: *mut Output);
    fn disabled0_run(i: *const Input, o: *mut Output);
    fn integrated0_abi_size(which: i32) -> usize;
    fn integrated0_abi_offset(which: i32) -> usize;
    fn fork_only1_run(i: *const Input, o: *mut Output);
    fn transition_only1_run(i: *const Input, o: *mut Output);
    fn reference1_run(i: *const Input, o: *mut Output);
    fn integrated1_run(i: *const Input, o: *mut Output);
    fn disabled1_run(i: *const Input, o: *mut Output);
    fn integrated1_abi_size(which: i32) -> usize;
    fn integrated1_abi_offset(which: i32) -> usize;
    fn fork_only2_run(i: *const Input, o: *mut Output);
    fn transition_only2_run(i: *const Input, o: *mut Output);
    fn reference2_run(i: *const Input, o: *mut Output);
    fn integrated2_run(i: *const Input, o: *mut Output);
    fn disabled2_run(i: *const Input, o: *mut Output);
    fn integrated2_abi_size(which: i32) -> usize;
    fn integrated2_abi_offset(which: i32) -> usize;
    fn fork_only3_run(i: *const Input, o: *mut Output);
    fn transition_only3_run(i: *const Input, o: *mut Output);
    fn reference3_run(i: *const Input, o: *mut Output);
    fn integrated3_run(i: *const Input, o: *mut Output);
    fn disabled3_run(i: *const Input, o: *mut Output);
    fn integrated3_abi_size(which: i32) -> usize;
    fn integrated3_abi_offset(which: i32) -> usize;
}
const RUNS: [[Run; 5]; 4] = [
    [
        reference0_run,
        integrated0_run,
        disabled0_run,
        fork_only0_run,
        transition_only0_run,
    ],
    [
        reference1_run,
        integrated1_run,
        disabled1_run,
        fork_only1_run,
        transition_only1_run,
    ],
    [
        reference2_run,
        integrated2_run,
        disabled2_run,
        fork_only2_run,
        transition_only2_run,
    ],
    [
        reference3_run,
        integrated3_run,
        disabled3_run,
        fork_only3_run,
        transition_only3_run,
    ],
];
fn compare(config: usize, input: &Input) -> Output {
    let mut expected = Output::default();
    unsafe {
        RUNS[config][0](input, &mut expected);
    }
    for (variant, run) in RUNS[config].iter().enumerate().skip(1) {
        let mut actual = Output::default();
        unsafe {
            run(input, &mut actual);
        }
        assert_eq!(
            expected, actual,
            "config={config} variant={variant} input={input:?}"
        );
    }
    expected
}
#[test]
fn abi_tables_match_actual_bridge_headers() {
    use std::mem::{offset_of, size_of};
    use xnu_bsd_lifecycle::{fork::ForkOps, transition::TransitionOps};
    unsafe {
        assert_eq!(integrated0_abi_size(0), size_of::<TransitionOps>());
        assert_eq!(integrated0_abi_size(1), size_of::<ForkOps>());
        assert_eq!(
            integrated0_abi_offset(0),
            offset_of!(TransitionOps, in_transit)
        );
        assert_eq!(integrated0_abi_offset(1), offset_of!(ForkOps, fork_kind));
    }
    unsafe {
        assert_eq!(integrated1_abi_size(0), size_of::<TransitionOps>());
        assert_eq!(integrated1_abi_size(1), size_of::<ForkOps>());
        assert_eq!(
            integrated1_abi_offset(0),
            offset_of!(TransitionOps, in_transit)
        );
        assert_eq!(integrated1_abi_offset(1), offset_of!(ForkOps, fork_kind));
    }
    unsafe {
        assert_eq!(integrated2_abi_size(0), size_of::<TransitionOps>());
        assert_eq!(integrated2_abi_size(1), size_of::<ForkOps>());
        assert_eq!(
            integrated2_abi_offset(0),
            offset_of!(TransitionOps, in_transit)
        );
        assert_eq!(integrated2_abi_offset(1), offset_of!(ForkOps, fork_kind));
    }
    unsafe {
        assert_eq!(integrated3_abi_size(0), size_of::<TransitionOps>());
        assert_eq!(integrated3_abi_size(1), size_of::<ForkOps>());
        assert_eq!(
            integrated3_abi_offset(0),
            offset_of!(TransitionOps, in_transit)
        );
        assert_eq!(integrated3_abi_offset(1), offset_of!(ForkOps, fork_kind));
    }
}

#[test]
fn transition_lock_ownership_flags_and_wakeup_order() {
    let _guard = LOCK.lock().unwrap();
    for config in 0..4 {
        for operation in 0..4 {
            for locked in [0, 1, -9] {
                for current in [0, 1] {
                    for nonblock in [0, 1, -1] {
                        for bits in 0..8 {
                            for unrelated in [0, 0xdead0000] {
                                let flags = unrelated | (bits * 0x20);
                                if operation == 1 && config != 1 && flags & 0x40 == 0 {
                                    continue;
                                }
                                let input = Input {
                                    operation,
                                    locked,
                                    current,
                                    nonblock,
                                    flags,
                                    sleep_count: 3,
                                    sleep_flags: [flags | 0x80, flags | 0x80, unrelated | 0x80, 0],
                                    ..Input::default()
                                };
                                let result = compare(config, &input);
                                assert_eq!(result.process_lock, i32::from(locked != 0));
                                assert_eq!(result.flags & 0xffff0000, unrelated);
                                assert_eq!(result.list_lock, 0);
                                if operation == 2 {
                                    assert_eq!(result.flags & 0xe0, 0);
                                    assert_eq!(result.holder, 0);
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
fn seeded_transition_sleep_rechecks() {
    let _guard = LOCK.lock().unwrap();
    let mut seed = 0x22_6577252u64;
    for n in 0..20000 {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let f = (seed >> 32) as u32;
        let operation = if f & 1 == 0 { 0 } else { 3 };
        let flags = (f & !0xe0) | 0x40;
        let mut input = Input {
            operation,
            flags,
            current: ((f >> 1) & 1) as i32,
            locked: ((f >> 2) & 1) as i32,
            sleep_count: 4,
            sleep_flags: [flags | 0x80, flags | 0x80, flags | 0x80, flags & !0xe0],
            ..Input::default()
        };
        if n % 3 == 0 {
            input.sleep_flags[1] |= 0x20;
        }
        if n % 5 == 0 {
            input.nonblock = 1;
        }
        compare(n % 4, &input);
    }
}

#[test]
fn fork_spawn_syscall_security_error_and_lifetime_matrix() {
    let _guard = LOCK.lock().unwrap();
    let mut count = 0usize;
    for config in 0..4 {
        for operation in [4, 5] {
            for kind in [0, 1] {
                for uid in [0, 501, u32::MAX] {
                    for nprocs in [0, 98, 99, 100] {
                        for limit in [0, 7, 8, u64::MAX] {
                            for mac_error in [0, 1, 13, -7] {
                                for variation in 0..32 {
                                    let input = Input {
                                        operation,
                                        kind,
                                        uid,
                                        nprocs,
                                        limit,
                                        mac_error,
                                        clone_fail: variation & 1,
                                        parent_dead: (variation >> 1) & 1,
                                        thread_inactive: (variation >> 2) & 1,
                                        dtrace_hook: (variation >> 3) & 1,
                                        flags: 0x40
                                            | if variation & 16 != 0 {
                                                0x80 | 0xbeef0000
                                            } else {
                                                0
                                            },
                                        ..Input::default()
                                    };
                                    let global_full = (nprocs >= 99 && uid != 0) || nprocs >= 100;
                                    let user_full = uid != 0 && 8 > limit;
                                    if config == 3 && (global_full || user_full) {
                                        continue;
                                    }
                                    let result = compare(config, &input);
                                    count += 1;
                                    let expected_error = if global_full || user_full {
                                        35
                                    } else if config != 1 && mac_error != 0 {
                                        mac_error
                                    } else if input.clone_fail != 0 {
                                        35
                                    } else {
                                        0
                                    };
                                    assert_eq!(result.error, expected_error);
                                    assert_eq!(
                                        result.user_count,
                                        if expected_error == 0 { 8 } else { 7 }
                                    );
                                    assert_eq!(result.list_lock, 0);
                                    assert_eq!(result.process_lock, 0);
                                    if operation == 5 {
                                        assert_eq!(result.retval1, 0);
                                        assert_eq!(
                                            result.retval0,
                                            if expected_error == 0 { 173 } else { -77 }
                                        );
                                        if expected_error == 0 {
                                            assert_eq!(result.task_refs, 0);
                                            assert_eq!(result.thread_refs, 0);
                                            assert_eq!(result.signal_owned, 0);
                                            assert_eq!(result.flags & 0xe0, 0);
                                            assert_eq!(result.holder, 0);
                                        }
                                    } else {
                                        assert_eq!(
                                            result.child_out,
                                            if expected_error == 0 { 1 } else { 2 }
                                        );
                                        assert_eq!(result.task_refs, 1);
                                        assert_eq!(result.thread_refs, 1);
                                        if expected_error == 0 {
                                            assert_eq!(result.acflag, 1);
                                            let events =
                                                &result.events[..result.event_count as usize];
                                            assert_eq!(
                                                events.iter().any(|e| e.kind == 21),
                                                kind == 0
                                            ); // thread_dup
                                            assert_eq!(
                                                events.iter().any(|e| e.kind == 29),
                                                kind == 0
                                            ); // bank init
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(count > 50000);
}

#[test]
fn fatal_probe() {
    let Ok(mode) = std::env::var("XNU22_FATAL_MODE") else {
        return;
    };
    let variant: usize = std::env::var("XNU22_FATAL_VARIANT")
        .unwrap()
        .parse()
        .unwrap();
    let mut input = Input::default();
    let config = match mode.as_str() {
        "kind" => {
            input.kind = 99;
            0
        }
        "global" => {
            input.nprocs = 100;
            3
        }
        "user" => {
            input.limit = 0;
            3
        }
        "notransit" => {
            input.operation = 1;
            input.flags = 0;
            0
        }
        "holder" => {
            input.operation = 1;
            input.holder = 2;
            0
        }
        _ => panic!("unknown probe"),
    };
    let mut output = Output::default();
    unsafe {
        RUNS[config][variant](&input, &mut output);
    }
    panic!("native fatal path unexpectedly returned");
}

#[test]
#[cfg(unix)]
fn native_panic_and_assertion_policy_preserved() {
    use std::os::unix::process::ExitStatusExt;
    for mode in ["kind", "global", "user", "notransit", "holder"] {
        let mut messages = Vec::new();
        for variant in 0..5 {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "fatal_probe", "--nocapture"])
                .env("XNU22_FATAL_MODE", mode)
                .env("XNU22_FATAL_VARIANT", variant.to_string())
                .output()
                .unwrap();
            assert_eq!(
                output.status.signal(),
                Some(6),
                "mode={mode} variant={variant}: {output:?}"
            );
            messages.push(String::from_utf8_lossy(&output.stderr).into_owned());
        }
        assert_eq!(messages[0], messages[1]);
        assert_eq!(messages[0], messages[2]);
    }
}
