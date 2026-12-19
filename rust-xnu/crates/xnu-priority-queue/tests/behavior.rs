#![cfg(not(feature = "kernel-tagging"))]

use std::{cmp::Ordering, collections::BTreeSet, mem::offset_of, panic::AssertUnwindSafe, ptr};
use xnu_priority_queue::*;

#[repr(C)]
struct Node<E> {
    sentinel: u64,
    id: usize,
    key: u64,
    entry: E,
}
unsafe fn enclosing<E>(entry: *mut E) -> *mut Node<E> {
    unsafe { container_of(entry, offset_of!(Node<E>, entry)) }
}
unsafe fn generic_compare(a: *mut GenericEntry, b: *mut GenericEntry) -> i32 {
    unsafe {
        match (*enclosing(a)).key.cmp(&(*enclosing(b)).key) {
            Ordering::Less => 1,
            Ordering::Equal => 0,
            Ordering::Greater => -1,
        }
    }
}
trait TestEntry: Entry + Default {
    fn update(&mut self, key: u64, stamp: u64);
    fn rank(&self, generic_key: u64) -> (i128, i128);
}
impl TestEntry for GenericEntry {
    fn update(&mut self, _: u64, _: u64) {}
    fn rank(&self, key: u64) -> (i128, i128) {
        (key as i128, 0)
    }
}
impl TestEntry for DeadlineEntry {
    fn update(&mut self, key: u64, _: u64) {
        self.deadline = key;
    }
    fn rank(&self, _: u64) -> (i128, i128) {
        (self.deadline as i128, 0)
    }
}
impl TestEntry for SchedulerEntry {
    fn update(&mut self, key: u64, _: u64) {
        self.set_raw_key(key as u16);
    }
    fn rank(&self, _: u64) -> (i128, i128) {
        (self.comparison_key() as i128, 0)
    }
}
impl TestEntry for StableEntry {
    fn update(&mut self, key: u64, stamp: u64) {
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
fn nodes<E: TestEntry>(count: usize) -> Vec<Box<Node<E>>> {
    (0..count)
        .map(|id| {
            Box::new(Node {
                sentinel: 0xc0ffee,
                id,
                key: 0,
                entry: E::default(),
            })
        })
        .collect()
}
fn next(state: &mut u64) -> u64 {
    // Deterministic test data, not a cryptographic generator.
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}
fn randomized<E: TestEntry, C: Comparator<E> + Copy, const MIN: bool>(comparator: C) {
    for seed in 1..=8u64 {
        let mut state = seed.wrapping_mul(0x123456789abc);
        let mut entries = nodes::<E>(128);
        let mut linked = [false; 128];
        let mut queue: Queue<E, C, MIN> = Queue::new(comparator);
        for step in 0..6000 {
            let id = next(&mut state) as usize % entries.len();
            let op = next(&mut state) % 100;
            let key = if step % 9 == 0 {
                next(&mut state)
            } else {
                next(&mut state) % 32
            };
            let stamp = next(&mut state) % 16;
            let old_root = queue.peek().map(|p| unsafe { (*enclosing(p.as_ptr())).id });
            unsafe {
                if op < 28 && !linked[id] {
                    entries[id].key = key;
                    entries[id].entry.update(key, stamp);
                    let became_root = queue.insert(&mut entries[id].entry);
                    linked[id] = true;
                    assert_eq!(
                        became_root,
                        queue.peek().unwrap().as_ptr() == &mut entries[id].entry
                    );
                } else if op < 65 && linked[id] {
                    let old = entries[id].entry.rank(entries[id].key);
                    entries[id].key = key;
                    entries[id].entry.update(key, stamp);
                    let new = entries[id].entry.rank(entries[id].key);
                    let increased = new >= old;
                    let changed = if increased {
                        queue.entry_increased(&mut entries[id].entry)
                    } else {
                        queue.entry_decreased(&mut entries[id].entry)
                    };
                    let expected = if increased == MIN {
                        old_root == Some(id)
                    } else {
                        queue.peek().unwrap().as_ptr() == &mut entries[id].entry
                    };
                    assert_eq!(
                        changed, expected,
                        "update return contract seed={seed} step={step}"
                    );
                } else if op < 80 && linked[id] {
                    assert_eq!(queue.remove(&mut entries[id].entry), old_root == Some(id));
                    linked[id] = false;
                } else if op < 98 {
                    if let Some(p) = queue.pop() {
                        let removed_id = (*enclosing(p.as_ptr())).id;
                        assert_eq!(old_root, Some(removed_id));
                        assert!(linked[removed_id]);
                        linked[removed_id] = false;
                    } else {
                        assert!(linked.iter().all(|b| !b));
                    }
                } else {
                    let mut visited = BTreeSet::new();
                    queue.destroy(|p| {
                        let id = (*enclosing(p)).id;
                        assert!(linked[id]);
                        assert!(visited.insert(id), "duplicate destroy callback");
                        linked[id] = false;
                    });
                    assert!(linked.iter().all(|b| !b));
                    assert!(queue.is_destroyed());
                    queue.reinitialize();
                }
                let expected = entries
                    .iter()
                    .enumerate()
                    .filter(|(id, _)| linked[*id])
                    .map(|(_, n)| n.entry.rank(n.key));
                let expected = if MIN { expected.min() } else { expected.max() };
                let actual = queue.peek().map(|p| {
                    let n = &*enclosing(p.as_ptr());
                    assert!(linked[n.id]);
                    assert_eq!(n.sentinel, 0xc0ffee);
                    n.entry.rank(n.key)
                });
                assert_eq!(actual, expected, "root rank seed={seed} step={step}");
                assert_eq!(queue.is_empty(), expected.is_none());
            }
        }
        let mut previous = None;
        while let Some(p) = unsafe { queue.pop() } {
            let n = unsafe { &*enclosing(p.as_ptr()) };
            assert!(linked[n.id]);
            linked[n.id] = false;
            let rank = n.entry.rank(n.key);
            if let Some(prev) = previous {
                assert!(if MIN { prev <= rank } else { prev >= rank });
            }
            previous = Some(rank);
        }
        assert!(linked.iter().all(|b| !b));
    }
}
#[test]
fn randomized_generic_min() {
    randomized::<GenericEntry, _, true>(generic_compare as CompareFn);
}
#[test]
fn randomized_generic_max() {
    randomized::<GenericEntry, _, false>(generic_compare as CompareFn);
}
#[test]
fn randomized_deadline_min() {
    randomized::<DeadlineEntry, _, true>(DeadlineOrder);
}
#[test]
fn randomized_deadline_max() {
    randomized::<DeadlineEntry, _, false>(DeadlineOrder);
}
#[test]
fn randomized_scheduler_min() {
    randomized::<SchedulerEntry, _, true>(SchedulerOrder);
}
#[test]
fn randomized_scheduler_max() {
    randomized::<SchedulerEntry, _, false>(SchedulerOrder);
}
#[test]
fn randomized_stable_min() {
    randomized::<StableEntry, _, true>(StableOrder);
}
#[test]
fn randomized_stable_max() {
    randomized::<StableEntry, _, false>(StableOrder);
}

#[test]
fn upstream_scheduler_case_and_root_change_contract() {
    let mut entries = nodes::<SchedulerEntry>(8);
    let mut queue = SchedulerMax::default();
    let mut priorities = [20, 3, 7, 6, 50, 2, 8, 12];
    unsafe {
        for (node, priority) in entries.iter_mut().zip(priorities) {
            node.entry.set_priority(priority, Modifier::None);
            queue.insert(&mut node.entry);
        }
        entries[7].entry.set_priority(100, Modifier::None);
        assert!(queue.entry_increased(&mut entries[7].entry));
        assert_eq!((*queue.peek().unwrap().as_ptr()).priority(), 100);
        entries[7].entry.set_priority(90, Modifier::None);
        assert!(queue.entry_decreased(&mut entries[7].entry));
        assert_eq!((*queue.peek().unwrap().as_ptr()).priority(), 90);
        priorities[7] = 90;
        priorities.sort_by(|a, b| b.cmp(a));
        for priority in priorities {
            assert_eq!((*queue.pop().unwrap().as_ptr()).priority(), priority as u16);
        }
        assert!(queue.pop().is_none());
    }
}
#[test]
fn stable_timestamps_preemption_and_exact_ties() {
    let config = [
        (20, 0, 8),
        (3, 0, 7),
        (3, 1, 6),
        (6, 0, 5),
        (50, 1, 4),
        (50, 1, 3),
        (50, 0, 2),
        (50, 0, 1),
    ];
    let mut entries = nodes::<StableEntry>(8);
    let mut queue = StableMax::default();
    unsafe {
        for (entry, (priority, modifier, stamp)) in entries.iter_mut().zip(config) {
            entry.entry.set_raw_key((priority << 8) | modifier);
            entry.entry.stamp = stamp;
            queue.insert(&mut entry.entry);
        }
        for expected_id in [4, 5, 7, 6, 0, 3, 2, 1] {
            assert_eq!((*enclosing(queue.pop().unwrap().as_ptr())).id, expected_id);
        }
        assert!(queue.is_empty());
        entries[0].entry.set_raw_key(10);
        entries[1].entry.set_raw_key(10);
        entries[0].entry.stamp = 5;
        entries[1].entry.stamp = 5;
        assert!(queue.insert(&mut entries[0].entry));
        assert!(!queue.insert(&mut entries[1].entry));
        assert_eq!(
            queue.pop().unwrap().as_ptr(),
            &mut entries[0].entry as *mut _
        );
        assert_eq!(
            queue.pop().unwrap().as_ptr(),
            &mut entries[1].entry as *mut _
        );
    }
}
#[test]
fn equal_deadline_tie_behavior_is_not_scheduler_tie_behavior() {
    let mut a = Box::new(DeadlineEntry::new());
    let mut b = Box::new(DeadlineEntry::new());
    let mut min = DeadlineMin::default();
    let mut max = DeadlineMax::default();
    unsafe {
        assert!(min.insert(&mut *a));
        assert!(min.insert(&mut *b));
        assert_eq!(min.pop().unwrap().as_ptr(), &mut *b as *mut _);
        assert_eq!(min.pop().unwrap().as_ptr(), &mut *a as *mut _);
        assert!(max.insert(&mut *a));
        assert!(!max.insert(&mut *b));
        assert_eq!(max.pop().unwrap().as_ptr(), &mut *a as *mut _);
        assert_eq!(max.pop().unwrap().as_ptr(), &mut *b as *mut _);
    }
}
#[test]
fn singleton_updates_never_lose_root() {
    let mut entry = Box::new(SchedulerEntry::new());
    let mut queue = SchedulerMax::default();
    unsafe {
        queue.insert(&mut *entry);
        for priority in [0, 1, 127, 25, 0] {
            entry.set_priority(priority, Modifier::None);
            assert!(queue.entry_increased(&mut *entry));
            assert_eq!(queue.peek().unwrap().as_ptr(), &mut *entry as *mut _);
            assert!(queue.entry_decreased(&mut *entry));
            assert_eq!(queue.peek().unwrap().as_ptr(), &mut *entry as *mut _);
        }
        queue.remove(&mut *entry);
    }
}
#[test]
fn destroy_can_free_entries_and_queue_can_be_reinitialized() {
    let mut queue = SchedulerMax::default();
    for id in 0..20000 {
        let mut entry = Box::new(SchedulerEntry::new());
        entry.set_priority((id % 127) as u8, Modifier::None);
        unsafe {
            queue.insert(Box::into_raw(entry));
        }
    }
    let mut count = 0;
    unsafe {
        queue.destroy(|entry| {
            drop(Box::from_raw(entry));
            count += 1;
        });
    }
    assert_eq!(count, 20000);
    assert!(queue.is_destroyed());
    assert!(std::panic::catch_unwind(AssertUnwindSafe(|| queue.peek())).is_err());
    queue.reinitialize();
    assert!(queue.is_empty());
    unsafe {
        queue.destroy(|_| panic!("empty destroy invokes no callback"));
    }
}
#[test]
fn destroy_callback_unwind_keeps_queue_poisoned() {
    let mut entries = nodes::<SchedulerEntry>(6);
    let mut queue = SchedulerMax::default();
    for n in &mut entries {
        unsafe {
            queue.insert(&mut n.entry);
        }
    }
    let result = std::panic::catch_unwind(AssertUnwindSafe(|| unsafe {
        queue.destroy(|_| panic!("test callback failure"));
    }));
    assert!(result.is_err());
    assert!(queue.is_destroyed());
    queue.reinitialize();
    assert!(queue.is_empty());
}
#[test]
fn queue_can_move_and_removed_nodes_can_be_reinserted() {
    let mut entries = nodes::<SchedulerEntry>(128);
    let mut first = SchedulerMin::default();
    for n in &mut entries {
        n.entry.set_raw_key(n.id as u16);
        unsafe {
            first.insert(&mut n.entry);
        }
    }
    let mut queue = Box::new(first);
    for n in entries.iter_mut().skip(1).step_by(2) {
        unsafe {
            assert!(!queue.remove(&mut n.entry));
            queue.insert(&mut n.entry);
        }
    }
    for expected in 0..128 {
        let p = unsafe { queue.pop().unwrap().as_ptr() };
        assert_eq!(unsafe { (*enclosing(p)).id }, expected);
    }
    assert!(queue.is_empty());
}
#[test]
fn container_of_handles_real_offsets_and_null() {
    let mut n = Box::new(Node {
        sentinel: 1,
        id: 2,
        key: 3,
        entry: GenericEntry::new(),
    });
    let p = &mut *n as *mut Node<GenericEntry>;
    assert_eq!(unsafe { enclosing(&mut n.entry) }, p);
    assert!(unsafe {
        container_of::<Node<GenericEntry>, GenericEntry>(
            ptr::null_mut(),
            offset_of!(Node<GenericEntry>, entry),
        )
    }
    .is_null());
}
#[test]
fn rejects_reinitializing_nonempty_queue() {
    let mut entry = Box::new(SchedulerEntry::new());
    let mut queue = SchedulerMax::default();
    unsafe {
        queue.insert(&mut *entry);
    }
    assert!(std::panic::catch_unwind(AssertUnwindSafe(|| queue.reinitialize())).is_err());
    unsafe {
        queue.pop();
    }
}
