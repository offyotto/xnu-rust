//! The 44-bit tagged child encoding cannot hold ordinary Linux ASLR addresses.
//! Use a real low-address mapping to exercise all eight heap algorithms with
//! that configuration. This tests tag-zero pointers, not MTE hardware behavior.
#![cfg(all(
    feature = "kernel-tagging",
    target_os = "linux",
    target_arch = "x86_64"
))]

use std::{
    ffi::c_void,
    mem::{offset_of, size_of},
    ptr,
};
use xnu_priority_queue::*;

unsafe extern "C" {
    fn mmap(
        address: *mut c_void,
        length: usize,
        protection: i32,
        flags: i32,
        fd: i32,
        offset: isize,
    ) -> *mut c_void;
    fn munmap(address: *mut c_void, length: usize) -> i32;
}
#[repr(C)]
struct Node<E> {
    key: u64,
    id: usize,
    entry: E,
}
struct Region<E> {
    nodes: *mut Node<E>,
    length: usize,
}
impl<E: Default> Region<E> {
    fn new(count: usize) -> Self {
        let length = size_of::<Node<E>>() * count;
        // Linux x86_64 MAP_PRIVATE | MAP_ANONYMOUS | MAP_32BIT, RW.
        let memory = unsafe { mmap(ptr::null_mut(), length, 3, 0x2 | 0x20 | 0x40, -1, 0) };
        assert_ne!(memory.addr(), usize::MAX, "low-address mmap failed");
        assert!(encoding::is_representable(memory.addr()));
        let nodes: *mut Node<E> = memory.cast();
        for id in 0..count {
            unsafe {
                nodes.add(id).write(Node {
                    key: 0,
                    id,
                    entry: E::default(),
                });
            }
        }
        Self { nodes, length }
    }
}
impl<E> Drop for Region<E> {
    fn drop(&mut self) {
        assert_eq!(unsafe { munmap(self.nodes.cast(), self.length) }, 0);
    }
}
unsafe fn node<E>(entry: *mut E) -> *mut Node<E> {
    unsafe { container_of(entry, offset_of!(Node<E>, entry)) }
}
trait Ranked: Entry + Default {
    fn set(&mut self, key: u64, stamp: u64);
    fn rank(&self, key: u64) -> (i128, i128);
}
impl Ranked for GenericEntry {
    fn set(&mut self, _: u64, _: u64) {}
    fn rank(&self, key: u64) -> (i128, i128) {
        (key as i128, 0)
    }
}
impl Ranked for DeadlineEntry {
    fn set(&mut self, key: u64, _: u64) {
        self.deadline = key;
    }
    fn rank(&self, _: u64) -> (i128, i128) {
        (self.deadline as i128, 0)
    }
}
impl Ranked for SchedulerEntry {
    fn set(&mut self, key: u64, _: u64) {
        self.set_raw_key(key as u16);
    }
    fn rank(&self, _: u64) -> (i128, i128) {
        (self.comparison_key() as i128, 0)
    }
}
impl Ranked for StableEntry {
    fn set(&mut self, key: u64, stamp: u64) {
        self.set_raw_key(key as u16);
        self.stamp = stamp;
    }
    fn rank(&self, _: u64) -> (i128, i128) {
        (
            self.comparison_key() as i128,
            if self.modifier() & 1 != 0 {
                self.stamp as i128
            } else {
                -(self.stamp as i128)
            },
        )
    }
}
unsafe fn compare(a: *mut GenericEntry, b: *mut GenericEntry) -> i32 {
    unsafe {
        match (*node(a)).key.cmp(&(*node(b)).key) {
            std::cmp::Ordering::Less => 1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => -1,
        }
    }
}
fn check<E: Ranked, C: Comparator<E>, const MIN: bool>(cmp: C) {
    let region = Region::<E>::new(128);
    let mut queue: Queue<E, C, MIN> = Queue::new(cmp);
    let mut active = [false; 128];
    let mut seed = 7737u64;
    unsafe {
        for step in 0..12000 {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            let id = seed as usize % 128;
            let n = &mut *region.nodes.add(id);
            if !active[id] {
                n.key = seed;
                n.entry.set(seed, step);
                queue.insert(&mut n.entry);
                active[id] = true;
            } else if seed & 7 == 0 {
                queue.remove(&mut n.entry);
                active[id] = false;
            } else {
                let old = n.entry.rank(n.key);
                n.key = seed;
                n.entry.set(seed, step);
                if n.entry.rank(n.key) >= old {
                    queue.entry_increased(&mut n.entry);
                } else {
                    queue.entry_decreased(&mut n.entry);
                }
            }
            let ranks = (0..128).filter(|id| active[*id]).map(|id| {
                let n = &*region.nodes.add(id);
                n.entry.rank(n.key)
            });
            let expected = if MIN { ranks.min() } else { ranks.max() };
            let actual = queue.peek().map(|p| {
                let n = &*node(p.as_ptr());
                n.entry.rank(n.key)
            });
            assert_eq!(actual, expected);
        }
        for _ in 0..64 {
            if let Some(p) = queue.pop() {
                active[(*node(p.as_ptr())).id] = false;
            }
        }
        queue.destroy(|p| {
            let id = (*node(p)).id;
            assert!(active[id]);
            active[id] = false;
        });
    }
    assert!(active.iter().all(|b| !b));
}

#[test]
fn all_tagged_heap_variants_use_real_representable_pointers() {
    check::<GenericEntry, _, true>(compare as CompareFn);
    check::<GenericEntry, _, false>(compare as CompareFn);
    check::<DeadlineEntry, _, true>(DeadlineOrder);
    check::<DeadlineEntry, _, false>(DeadlineOrder);
    check::<SchedulerEntry, _, true>(SchedulerOrder);
    check::<SchedulerEntry, _, false>(SchedulerOrder);
    check::<StableEntry, _, true>(StableOrder);
    check::<StableEntry, _, false>(StableOrder);
}
