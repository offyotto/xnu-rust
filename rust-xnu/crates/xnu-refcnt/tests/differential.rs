#![cfg(feature = "c-reference")]
use std::sync::{
    atomic::{AtomicBool, AtomicU64, Ordering},
    Mutex,
};
use xnu_refcnt::{
    group::{Group, Log, Operation, TrackedMaskedRefCount},
    percpu::PerCpu,
    MaskedRefCount, RefCount, MAX_COUNT,
};
static ORACLE: Mutex<()> = Mutex::new(());
unsafe extern "C" {
    fn reference_regular(word: *mut u32, op: u32, arg: u32) -> u32;
    fn reference_mask(word: *mut u32, bits: u32, op: u32, arg: u32) -> u32;
    fn reference_pcpu_new(cpus: u32) -> *mut core::ffi::c_void;
    fn reference_pcpu(ptr: *mut core::ffi::c_void, cpus: u32, cpu: u32, op: u32) -> u32;
    fn reference_pcpu_slot(ptr: *mut core::ffi::c_void, cpu: u32) -> u64;
    fn reference_size() -> usize;
    fn reference_align() -> usize;
    fn reference_group_new(
        count: u32,
        bits: u32,
        flags: u32,
        enabled: bool,
        leaf_always: bool,
        parent_always: bool,
        logger: u32,
    );
    fn reference_group_action(bits: u32, op: u32, arg: u32) -> u32;
    fn reference_group_stats(group: u32, out: *mut u64);
    fn reference_events(out: *mut u64) -> u32;
}
fn random(seed: &mut u64) -> u32 {
    *seed = seed
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*seed >> 32) as u32
}

#[test]
fn native_counter_layout() {
    let _lock = ORACLE.lock().unwrap();
    unsafe {
        assert_eq!(std::mem::size_of::<RefCount>(), reference_size());
        assert_eq!(std::mem::align_of::<RefCount>(), reference_align());
    }
    assert_eq!(
        std::mem::size_of::<RefCount>(),
        std::mem::size_of::<MaskedRefCount<26>>()
    );
}

#[test]
fn ordinary_operations_follow_pinned_c() {
    let _lock = ORACLE.lock().unwrap();
    let mut seed = 1391;
    let mut c = 1;
    let mut r = RefCount::new(1);
    for _ in 0..150_000 {
        let mut op = random(&mut seed) % 11;
        if c == 0 {
            op = if op < 4 { 0 } else { 3 };
        }
        if c > 1000 && matches!(op, 1 | 2 | 3 | 4 | 7 | 8) {
            op = 5;
        }
        let arg = if op == 0 {
            random(&mut seed) % 100 + 1
        } else if matches!(op, 2 | 8) {
            random(&mut seed) % c + 1
        } else {
            random(&mut seed) % (c + 5) + 1
        };
        let result = match op {
            0 => {
                r = RefCount::new(arg);
                0
            }
            1 => {
                r.retain();
                0
            }
            2 => {
                r.retain_floor(arg);
                0
            }
            3 => r.retain_try() as u32,
            4 => r.retain_floor_try(arg) as u32,
            5 => r.release(),
            6 => r.release_relaxed(),
            7 => {
                r.retain_locked();
                0
            }
            8 => {
                r.retain_floor_locked(arg);
                0
            }
            9 => r.release_locked(),
            10 => r.release_explicit(Ordering::SeqCst, Ordering::SeqCst),
            _ => unreachable!(),
        };
        let reference = unsafe { reference_regular(&mut c, op, arg) };
        assert_eq!(result, reference, "op={op}");
        assert_eq!(r.count(), c, "op={op}");
    }
    for count in [MAX_COUNT - 3, MAX_COUNT - 2, MAX_COUNT - 1] {
        let mut c = count;
        let r = RefCount::new(count);
        r.retain();
        unsafe {
            reference_regular(&mut c, 1, 0);
        }
        assert_eq!(r.count(), c);
        assert_eq!(r.release(), unsafe { reference_regular(&mut c, 5, 0) });
    }
}

fn masked<const B: u32>() {
    let mut seed = u64::from(B) + 337;
    let n = 1 << B;
    let mut c = 0;
    let mut r = MaskedRefCount::<B>::new(1, 0);
    unsafe {
        reference_mask(&mut c, B, 0, 1);
    }
    for _ in 0..4000 {
        let mut op = random(&mut seed) % 11;
        let mut arg = 0;
        if c >> B == 0 {
            op = if op < 4 { 0 } else { 3 };
        }
        if c >= MAX_COUNT || c >> B > 100 {
            op = 5;
        }
        if op == 9 && c >> B < 2 {
            op = 5;
        }
        if op == 10 && c >> B != 1 {
            op = 6;
        }
        if op == 0 {
            arg = random(&mut seed) % (MAX_COUNT >> B).min(20) + 1;
            c = random(&mut seed) & (n - 1);
        } else if matches!(op, 3 | 4) {
            arg = if random(&mut seed) & 1 == 0 {
                random(&mut seed) & (n - 1)
            } else {
                1 << (random(&mut seed) % 32)
            };
        }
        let result = match op {
            0 => {
                r = MaskedRefCount::new(arg, c);
                0
            }
            1 => {
                r.retain();
                0
            }
            2 => {
                r.retain_acquire();
                0
            }
            3 => r.retain_try(arg),
            4 => r.retain_try_acquire(arg) as u32,
            5 => r.release_raw(),
            6 => r.release_raw_relaxed(),
            7 => r.release(),
            8 => r.release_relaxed(),
            9 => r.release_live_raw(),
            10 => r.release_last_raw(),
            _ => unreachable!(),
        };
        let reference = unsafe { reference_mask(&mut c, B, op, arg) };
        assert_eq!(result, reference, "B={B} op={op}");
        assert_eq!(r.raw(), c, "B={B} op={op}");
    }
}
#[test]
fn every_mask_width_follows_pinned_c() {
    let _lock = ORACLE.lock().unwrap();
    macro_rules! each { ($($b:literal),*) => {$(masked::<$b>();)*}; }
    each!(
        0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,
        25, 26
    );
}

#[test]
fn percpu_storage_and_lifecycle_follow_pinned_c() {
    let _lock = ORACLE.lock().unwrap();
    let mut seed = 34102;
    for cpus in [1, 2, 3, 4, 7, 16, 31] {
        for _case in 0..40 {
            let mut storage: Vec<_> = (0..cpus).map(|_| AtomicU64::new(0)).collect();
            let r = PerCpu::new(&mut storage, None, None);
            let c = unsafe { reference_pcpu_new(cpus) };
            let mut refs = 1u32;
            let mut live = true;
            for step in 0..1500 {
                let cpu = random(&mut seed) % cpus;
                let mut op = random(&mut seed) % 5;
                if step == 800 {
                    op = 5;
                } else if refs == 0 {
                    op = 2;
                } else if live && refs == 1 {
                    op = 1;
                }
                if refs > 100 && matches!(op, 1 | 2) {
                    op = 4;
                }
                if op == 3 && refs == 1 {
                    op = 4;
                }
                let result = match op {
                    0 => r.count(),
                    1 => {
                        r.retain(cpu as usize);
                        refs += 1;
                        0
                    }
                    2 => {
                        let success = r.retain_try(cpu as usize);
                        refs += u32::from(success);
                        u32::from(success)
                    }
                    3 => {
                        r.release_live(cpu as usize);
                        refs -= 1;
                        0
                    }
                    4 => {
                        let result = r.release(cpu as usize);
                        refs -= 1;
                        result
                    }
                    5 => {
                        live = false;
                        refs -= 1;
                        r.kill()
                    }
                    _ => unreachable!(),
                };
                assert_eq!(
                    result,
                    unsafe { reference_pcpu(c, cpus, cpu, op) },
                    "cpus={cpus} step={step} op={op}"
                );
                assert_eq!(r.count(), if live { MAX_COUNT } else { refs });
                for cpu in 0..cpus {
                    assert_eq!(
                        r.raw_slot(cpu as usize),
                        unsafe { reference_pcpu_slot(c, cpu) },
                        "cpu={cpu} op={op}"
                    );
                }
            }
            while refs != 0 {
                refs -= 1;
                let cpu = random(&mut seed) % cpus;
                assert_eq!(r.release(cpu as usize), refs);
                assert_eq!(unsafe { reference_pcpu(c, cpus, cpu, 4) }, refs);
            }
            r.wait_for_death();
            unsafe {
                reference_pcpu(c, cpus, 0, 7);
                reference_pcpu(c, cpus, 0, 6);
            }
            r.destroy();
        }
    }
}

struct Events<'a> {
    events: Mutex<Vec<[u64; 3]>>,
    enabled: &'a AtomicBool,
}
impl Log for Events<'_> {
    fn initialize(&self, _: &str) {
        self.enabled.store(true, Ordering::Relaxed);
        self.events.lock().unwrap().push([0, 0, 0]);
    }
    fn record(&self, id: usize, op: Operation) {
        self.events.lock().unwrap().push([1, id as u64, op as u64]);
    }
    fn erase(&self, id: usize) {
        self.events.lock().unwrap().push([2, id as u64, 0]);
    }
    fn finalize(&self) {
        self.events.lock().unwrap().push([3, 0, 0]);
    }
}
fn compare_groups(leaf: &Group<'_>, parent: &Group<'_>, root: &Group<'_>) {
    for (i, group) in [leaf, parent, root].iter().enumerate() {
        let mut c = [0u64; 4];
        unsafe {
            reference_group_stats(i as u32, c.as_mut_ptr());
        }
        let s = group.snapshot();
        assert_eq!(
            [
                s.children as u64,
                s.count as u64,
                s.retain_total,
                s.release_total
            ],
            c
        );
    }
}
fn compare_events(events: &Events<'_>) {
    let mut c = vec![0u64; 60_000];
    let count = unsafe { reference_events(c.as_mut_ptr()) } as usize;
    let c: Vec<_> = c[..count * 3]
        .chunks_exact(3)
        .map(|v| [v[0], v[1], v[2]])
        .collect();
    assert_eq!(*events.events.lock().unwrap(), c);
}
fn group_case<const B: u32>(
    initial: bool,
    leaf_always: bool,
    parent_always: bool,
    logger: u32,
    flags: u32,
) {
    let enabled = AtomicBool::new(initial);
    let events = Events {
        events: Mutex::new(Vec::new()),
        enabled: &enabled,
    };
    let root = Group::new(
        "all",
        None,
        &enabled,
        false,
        if logger == 3 { Some(&events) } else { None },
    );
    let parent = Group::new(
        "parent",
        Some(&root),
        &enabled,
        parent_always,
        if logger == 2 { Some(&events) } else { None },
    );
    let leaf = Group::new(
        "leaf",
        Some(&parent),
        &enabled,
        leaf_always,
        if logger == 1 { Some(&events) } else { None },
    );
    let r = TrackedMaskedRefCount::<B>::new(2, flags, leaf.tracker(42));
    unsafe {
        reference_group_new(2, B, flags, initial, leaf_always, parent_always, logger);
    }
    compare_groups(&leaf, &parent, &root);
    compare_events(&events);
    for op in [1, 2, 3, 4, 5, 6, 5, 6, 5, 6] {
        let result = match op {
            1 => {
                r.retain();
                0
            }
            2 => {
                r.retain_acquire();
                0
            }
            3 => r.retain_try(0),
            4 => r.retain_try_acquire(0) as u32,
            5 => r.release_raw(),
            6 => r.release_raw_relaxed(),
            _ => unreachable!(),
        };
        assert_eq!(result, unsafe { reference_group_action(B, op, 0) });
        compare_groups(&leaf, &parent, &root);
        compare_events(&events);
    }
    leaf.finalize_log();
    parent.finalize_log();
    root.finalize_log();
    unsafe {
        reference_group_action(B, 7, 0);
    }
    compare_events(&events);
}
#[test]
fn debug_groups_and_logging_follow_pinned_c() {
    let _lock = ORACLE.lock().unwrap();
    for initial in [false, true] {
        for leaf_always in [false, true] {
            for parent_always in [false, true] {
                for logger in 0..4 {
                    group_case::<0>(initial, leaf_always, parent_always, logger, 0);
                    group_case::<3>(initial, leaf_always, parent_always, logger, 0);
                    group_case::<3>(initial, leaf_always, parent_always, logger, 7);
                }
            }
        }
    }
}
