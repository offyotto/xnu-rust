#![cfg(feature = "c-oracle")]
use std::ffi::c_void;
use xnu_blist::{Blist, Layout, Metadata};
unsafe extern "C" {
    fn oracle_create(blocks: u32) -> *mut c_void;
    fn oracle_destroy(list: *mut c_void);
    fn oracle_allocate(list: *mut c_void, count: u32) -> i32;
    fn oracle_free(list: *mut c_void, start: u32, count: u32);
    fn oracle_resize(list: *mut c_void, count: u32, free_new: i32) -> *mut c_void;
    fn oracle_stat(list: *mut c_void, which: i32) -> u32;
    fn oracle_value(list: *mut c_void, index: usize) -> u32;
    fn oracle_hint(list: *mut c_void, index: usize) -> i32;
}
struct Oracle(*mut c_void);
impl Drop for Oracle {
    fn drop(&mut self) {
        unsafe { oracle_destroy(self.0) }
    }
}
impl Oracle {
    fn new(blocks: u32) -> Self {
        let p = unsafe { oracle_create(blocks) };
        assert!(!p.is_null());
        Self(p)
    }
    fn allocate(&mut self, count: u32) -> Option<u32> {
        let result = unsafe { oracle_allocate(self.0, count) };
        if result < 0 {
            None
        } else {
            Some(result as u32)
        }
    }
    fn free(&mut self, start: u32, count: u32) {
        unsafe { oracle_free(self.0, start, count) }
    }
    fn resize(&mut self, blocks: u32, free_new: bool) {
        self.0 = unsafe { oracle_resize(self.0, blocks, free_new.into()) };
    }
    fn compare(&self, rust: &Blist<Vec<Metadata>>) {
        let l = rust.layout();
        for (i, value) in [
            l.blocks(),
            l.radix(),
            l.skip() as u32,
            l.metadata_len() as u32,
            rust.free_blocks(),
        ]
        .into_iter()
        .enumerate()
        {
            assert_eq!(unsafe { oracle_stat(self.0, i as i32) }, value, "stat {i}");
        }
        for (i, node) in rust.metadata().iter().enumerate() {
            assert_eq!(
                unsafe { oracle_value(self.0, i) },
                node.value(),
                "node {i} value"
            );
            assert_eq!(
                unsafe { oracle_hint(self.0, i) },
                node.big_hint(),
                "node {i} hint"
            );
        }
    }
}
fn create(blocks: u32) -> Blist<Vec<Metadata>> {
    Blist::new(
        blocks,
        vec![Metadata::ZERO; Layout::new(blocks).unwrap().metadata_len()],
    )
    .unwrap()
}
fn rng(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}

#[test]
fn source_layout_and_initialization_at_radix_boundaries() {
    let mut blocks = vec![
        1, 2, 3, 31, 32, 33, 63, 64, 65, 127, 128, 129, 511, 512, 513, 8191, 8192, 8193, 131071,
        131072, 131073, 2097151, 2097152, 2097153,
    ];
    let mut seed = 0x189a2b33u64;
    for _ in 0..800 {
        blocks.push((rng(&mut seed) % 100_000 + 1) as u32);
    }
    for size in blocks {
        let r = create(size);
        let c = Oracle::new(size);
        c.compare(&r);
    }
}

#[test]
fn all_single_leaf_maps_in_16_bit_projection_and_all_counts() {
    for bits in 0u32..=u16::MAX as u32 {
        for count in 1..=32 {
            let mut r = create(32);
            let mut c = Oracle::new(32);
            for bit in 0..16 {
                if bits & (1 << bit) != 0 {
                    r.free(bit, 1).unwrap();
                    c.free(bit, 1);
                }
            }
            assert_eq!(
                r.allocate(count).unwrap(),
                c.allocate(count),
                "bitmap={bits:x}, count={count}"
            );
            c.compare(&r);
        }
    }
}

#[test]
fn complete_metadata_and_choices_match_under_mixed_sequences() {
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    for size in [
        1, 2, 31, 32, 33, 127, 128, 511, 512, 513, 1024, 8191, 8192, 8193, 32768, 131072, 131073,
    ] {
        let mut rust = create(size);
        let mut c = Oracle::new(size);
        rust.free(0, size).unwrap();
        c.free(0, size);
        let mut free = vec![true; size as usize];
        c.compare(&rust);
        for step in 0..20_000 {
            let r = rng(&mut seed);
            if r % 4 < 3 {
                let count = ((r >> 8) % 32 + 1) as u32;
                let rr = rust.allocate(count).unwrap();
                let cr = c.allocate(count);
                assert_eq!(rr, cr, "size={size}, step={step}, count={count}");
                if let Some(first) = rr {
                    free[first as usize..(first + count) as usize].fill(false);
                }
            } else {
                let start = (r >> 16) as usize % free.len();
                let end = (start + 1 + (r >> 32) as usize % 1024).min(free.len());
                // Send only allocated runs to C, never invalid-input tests.
                let mut pos = start;
                while pos < end {
                    while pos < end && free[pos] {
                        pos += 1;
                    }
                    let begin = pos;
                    while pos < end && !free[pos] {
                        pos += 1;
                    }
                    if begin < pos {
                        rust.free(begin as u32, (pos - begin) as u32).unwrap();
                        c.free(begin as u32, (pos - begin) as u32);
                        free[begin..pos].fill(true);
                    }
                }
            }
            if step % 97 == 0 {
                c.compare(&rust);
            }
        }
        c.compare(&rust);
    }
}

#[test]
fn resized_map_and_hint_rebuild_match_the_actual_copy_algorithm() {
    let mut seed = 0xf18a_4452_2039_fa11u64;
    for initial in [1, 32, 33, 128, 511, 512, 513, 8192, 8193, 32769] {
        let mut rust = create(initial);
        let mut c = Oracle::new(initial);
        for _ in 0..250 {
            let size = rust.blocks();
            // Randomize reserved/free ranges without violating C preconditions.
            for start in 0..size {
                if rng(&mut seed).is_multiple_of(4) && !rust.is_free(start).unwrap() {
                    rust.free(start, 1).unwrap();
                    c.free(start, 1);
                }
            }
            for _ in 0..40 {
                let count = (rng(&mut seed) % 32 + 1) as u32;
                assert_eq!(rust.allocate(count).unwrap(), c.allocate(count));
            }
            let new_size = [1, 31, 32, 33, 511, 512, 513, 8191, 8192, 8193, 32769]
                [rng(&mut seed) as usize % 11];
            let free_new = rng(&mut seed) & 1 != 0;
            let backing = vec![Metadata::ZERO; Layout::new(new_size).unwrap().metadata_len()];
            rust = rust.resized_into(new_size, backing, free_new).unwrap();
            c.resize(new_size, free_new);
            c.compare(&rust);
            for _ in 0..20 {
                let count = (rng(&mut seed) % 32 + 1) as u32;
                assert_eq!(rust.allocate(count).unwrap(), c.allocate(count));
            }
        }
    }
}

#[test]
fn diagnostic_print_matches_original_debug_traversal() {
    unsafe extern "C" {
        fn oracle_print(list: *mut c_void, buffer: *mut u8, capacity: usize) -> usize;
    }
    for size in [1, 32, 33, 511, 512, 513, 8192, 8193] {
        let mut rust = create(size);
        let mut c = Oracle::new(size);
        for step in 0..80 {
            if step == 1 {
                rust.free(0, size).unwrap();
                c.free(0, size);
            } else if step > 1 {
                let count = step % 32 + 1;
                assert_eq!(rust.allocate(count).unwrap(), c.allocate(count));
            }
            let mut result = String::new();
            rust.write_tree(&mut result).unwrap();
            let len = unsafe { oracle_print(c.0, std::ptr::null_mut(), 0) };
            let mut buffer = vec![0; len + 1];
            assert_eq!(
                unsafe { oracle_print(c.0, buffer.as_mut_ptr(), buffer.len()) },
                len
            );
            assert_eq!(
                result.as_bytes(),
                &buffer[..len],
                "size={size}, step={step}"
            );
            assert_eq!(buffer[len], 0);
        }
    }
}

#[cfg(feature = "alloc")]
#[test]
fn real_vmem_consumer_identifier_growth_and_reuse_match() {
    use xnu_blist::Identifiers;
    unsafe extern "C" {
        fn oracle_ids_create(blocks: u32, base: u32) -> *mut c_void;
        fn oracle_ids_destroy(ids: *mut c_void);
        fn oracle_ids_allocate(ids: *mut c_void, count: u32) -> u32;
        fn oracle_ids_free(ids: *mut c_void, first: u32, count: u32);
        fn oracle_ids_list(ids: *mut c_void) -> *mut c_void;
    }
    struct Ids(*mut c_void);
    impl Drop for Ids {
        fn drop(&mut self) {
            unsafe { oracle_ids_destroy(self.0) }
        }
    }
    let mut seed = 0x1892_483a_12f0_cab9u64;
    for (size, base) in [(32, 0), (32, 1), (128, 1), (128, 32), (10_000, 1)] {
        let mut rust = Identifiers::try_new(size, base).unwrap();
        let c = Ids(unsafe { oracle_ids_create(size, base) });
        let mut live = Vec::new();
        for step in 0..20_000 {
            let r = rng(&mut seed);
            if live.is_empty() || r % 5 < 3 {
                let count = ((r >> 8) % 32 + 1) as u32;
                let ri = rust.allocate(count).unwrap();
                let ci = unsafe { oracle_ids_allocate(c.0, count) };
                assert_eq!(ri, ci);
                live.push((ri, count));
            } else {
                let which = (r >> 16) as usize % live.len();
                let (first, count) = live.swap_remove(which);
                rust.free(first, count).unwrap();
                unsafe { oracle_ids_free(c.0, first, count) };
            }
            if step % 31 == 0 {
                let borrowed = std::mem::ManuallyDrop::new(Oracle(unsafe { oracle_ids_list(c.0) }));
                borrowed.compare(rust.list());
            }
        }
    }
}
