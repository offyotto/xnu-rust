#![cfg(feature = "c-oracle")]

use core::ffi::c_void;
use xnu_ipc::*;
use xnu_ipc_hash::{TYPE_MASK, entry_generation, make_name, name_index};

#[derive(Default, Debug, Clone, Copy, Eq, PartialEq)]
#[repr(C)]
struct Outcome {
    code: i32,
    name: u32,
    index: u32,
}
unsafe extern "C" {
    fn xnu20_space_new(count: u32, seed: u32) -> *mut c_void;
    fn xnu20_space_free(space: *mut c_void);
    fn xnu20_set_meta(space: *mut c_void, field: u32, value: u32);
    fn xnu20_set_entry(space: *mut c_void, index: u32, object: usize, bits: u32, request: u32);
    fn xnu20_dump(space: *mut c_void, out: *mut u64) -> u32;
    fn xnu20_reference_dispatch(
        space: *mut c_void,
        op: u32,
        name: u32,
        object: usize,
        needed: u32,
        out: *mut Outcome,
    );
    fn xnu20_bridge_dispatch(
        space: *mut c_void,
        op: u32,
        name: u32,
        object: usize,
        needed: u32,
        out: *mut Outcome,
    );
}
struct Pair {
    original: *mut c_void,
    candidate: *mut c_void,
    steps: u64,
}
impl Pair {
    fn new(count: u32, seed: u32) -> Self {
        Self {
            original: unsafe { xnu20_space_new(count, seed) },
            candidate: unsafe { xnu20_space_new(count, seed) },
            steps: 0,
        }
    }
    fn dump(&self, p: *mut c_void) -> Vec<u64> {
        let mut words = vec![0; 1024];
        let n = unsafe { xnu20_dump(p, words.as_mut_ptr()) } as usize;
        assert!(n <= words.len());
        words.truncate(n);
        words
    }
    fn check(&self) {
        assert_eq!(
            self.dump(self.original),
            self.dump(self.candidate),
            "step {}",
            self.steps
        );
    }
    fn call(&mut self, op: u32, name: u32, object: usize, needed: u32) -> Outcome {
        let mut a = Outcome::default();
        let mut b = Outcome::default();
        unsafe {
            xnu20_reference_dispatch(self.original, op, name, object, needed, &mut a);
            xnu20_bridge_dispatch(self.candidate, op, name, object, needed, &mut b);
        }
        self.steps += 1;
        assert_eq!(a, b, "step {}, op {op}, name {name:x}", self.steps);
        self.check();
        a
    }
    fn meta(&mut self, field: u32, value: u32) {
        unsafe {
            xnu20_set_meta(self.original, field, value);
            xnu20_set_meta(self.candidate, field, value);
        }
    }
    fn set_entry(&mut self, i: u32, o: usize, b: u32, r: u32) {
        unsafe {
            xnu20_set_entry(self.original, i, o, b, r);
            xnu20_set_entry(self.candidate, i, o, b, r);
        }
    }
    fn bits(&self, i: u32) -> u32 {
        self.dump(self.original)[21 + i as usize * 5 + 1] as u32
    }
    fn locked(&self) -> bool {
        self.dump(self.original)[10] != 0
    }
    fn count(&self) -> u32 {
        self.dump(self.original)[0] as u32
    }
}
impl Drop for Pair {
    fn drop(&mut self) {
        unsafe {
            xnu20_space_free(self.original);
            xnu20_space_free(self.candidate)
        }
    }
}
fn random(s: &mut u32) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    *s
}

#[test]
fn exact_entry_state_and_production_bridge_random_sequences() {
    for capacity in [2, 3, 8, 17, 32, 64] {
        let mut pair = Pair::new(capacity, 0x12345678 + capacity);
        let mut live = vec![None; 128];
        let mut rng = 0xabbabeef ^ capacity;
        for step in 0..12000 {
            let r = random(&mut rng);
            let index = 1 + (r as usize % 127);
            let object = ((step + 1) as usize) << 4;
            match r % 8 {
                0 | 1 => {
                    pair.meta(0, 0);
                    let got = pair.call(3, 0, object, 0);
                    if got.code == KERN_SUCCESS {
                        assert!(pair.locked());
                        let bits = pair.bits(got.index) | 0x00010000 | (random(&mut rng) & 0xffff);
                        pair.set_entry(got.index, object, bits, 0);
                        live[got.index as usize] = Some((got.name, object));
                        pair.call(6, got.name, 0, 0);
                    } else {
                        assert!(!pair.locked());
                    }
                }
                2 => {
                    pair.meta(0, 0);
                    let name = live[index].map_or_else(
                        || make_name(index as u32, entry_generation(random(&mut rng))),
                        |(n, _)| n,
                    );
                    let got = pair.call(4, name, 0, 0);
                    if got.code == KERN_SUCCESS {
                        assert!(pair.locked());
                        if live[got.index as usize].is_none() {
                            let bits = pair.bits(got.index) | 0x00020000;
                            pair.set_entry(got.index, object, bits, 0);
                            live[got.index as usize] = Some((name, object));
                            pair.call(6, name, 0, 0);
                        }
                    } else {
                        assert!(!pair.locked());
                    }
                }
                3 => {
                    if let Some((name, object)) = live[index].take() {
                        pair.meta(0, 1);
                        pair.call(5, name, object, 0);
                    }
                }
                4 => {
                    pair.meta(0, 1);
                    let name = if r & 0x100 != 0 {
                        live[index].map_or(r, |(n, _)| n)
                    } else {
                        r
                    };
                    let got = pair.call(0, name, 0, 0);
                    if let Some((n, _)) = live.get(name_index(name) as usize).and_then(|v| *v) {
                        assert_eq!(got.index, if n == name { name_index(n) } else { 0 });
                    } else {
                        assert_eq!(got.index, 0);
                    }
                }
                5 => {
                    pair.meta(0, 1);
                    pair.meta(2, live.iter().flatten().count() as u32);
                    pair.call(1, 0, 0, r % 133);
                    pair.meta(2, 0);
                }
                6 => {
                    pair.meta(0, 1);
                    if pair.call(1, 0, 0, 1).code == KERN_SUCCESS {
                        let got = pair.call(2, 0, object, 0);
                        let bits = pair.bits(got.index) | 0x00100000 | 7;
                        pair.set_entry(got.index, object, bits, 0);
                        live[got.index as usize] = Some((got.name, object));
                        pair.call(6, got.name, 0, 0);
                    }
                }
                _ => {
                    let got = pair.call(7, r, 0, 0);
                    assert_eq!(got.name, name_mask(r));
                }
            }
            pair.check();
            pair.meta(0, 0);
        }
        assert!(pair.count() >= capacity);
    }
}

#[test]
fn all_generation_states_claim_wrap_and_specific_name() {
    for generation in 0..64 {
        for roll in 0..4 {
            let mut pair = Pair::new(2, 0xcafed00d);
            pair.meta(0, 1);
            pair.set_entry(1, 0, (generation << 26) | (roll << 24), 0);
            for _ in 0..100 {
                let got = pair.call(2, 0, 0x1230, 0);
                assert_eq!(got.name & 3, 3);
                let bits = pair.bits(1) | 0x10001;
                pair.set_entry(1, 0x1230, bits, 0);
                assert_eq!(pair.call(0, got.name, 0, 0).index, 1);
                assert_eq!(pair.call(0, got.name ^ 1, 0, 0).index, 0);
                pair.call(5, got.name, 0x1230, 0);
                assert_eq!(pair.bits(1) & TYPE_MASK, 0);
            }
        }
    }
}

#[test]
fn allocation_error_order_grow_retries_and_output_preservation() {
    for name in [
        1, 2, 3, 0xff, 0x100, 0x101, 0x102, 0x103, 0x8003, 0x8103, 0xffffff03,
    ] {
        let mut p = Pair::new(4, 42);
        let got = p.call(4, name, 0, 0);
        if got.code != KERN_SUCCESS {
            assert_eq!(got.index, 0x11223344);
            assert!(!p.locked());
        }
    }
    for mode in [0, 1, 2, 4, 5] {
        // Empty free list forces allocate through grow; a successful grow can
        // mean termination, another grower completing, or a retry wake.
        let mut p = Pair::new(2, 99);
        let first = p.call(3, 0, 0xabc0, 0);
        p.set_entry(first.index, 0xabc0, p.bits(first.index) | 0x10001, 0);
        p.meta(0, 0);
        p.meta(3, mode);
        let got = p.call(3, 0, 0xdef0, 0);
        let expected = match mode {
            1 => KERN_RESOURCE_SHORTAGE,
            2 => KERN_INVALID_TASK,
            4 => KERN_NO_SPACE,
            _ => KERN_SUCCESS,
        };
        assert_eq!(got.code, expected);
        assert_eq!(p.locked(), got.code == KERN_SUCCESS);
        if got.code != KERN_SUCCESS {
            assert_eq!(got.name, 0xaabbccdd);
            assert_eq!(got.index, 0x11223344);
        }
    }
    let mut dead = Pair::new(4, 18);
    dead.meta(1, 0);
    assert_eq!(dead.call(3, 0, 0, 0).code, KERN_INVALID_TASK);
    assert_eq!(dead.call(4, 0x103, 0, 0).code, KERN_INVALID_TASK);
}

#[test]
fn lookup_ignores_rollover_in_entry_but_rejects_unmasked_names_and_all_none_types() {
    let mut p = Pair::new(4, 12);
    p.meta(0, 1);
    for bits in [0, 0xffff, 0xfc00ffff, 0x00600001, 0x001f0000, 0xff010001] {
        p.set_entry(1, 0x4000, bits, 0);
        for low in 0..256 {
            let name = 0x100 | low;
            let out = p.call(0, name, 0, 0);
            assert_eq!(
                out.index,
                if bits & TYPE_MASK != 0 && entry_generation(bits) == low << 24 {
                    1
                } else {
                    0
                }
            );
        }
    }
}
