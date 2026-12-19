#![cfg(feature = "c-oracle")]
use core::ffi::c_void;
use std::collections::VecDeque;
use xnu_ipc as _;
unsafe extern "C" {
    fn xnu20_kmsg_new() -> *mut c_void;
    fn xnu20_kmsg_free(f: *mut c_void);
    fn xnu20_kmsg_dump(f: *mut c_void, out: *mut u64) -> u32;
    fn xnu20_kmsg_reference_dispatch(
        f: *mut c_void,
        op: u32,
        queue: u32,
        index: u32,
        other: u32,
        qos: u8,
    ) -> i32;
    fn xnu20_kmsg_bridge_dispatch(
        f: *mut c_void,
        op: u32,
        queue: u32,
        index: u32,
        other: u32,
        qos: u8,
    ) -> i32;
}
struct Pair {
    original: *mut c_void,
    candidate: *mut c_void,
}
impl Pair {
    fn new() -> Self {
        Self {
            original: unsafe { xnu20_kmsg_new() },
            candidate: unsafe { xnu20_kmsg_new() },
        }
    }
    fn dump(&self, p: *mut c_void) -> Vec<u64> {
        let mut out = vec![0; 512];
        let count = unsafe { xnu20_kmsg_dump(p, out.as_mut_ptr()) } as usize;
        assert!(count <= out.len());
        out.truncate(count);
        out
    }
    fn call(&self, op: u32, queue: usize, index: usize, other: usize, qos: u8) -> i32 {
        let a = unsafe {
            xnu20_kmsg_reference_dispatch(
                self.original,
                op,
                queue as u32,
                index as u32,
                other as u32,
                qos,
            )
        };
        let b = unsafe {
            xnu20_kmsg_bridge_dispatch(
                self.candidate,
                op,
                queue as u32,
                index as u32,
                other as u32,
                qos,
            )
        };
        assert_eq!(a, b, "op {op} queue {queue} index {index} qos {qos}");
        assert_eq!(self.dump(self.original), self.dump(self.candidate));
        a
    }
    fn verify(&self, queues: &[VecDeque<usize>; 3], qos: &[u8; 64]) {
        let dump = self.dump(self.candidate);
        let mut next = [0usize; 64];
        let mut previous = [0usize; 64];
        for (q, list) in queues.iter().enumerate() {
            assert_eq!(dump[q], list.front().map_or(0, |i| i + 1) as u64);
            for (position, &index) in list.iter().enumerate() {
                next[index] = list[(position + 1) % list.len()] + 1;
                previous[index] = list[(position + list.len() - 1) % list.len()] + 1;
            }
        }
        for index in 0..64 {
            let base = 3 + index * 6;
            assert_eq!(dump[base], next[index] as u64);
            assert_eq!(dump[base + 1], previous[index] as u64);
            assert_eq!(dump[base + 2], qos[index] as u64);
            assert_eq!(dump[base + 3], index as u64);
            assert_eq!(dump[base + 4], 0x42ac0000 + index as u64);
            assert_eq!(dump[base + 5], 0x531f0000 + index as u64);
        }
    }
}
impl Drop for Pair {
    fn drop(&mut self) {
        unsafe {
            xnu20_kmsg_free(self.original);
            xnu20_kmsg_free(self.candidate)
        }
    }
}
fn random(s: &mut u32) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    *s
}

// An indexed sequence/suffix model, independent of intrusive pointers and C.
fn raise_prefix_suffix(list: &VecDeque<usize>, end: usize, qos: &mut [u8; 64], value: u8) -> bool {
    if qos[list[end]] >= value {
        return false;
    }
    let start = (0..=end)
        .rev()
        .find(|&p| qos[list[p]] >= value)
        .map_or(0, |p| p + 1);
    for p in start..=end {
        qos[list[p]] = value;
    }
    start == 0
}

#[test]
fn actual_kmsg_macro_wrappers_qos_and_deferred_queue_paths_match_c_and_model() {
    for seed in [1, 0x12345678, 0xf00dcafe, 0xbad55211] {
        let pair = Pair::new();
        let mut rng = seed;
        let mut queues: [VecDeque<usize>; 3] = Default::default();
        let mut membership = [None; 64];
        let mut qos = [0u8; 64];
        for _ in 0..25000 {
            let r = random(&mut rng);
            let q = (r as usize >> 8) % 3;
            let index = (r as usize >> 16) % 64;
            let other = (q + 1 + (r as usize & 1)) % 3;
            let value = random(&mut rng) as u8;
            match r % 6 {
                0..=2 if membership[index].is_none() => {
                    qos[index] = value;
                    pair.call(5, q, index, other, value);
                    let expected = if r % 6 == 1 {
                        // Existing list gets the new tail's value only in the
                        // trailing segment below it. Empty always reports true.
                        if queues[q].is_empty() {
                            true
                        } else {
                            let end = queues[q].len() - 1;
                            raise_prefix_suffix(&queues[q], end, &mut qos, value)
                        }
                    } else {
                        queues[q].is_empty()
                    };
                    let operation = if r % 6 == 1 {
                        1
                    } else if r % 6 == 2 {
                        6
                    } else {
                        0
                    };
                    assert_eq!(pair.call(operation, q, index, other, value) != 0, expected);
                    queues[q].push_back(index);
                    membership[index] = Some(q);
                }
                3 => {
                    if let Some(member_queue) = membership[index].take() {
                        pair.call(2, member_queue, index, other, 0);
                        let pos = queues[member_queue]
                            .iter()
                            .position(|&i| i == index)
                            .unwrap();
                        queues[member_queue].remove(pos);
                    }
                }
                4 => {
                    if let Some(member_queue) = membership[index] {
                        let pos = queues[member_queue]
                            .iter()
                            .position(|&i| i == index)
                            .unwrap();
                        let expected =
                            raise_prefix_suffix(&queues[member_queue], pos, &mut qos, value);
                        assert_eq!(
                            pair.call(3, member_queue, index, other, value) != 0,
                            expected
                        );
                    }
                }
                5 => {
                    let expected = queues[q].is_empty() && !queues[other].is_empty();
                    assert_eq!(pair.call(4, q, 0, other, 0) != 0, expected);
                    while let Some(index) = queues[other].pop_front() {
                        queues[q].push_back(index);
                        membership[index] = Some(q);
                    }
                }
                _ => {}
            }
            pair.verify(&queues, &qos);
        }
    }
}

#[test]
fn every_qos_byte_pair_and_head_change_boolean() {
    let pair = Pair::new();
    for first in 0..=255u8 {
        for second in 0..=255u8 {
            pair.call(5, 0, 0, 1, first);
            pair.call(5, 0, 1, 1, second);
            assert_eq!(pair.call(1, 0, 0, 1, 0), 1);
            assert_eq!(pair.call(1, 0, 1, 1, 0) != 0, second > first);
            assert_eq!(pair.call(3, 0, 1, 1, second), 0);
            pair.call(2, 0, 0, 1, 0);
            pair.call(2, 0, 1, 1, 0);
        }
    }
}

#[test]
fn self_concat_c_alias_case_is_retained() {
    let pair = Pair::new();
    assert_eq!(pair.call(7, 0, 0, 0, 0), 0);
    pair.call(0, 0, 0, 0, 0);
    assert_eq!(pair.call(7, 0, 0, 0, 0), 1);
    pair.call(0, 0, 1, 0, 0);
    assert_eq!(pair.call(7, 0, 0, 0, 0), 1);
    pair.call(2, 0, 0, 0, 0);
    pair.call(2, 0, 1, 0, 0);
    assert_eq!(pair.call(7, 0, 0, 0, 0), 0);
}
