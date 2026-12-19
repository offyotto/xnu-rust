#![cfg(feature = "c-oracle")]
use core::ffi::c_void;
use std::ptr::NonNull;
use xnu_logmem::{logmem_required_size, Allocation, Error, Layout, LogMemory, Statistics};

extern "C" {
    fn oracle_create(cap: u32, min: u32, max: u32, page: usize) -> *mut c_void;
    fn oracle_disabled() -> *mut c_void;
    fn oracle_destroy(ctx: *mut c_void);
    fn oracle_required(cap: u32, min: u32, page: usize) -> usize;
    fn oracle_allocate(
        ctx: *mut c_void,
        requested: usize,
        rounded: *mut usize,
        locked: i32,
    ) -> usize;
    fn oracle_release(ctx: *mut c_void, offset: usize, amount: usize, locked: i32);
    fn oracle_stat(ctx: *mut c_void, n: u32) -> u32;
    fn oracle_map_byte(ctx: *mut c_void, n: usize) -> u8;
    fn oracle_is_ready(ctx: *mut c_void) -> i32;
    fn oracle_is_empty(ctx: *mut c_void) -> i32;
    fn oracle_maximum(ctx: *mut c_void) -> usize;
}
struct Oracle(NonNull<c_void>);
impl Oracle {
    fn new(cap: u32, min: u32, max: u32, page: usize) -> Self {
        // SAFETY: parameters are small valid orders, maximum < capacity and
        // page is a power of two. Oracle owns descriptor/backing allocations.
        Self(
            NonNull::new(unsafe { oracle_create(cap, min, max, page) })
                .expect("host oracle allocation"),
        )
    }
    fn disabled() -> Self {
        Self(NonNull::new(unsafe { oracle_disabled() }).expect("host oracle allocation"))
    }
    fn compare(&self, rust: &LogMemory<'_>) {
        let p = self.0.as_ptr();
        // SAFETY: the descriptor remains alive until Drop; statistic selectors
        // and byte indices are within the allocated descriptor/map.
        let c = unsafe {
            Statistics {
                allocations: oracle_stat(p, 0),
                failed_size: oracle_stat(p, 1),
                failed_full: oracle_stat(p, 2),
                failed_disabled: oracle_stat(p, 3),
                free_bytes: oracle_stat(p, 4),
            }
        };
        assert_eq!(rust.statistics(), c);
        assert_eq!(rust.is_ready(), unsafe { oracle_is_ready(p) } != 0);
        assert_eq!(rust.is_empty(), unsafe { oracle_is_empty(p) } != 0);
        assert_eq!(rust.maximum_size(), unsafe { oracle_maximum(p) });
        for (i, &byte) in rust.bitmap().iter().enumerate() {
            assert_eq!(byte, unsafe { oracle_map_byte(p, i) }, "tree byte {i}");
        }
    }
}
impl Drop for Oracle {
    fn drop(&mut self) {
        // SAFETY: this descriptor is owned by this non-Clone wrapper, and is
        // destroyed exactly once after all sequential calls finish.
        unsafe {
            oracle_destroy(self.0.as_ptr());
        }
    }
}

#[test]
fn layout_and_disabled_state_match_original_c() {
    for cap in 0..=18 {
        for min in 0..=cap {
            for page in [16, 4096, 16384] {
                assert_eq!(logmem_required_size(cap, min, page).unwrap(), unsafe {
                    oracle_required(cap, min, page)
                });
            }
        }
    }
    let oracle = Oracle::disabled();
    let mut rust = LogMemory::disabled();
    oracle.compare(&rust);
    for requested in [0, 1, 4096] {
        let mut amount = 0;
        assert_eq!(
            unsafe { oracle_allocate(oracle.0.as_ptr(), requested, &mut amount, 0) },
            usize::MAX
        );
        assert_eq!(amount, requested);
        assert!(matches!(rust.allocate(requested), Err(Error::Disabled)));
        oracle.compare(&rust);
    }
}

#[test]
fn allocation_traces_and_exact_tree_bytes_match_original_c() {
    let mut seed = 0x75cc_0027_ac9f_83b1_u64;
    for (cap, min, max, page) in [
        (6, 0, 4, 16),
        (8, 3, 6, 4096),
        (10, 2, 7, 16384),
        (14, 5, 10, 4096),
    ] {
        let layout = Layout::new(cap, min, max, page).unwrap();
        let mut backing = vec![0; layout.required_size()];
        let mut rust = LogMemory::new(&mut backing, layout).unwrap();
        let oracle = Oracle::new(cap, min, max, page);
        oracle.compare(&rust);
        let mut active = Vec::new();
        for step in 0..10000 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let locked = step % 2;
            if !active.is_empty() && seed.is_multiple_of(3) {
                let index = ((seed >> 24) as usize) % active.len();
                let (allocation, offset, size): (Allocation<'_>, usize, usize) =
                    active.swap_remove(index);
                unsafe {
                    oracle_release(oracle.0.as_ptr(), offset, size, locked);
                }
                rust.free(allocation).unwrap();
            } else {
                let requested = if step % 31 == 0 {
                    0
                } else if step % 29 == 0 {
                    layout.maximum_size() + 1
                } else {
                    ((seed >> 16) as usize % layout.maximum_size()) + 1
                };
                let mut rounded = 0;
                let offset =
                    unsafe { oracle_allocate(oracle.0.as_ptr(), requested, &mut rounded, locked) };
                match rust.allocate(requested) {
                    Ok(allocation) => {
                        assert_ne!(offset, usize::MAX);
                        assert_eq!((allocation.offset(), allocation.size()), (offset, rounded));
                        active.push((allocation, offset, rounded));
                    }
                    Err(Error::InvalidSize | Error::Full) => {
                        assert_eq!(offset, usize::MAX);
                        assert_eq!(rounded, requested);
                    }
                    other => panic!("unexpected Rust result: {other:?}"),
                }
            }
            oracle.compare(&rust);
        }
        while let Some((allocation, offset, size)) = active.pop() {
            unsafe {
                oracle_release(oracle.0.as_ptr(), offset, size, 0);
            }
            rust.free(allocation).unwrap();
            oracle.compare(&rust);
        }
        assert!(rust.is_empty());
    }
}
