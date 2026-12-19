#![cfg(feature = "reference-tests")]
use std::sync::Mutex;
use xnu_vfs_vnode::State;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct Transition {
    lflag: u32,
    vid: u32,
    iocount: i32,
    usecount: i32,
    deadfs: u32,
    owner: u32,
    error: i32,
    mounted: u32,
    unmounting: u32,
    tty: u32,
    references: u32,
    flag: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct Scenario {
    operation: u32,
    vid: u32,
    vflags: u32,
    iocount: i32,
    usecount: i32,
    writecount: i32,
    lflag: u32,
    flag: u32,
    vnodeid: u32,
    references: u32,
    deadtype: u32,
    nulldata: u32,
    owner: u32,
    mounted: u32,
    unmounting: u32,
    tty: u32,
    ubc: u32,
    sleeps: u32,
    inactives: u32,
    reclaim_iocount: i32,
    after_sleep: [Transition; 3],
    after_inactive: [Transition; 3],
}
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Snapshot {
    result: i32,
    panic: i32,
    iocount: i32,
    usecount: i32,
    lflag: u32,
    flag: u32,
    vid: u32,
    references: u32,
    locked: i32,
    holds: i32,
    onlist: i32,
    events: u32,
    sleeps: u32,
    inactives: u32,
    trace: [u64; 160],
}
type Run = unsafe extern "C" fn(*const Scenario, *mut Snapshot);
unsafe extern "C" {
    fn ref0_run(input: *const Scenario, output: *mut Snapshot);
    fn ref1_run(input: *const Scenario, output: *mut Snapshot);
    fn ref2_run(input: *const Scenario, output: *mut Snapshot);
    fn ref3_run(input: *const Scenario, output: *mut Snapshot);
    fn ref4_run(input: *const Scenario, output: *mut Snapshot);
    fn ref5_run(input: *const Scenario, output: *mut Snapshot);
    fn ref6_run(input: *const Scenario, output: *mut Snapshot);
    fn ref7_run(input: *const Scenario, output: *mut Snapshot);
    fn ref8_run(input: *const Scenario, output: *mut Snapshot);
    fn ref9_run(input: *const Scenario, output: *mut Snapshot);
    fn ref10_run(input: *const Scenario, output: *mut Snapshot);
    fn ref11_run(input: *const Scenario, output: *mut Snapshot);
}
static LOCK: Mutex<()> = Mutex::new(());
const RUN: [Run; 12] = [
    ref0_run, ref1_run, ref2_run, ref3_run, ref4_run, ref5_run, ref6_run, ref7_run, ref8_run,
    ref9_run, ref10_run, ref11_run,
];
fn run(index: usize, case: &Scenario) -> Snapshot {
    // SAFETY: snapshot is entirely integer fields/arrays, so all-zero is valid;
    // C initializes it completely and stores no pointers. Tests serialize C globals.
    let mut result = unsafe { std::mem::zeroed() };
    unsafe { RUN[index](case, &mut result) };
    result
}
fn compare(case: &Scenario) {
    for config in 0..4 {
        let expected = run(config * 3, case);
        for variant in 1..3 {
            let actual = run(config * 3 + variant, case);
            assert_eq!(
                actual, expected,
                "config={config}, variant={variant}, input={case:?}"
            );
        }
    }
}
fn initial(operation: u32) -> Scenario {
    let transition = Transition {
        vid: 17,
        iocount: 1,
        mounted: 1,
        ..Transition::default()
    };
    Scenario {
        operation,
        vid: 17,
        vnodeid: 17,
        iocount: 1,
        mounted: 1,
        sleeps: 3,
        inactives: 3,
        reclaim_iocount: -1,
        after_sleep: [transition; 3],
        after_inactive: [transition; 3],
        ..Scenario::default()
    }
}
fn lflags(bits: u32) -> u32 {
    (bits & 63) | ((bits & 64) << 1)
}
fn request_flags(bits: u32) -> u32 {
    let values = [0x20, 0x40, 0x400, 0x800, 0x08, 0x1000, 0x2000];
    values
        .iter()
        .enumerate()
        .filter(|(i, _)| bits & (1 << i) != 0)
        .map(|(_, x)| x)
        .sum()
}

#[test]
fn exhaustive_getiocount_state_and_request_contract() {
    let _guard = LOCK.lock().unwrap();
    assert_eq!(std::mem::size_of::<State>(), 28);
    for local in 0..128 {
        for requested in 0..128 {
            for profile in 0..8 {
                let mut c = initial(9);
                c.lflag = lflags(local) | 0x4000;
                c.vflags = request_flags(requested) | 0x8000_0000;
                c.iocount = profile as i32 % 3;
                c.owner = profile & 1;
                c.deadtype = (profile >> 1) & 1;
                c.nulldata = (profile >> 2) & 1;
                c.unmounting = (profile >> 2) & 1;
                c.mounted = u32::from(profile % 3 != 0);
                c.tty = (profile >> 1) & 1;
                c.vid += (profile >> 2) & 1;
                c.flag = if profile & 1 != 0 { 0x400_0000 } else { 0 };
                c.references = [0, 4, 5, 23, 24, 25, 254, 255][profile as usize];
                c.after_sleep[0].error = [0, 4, 85, 60][profile as usize % 4];
                c.after_sleep[0].vid += profile & 1;
                c.after_sleep[0].references = c.references;
                c.after_sleep[0].flag = c.flag;
                compare(&c);
            }
        }
    }
}

#[test]
fn actual_public_get_wrappers_and_entry_invariants() {
    let _guard = LOCK.lock().unwrap();
    for operation in 0..9 {
        for local in 0..128 {
            for profile in 0..32 {
                let mut c = initial(operation);
                c.lflag = lflags(local);
                c.vflags = request_flags(profile)
                    | (if profile & 8 != 0 { 0x4000 } else { 0 })
                    | (if profile & 16 != 0 { 4 } else { 0 });
                c.owner = profile & 1;
                c.iocount = (profile / 2) as i32 % 3;
                c.usecount = (profile / 3) as i32 % 2;
                c.writecount = (profile / 4) as i32 % 2;
                c.deadtype = (profile >> 1) & 1;
                c.nulldata = (profile >> 2) & 1;
                c.mounted = (profile >> 3) & 1;
                c.unmounting = (profile >> 4) & 1;
                c.tty = profile & 1;
                c.vid += (profile >> 4) & 1;
                compare(&c);
            }
        }
    }
    for operation in [0, 1] {
        for count in [i32::MIN, -1, 0, 1, i32::MAX - 1, i32::MAX] {
            let mut c = initial(operation);
            c.iocount = count;
            compare(&c);
        }
    }
}

#[test]
fn exhaustive_put_drop_reclaim_and_inactive_retry() {
    let _guard = LOCK.lock().unwrap();
    for operation in 10..14 {
        for local in 0..128 {
            for count in [-1, 0, 1, 2, i32::MAX] {
                for usecount in [-1, 0, 1, 7] {
                    for profile in 0..8 {
                        let mut c = initial(operation);
                        c.lflag = lflags(local);
                        c.iocount = count;
                        c.usecount = usecount;
                        c.ubc = profile & 1;
                        let t = &mut c.after_inactive[0];
                        t.vid += 1;
                        t.lflag = if profile & 2 != 0 { 0x20 } else { 0 };
                        t.usecount = (profile >> 2) as i32;
                        t.iocount = if profile == 3 { 2 } else { 1 };
                        if profile == 5 {
                            t.lflag |= 0x80;
                        }
                        if profile == 6 {
                            t.lflag |= 0x10;
                            t.deadfs = 1;
                        }
                        if profile == 7 {
                            c.reclaim_iocount = 0;
                        }
                        compare(&c);
                    }
                }
            }
        }
    }
}

#[test]
fn concrete_drain_order_aging_and_pager_deadlock_guards() {
    let _guard = LOCK.lock().unwrap();
    let mut c = initial(2); // getwithvid beats drain before unmount test
    c.lflag = 2;
    c.unmounting = 1;
    compare(&c);
    assert_eq!(run(1, &c).result, 0);
    c.operation = 3; // namecache drainok variant must report unmount
    compare(&c);
    assert_eq!(run(1, &c).result, 19);
    c = initial(9);
    c.owner = 1;
    c.lflag = 1;
    c.vflags = 0x40 | 0x400;
    compare(&c);
    assert_eq!(run(1, &c).result, 2); // nosuspend precedes owner/always
    c = initial(9);
    c.lflag = 6;
    c.tty = 1;
    c.after_sleep[0].error = 4;
    compare(&c);
    assert_eq!(run(1, &c).result, 4);
    assert!(run(1, &c).trace.contains(&((11_u64 << 32) | 20 | 0x100)));
    c.lflag = 2; // nontermination sleep deliberately ignores EINTR/PCATCH
    compare(&c);
    assert_eq!(run(1, &c).result, 0);
    assert!(run(1, &c).trace.contains(&((12_u64 << 32) | 20)));
    c = initial(12);
    c.lflag = 0x20;
    compare(&c);
    let trace = run(1, &c);
    assert!(trace.trace.contains(&(19_u64 << 32)));
    assert!(!trace.trace.contains(&(18_u64 << 32)));
    c.operation = 10;
    compare(&c);
    assert!(run(1, &c).trace.contains(&(18_u64 << 32)));
    for refs in 0..256 {
        for dirty in [0, 0x400_0000] {
            let mut c = initial(9);
            c.references = refs;
            c.flag = dirty;
            compare(&c);
            let expected = (refs + 1) & 255;
            let reset = expected >= 25 || dirty != 0 && expected >= 6;
            assert_eq!(run(1, &c).references, if reset { 0 } else { expected });
            c.operation = 7; // pager acquisition must not age
            compare(&c);
            assert_eq!(run(1, &c).references, refs);
        }
    }
}

#[test]
fn seeded_multisleep_and_inactive_lifecycles() {
    let _guard = LOCK.lock().unwrap();
    let mut seed = 0x6631_77ad_0049_u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed as u32
    };
    for index in 0..20_000 {
        let mut c = initial(if index & 1 == 0 { 9 } else { 10 + next() % 3 });
        c.lflag = if c.operation == 9 {
            1 + next() % 7
        } else {
            0x80
        };
        c.ubc = next() & 1;
        for (i, t) in c.after_sleep.iter_mut().enumerate() {
            t.lflag = if i == 2 {
                next() & 0x30
            } else {
                1 + next() % 7
            };
            t.error = if next() % 4 == 0 { 4 } else { 0 };
            t.tty = next() & 1;
            t.references = next() % 256;
            t.iocount = (next() % 3) as i32;
        }
        for (i, t) in c.after_inactive.iter_mut().enumerate() {
            t.lflag = if i == 2 {
                next() & 0x30
            } else {
                0x80 | (next() & 0x20)
            };
            t.usecount = if next() % 4 == 0 { 1 } else { 0 };
            t.iocount = if next() % 3 == 0 { 2 } else { 1 };
        }
        compare(&c);
    }
}
