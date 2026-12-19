#![cfg(feature = "c-reference")]
use core::ffi::c_void;
use std::{
    mem::{align_of, offset_of, size_of},
    sync::atomic::{AtomicU8, Ordering},
};
use xnu_logmem_abi::View;

#[derive(Clone, Copy)]
struct Api {
    create: unsafe extern "C" fn(usize, usize, usize, usize) -> *mut c_void,
    disabled: unsafe extern "C" fn() -> *mut c_void,
    destroy: unsafe extern "C" fn(*mut c_void),
    allocate: unsafe extern "C" fn(*mut c_void, *mut usize, u32) -> usize,
    release: unsafe extern "C" fn(*mut c_void, usize, usize, u32),
    stat: unsafe extern "C" fn(*mut c_void, u32) -> u32,
    set_stat: unsafe extern "C" fn(*mut c_void, u32, u32),
    map: unsafe extern "C" fn(*mut c_void, usize) -> u8,
    lock: unsafe extern "C" fn(*mut c_void, u32) -> u32,
    memory: unsafe extern "C" fn(*mut c_void) -> *mut u8,
    geometry: unsafe extern "C" fn(*mut c_void, u32) -> usize,
    abi: unsafe extern "C" fn(u32) -> usize,
}
macro_rules! api {
    ($module:ident) => {
        mod $module {
            use super::*;
            extern "C" {
                #[link_name=concat!(stringify!($module),"_create")]
                fn create(a: usize, b: usize, c: usize, d: usize) -> *mut c_void;
                #[link_name=concat!(stringify!($module),"_disabled")]
                fn disabled() -> *mut c_void;
                #[link_name=concat!(stringify!($module),"_destroy")]
                fn destroy(a: *mut c_void);
                #[link_name=concat!(stringify!($module),"_allocate")]
                fn allocate(a: *mut c_void, b: *mut usize, c: u32) -> usize;
                #[link_name=concat!(stringify!($module),"_release")]
                fn release(a: *mut c_void, b: usize, c: usize, d: u32);
                #[link_name=concat!(stringify!($module),"_stat")]
                fn stat(a: *mut c_void, b: u32) -> u32;
                #[link_name=concat!(stringify!($module),"_set_stat")]
                fn set_stat(a: *mut c_void, b: u32, c: u32);
                #[link_name=concat!(stringify!($module),"_map_byte")]
                fn map(a: *mut c_void, b: usize) -> u8;
                #[link_name=concat!(stringify!($module),"_lock_info")]
                fn lock(a: *mut c_void, b: u32) -> u32;
                #[link_name=concat!(stringify!($module),"_memory")]
                fn memory(a: *mut c_void) -> *mut u8;
                #[link_name=concat!(stringify!($module),"_geometry")]
                fn geometry(a: *mut c_void, b: u32) -> usize;
                #[link_name=concat!(stringify!($module),"_abi")]
                fn abi(a: u32) -> usize;
            }
            pub(super) const API: Api = Api {
                create,
                disabled,
                destroy,
                allocate,
                release,
                stat,
                set_stat,
                map,
                lock,
                memory,
                geometry,
                abi,
            };
        }
    };
}
api!(original);
api!(fallback);
api!(candidate);
struct Arena {
    api: Api,
    p: *mut c_void,
}
impl Drop for Arena {
    fn drop(&mut self) {
        unsafe { (self.api.destroy)(self.p) }
    }
}
impl Arena {
    fn new(api: Api, cap: usize, min: usize, max: usize, page: usize) -> Self {
        let p = unsafe { (api.create)(cap, min, max, page) };
        assert!(!p.is_null());
        Self { api, p }
    }
    fn disabled(api: Api) -> Self {
        let p = unsafe { (api.disabled)() };
        assert!(!p.is_null());
        Self { api, p }
    }
    fn allocate(&self, amount: usize, lock: u32) -> (usize, usize) {
        let mut size = amount;
        let off = unsafe { (self.api.allocate)(self.p, &mut size, lock) };
        (off, size)
    }
    fn free(&self, off: usize, size: usize, lock: u32) {
        unsafe { (self.api.release)(self.p, off, size, lock) }
    }
    fn compare(&self, other: &Self, bytes: usize) {
        unsafe {
            for i in 0..5 {
                assert_eq!(
                    (self.api.stat)(self.p, i),
                    (other.api.stat)(other.p, i),
                    "stat {i}"
                );
            }
            for i in 0..5 {
                assert_eq!(
                    (self.api.geometry)(self.p, i),
                    (other.api.geometry)(other.p, i),
                    "geometry {i}"
                );
            }
            for i in 0..12 {
                assert_eq!(
                    (self.api.lock)(self.p, i),
                    (other.api.lock)(other.p, i),
                    "lock trace {i}"
                );
            }
            for i in 0..bytes {
                assert_eq!(
                    (self.api.map)(self.p, i),
                    (other.api.map)(other.p, i),
                    "bitmap {i}"
                );
            }
        }
    }
}
#[test]
fn immutable_native_fallback_and_candidate_match_traces() {
    for (cap, min, max, page) in [
        (6, 0, 4, 16),
        (8, 3, 6, 4096),
        (10, 2, 7, 16384),
        (14, 5, 10, 4096),
    ] {
        let a = Arena::new(original::API, cap, min, max, page);
        let b = Arena::new(fallback::API, cap, min, max, page);
        let c = Arena::new(candidate::API, cap, min, max, page);
        let map_bytes = ((1usize << (cap - min + 1)) / 8).max(1);
        let mut active = vec![];
        let mut seed = 0x8275_77ab_1579_ef91u64;
        for step in 0..20000 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let lock = step % 2;
            if !active.is_empty() && seed.is_multiple_of(3) {
                let i = ((seed >> 24) as usize) % active.len();
                let (off, size) = active.swap_remove(i);
                for x in [&a, &b, &c] {
                    x.free(off, size, lock);
                }
            } else {
                let request = if step % 31 == 0 {
                    0
                } else if step % 29 == 0 {
                    (1 << max) + 1
                } else {
                    ((seed >> 16) as usize % (1 << max)) + 1
                };
                let value = a.allocate(request, lock);
                assert_eq!(value, b.allocate(request, lock));
                assert_eq!(value, c.allocate(request, lock));
                if value.0 != usize::MAX {
                    active.push(value);
                }
            }
            a.compare(&b, map_bytes);
            a.compare(&c, map_bytes);
        }
        for (off, size) in active {
            for x in [&a, &b, &c] {
                x.free(off, size, 1);
            }
        }
        a.compare(&b, map_bytes);
        a.compare(&c, map_bytes);
        unsafe {
            assert_eq!((c.api.stat)(c.p, 4), 1 << cap);
        }
    }
}
#[test]
fn disabled_counter_wrap_and_exact_private_abi() {
    let a = Arena::disabled(original::API);
    let b = Arena::disabled(fallback::API);
    let c = Arena::disabled(candidate::API);
    for arena in [&a, &b, &c] {
        unsafe {
            (arena.api.set_stat)(arena.p, 0, u32::MAX);
            (arena.api.set_stat)(arena.p, 3, u32::MAX);
        }
    }
    for amount in [0, 1, 4096] {
        let value = a.allocate(amount, 1);
        assert_eq!(value, b.allocate(amount, 1));
        assert_eq!(value, c.allocate(amount, 1));
        assert_eq!(value, (usize::MAX, amount));
        a.compare(&b, 0);
        a.compare(&c, 0);
    }
    let expected = [
        size_of::<View>(),
        align_of::<View>(),
        offset_of!(View, memory),
        offset_of!(View, bitmap),
        offset_of!(View, capacity_order),
        offset_of!(View, minimum_order),
        offset_of!(View, maximum_order),
        offset_of!(View, counters),
    ];
    for api in [original::API, fallback::API, candidate::API] {
        for (i, value) in expected.iter().enumerate() {
            assert_eq!(unsafe { (api.abi)(i as u32) }, *value);
        }
    }
}
#[test]
fn native_lock_brackets_only_metadata_and_counters_wrap() {
    for api in [original::API, fallback::API, candidate::API] {
        let a = Arena::new(api, 8, 2, 6, 4096);
        let (off, size) = a.allocate(17, 1);
        assert_eq!((off, size), (0, 32));
        unsafe {
            assert_eq!((api.lock)(a.p, 2), 1); // attempts increment before lock
            assert_eq!((api.lock)(a.p, 6), 256); // free bytes before lock
            assert_eq!((api.lock)(a.p, 11), 256); // free bytes before unlock
            assert_eq!((api.stat)(a.p, 4), 224); // subtract after unlock
        }
        a.free(off, size, 1);
        unsafe {
            assert_eq!((api.lock)(a.p, 6), 224);
            assert_eq!((api.lock)(a.p, 11), 224);
            assert_eq!((api.stat)(a.p, 4), 256);
            (api.set_stat)(a.p, 0, u32::MAX);
            (api.set_stat)(a.p, 1, u32::MAX);
        }
        assert_eq!(a.allocate(0, 1), (usize::MAX, 0));
        unsafe {
            assert_eq!((api.stat)(a.p, 0), 0);
            assert_eq!((api.stat)(a.p, 1), 0);
            assert_eq!((api.lock)(a.p, 0), 2);
        }
    }
}
#[test]
fn concurrent_actual_native_entries_preserve_live_payloads() {
    let arena = Arena::new(candidate::API, 14, 4, 8, 4096);
    let context = arena.p as usize;
    let occupancy: Vec<_> = (0..1024).map(|_| AtomicU8::new(0)).collect();
    std::thread::scope(|scope| {
        for thread in 0..8u8 {
            let occupancy = &occupancy;
            scope.spawn(move || {
                let p = context as *mut c_void;
                let memory = unsafe { (candidate::API.memory)(p) };
                for step in 0..4000 {
                    let mut amount = ((step * 17 + thread as usize) % 128) + 1;
                    let off = unsafe { (candidate::API.allocate)(p, &mut amount, 1) };
                    if off == usize::MAX {
                        std::thread::yield_now();
                        continue;
                    }
                    for entry in &occupancy[off / 16..(off + amount) / 16] {
                        assert_eq!(entry.swap(1, Ordering::AcqRel), 0);
                    }
                    // Exactly this live allocation is borrowed, never the arena.
                    let payload =
                        unsafe { std::slice::from_raw_parts_mut(memory.add(off), amount) };
                    payload.fill(thread + 1);
                    std::thread::yield_now();
                    assert!(payload.iter().all(|&b| b == thread + 1));
                    for entry in &occupancy[off / 16..(off + amount) / 16] {
                        assert_eq!(entry.swap(0, Ordering::AcqRel), 1);
                    }
                    unsafe { (candidate::API.release)(p, off, amount, 1) };
                }
            });
        }
    });
    unsafe {
        assert_eq!((arena.api.stat)(arena.p, 0), 32000);
        assert_eq!((arena.api.stat)(arena.p, 4), 1 << 14);
        for i in 0..256 {
            assert_eq!((arena.api.map)(arena.p, i), 0);
        }
        assert_eq!((arena.api.lock)(arena.p, 0), (arena.api.lock)(arena.p, 1));
    }
}
