//! Host-only deterministic trace interface used by tests/differential.py.
//! This is test scaffolding, not a kernel entry point.
use std::io::{self, BufRead};
use xnu_priority_queue::*;

#[repr(C)]
struct Node<E> {
    id: usize,
    key: u64,
    entry: E,
}

trait TraceEntry: Entry + Default {
    fn set(&mut self, key: u64, stamp: u64);
}
impl TraceEntry for GenericEntry {
    fn set(&mut self, _: u64, _: u64) {}
}
impl TraceEntry for DeadlineEntry {
    fn set(&mut self, key: u64, _: u64) {
        self.deadline = key;
    }
}
impl TraceEntry for SchedulerEntry {
    fn set(&mut self, key: u64, _: u64) {
        self.set_raw_key(key as u16);
    }
}
impl TraceEntry for StableEntry {
    fn set(&mut self, key: u64, stamp: u64) {
        self.set_raw_key(key as u16);
        self.stamp = stamp;
    }
}

unsafe fn node<E>(entry: *mut E) -> *mut Node<E> {
    unsafe { container_of(entry, std::mem::offset_of!(Node<E>, entry)) }
}
unsafe fn generic_compare(a: *mut GenericEntry, b: *mut GenericEntry) -> i32 {
    unsafe {
        match (*node(a)).key.cmp(&(*node(b)).key) {
            std::cmp::Ordering::Less => 1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => -1,
        }
    }
}

fn run<E: TraceEntry, C: Comparator<E>, const MIN: bool>(comparator: C) {
    let mut nodes: Vec<Box<Node<E>>> = (0..256)
        .map(|id| {
            Box::new(Node {
                id,
                key: 0,
                entry: E::default(),
            })
        })
        .collect();
    let mut linked = [false; 256];
    let mut queue: Queue<E, C, MIN> = Queue::new(comparator);
    for line in io::stdin().lock().lines() {
        let line = line.expect("read trace");
        let mut parts = line.split_whitespace();
        let Some(op) = parts.next() else { continue };
        if op.starts_with('#') {
            continue;
        }
        let result: i64;
        let mut destroyed_ids = Vec::new();
        unsafe {
            match op {
                "I" | "+" | "-" => {
                    let id: usize = parts.next().expect("id").parse().unwrap();
                    let key: u64 = parts.next().expect("key").parse().unwrap();
                    let stamp: u64 = parts.next().expect("stamp").parse().unwrap();
                    assert!(id < 256);
                    assert_eq!(linked[id], op != "I", "bad membership");
                    nodes[id].key = key;
                    nodes[id].entry.set(key, stamp);
                    let entry = &mut nodes[id].entry as *mut E;
                    result = match op {
                        "I" => {
                            linked[id] = true;
                            queue.insert(entry) as i64
                        }
                        "+" => queue.entry_increased(entry) as i64,
                        _ => queue.entry_decreased(entry) as i64,
                    };
                }
                "R" => {
                    let id: usize = parts.next().expect("id").parse().unwrap();
                    assert!(linked[id]);
                    result = queue.remove(&mut nodes[id].entry) as i64;
                    linked[id] = false;
                }
                "P" => {
                    result = queue.pop().map_or(-1, |entry| {
                        let id = (*node(entry.as_ptr())).id;
                        linked[id] = false;
                        id as i64
                    });
                }
                "D" => {
                    let mut count = 0;
                    queue.destroy(|entry| {
                        let id = (*node(entry)).id;
                        linked[id] = false;
                        destroyed_ids.push(id);
                        count += 1;
                    });
                    queue.reinitialize();
                    result = count;
                }
                _ => panic!("unknown trace operation {op}"),
            }
            let root = queue
                .peek()
                .map_or(-1, |entry| (*node(entry.as_ptr())).id as i64);
            print!("{result} {root}");
            for id in destroyed_ids {
                print!(" {id}");
            }
            println!();
        }
    }
    unsafe {
        queue.destroy(|_| {});
    }
}

fn main() {
    match std::env::args().nth(1).as_deref() {
        Some("generic-min") => run::<GenericEntry, _, true>(generic_compare as CompareFn),
        Some("generic-max") => run::<GenericEntry, _, false>(generic_compare as CompareFn),
        Some("deadline-min") => run::<DeadlineEntry, _, true>(DeadlineOrder),
        Some("deadline-max") => run::<DeadlineEntry, _, false>(DeadlineOrder),
        Some("scheduler-min") => run::<SchedulerEntry, _, true>(SchedulerOrder),
        Some("scheduler-max") => run::<SchedulerEntry, _, false>(SchedulerOrder),
        Some("stable-min") => run::<StableEntry, _, true>(StableOrder),
        Some("stable-max") => run::<StableEntry, _, false>(StableOrder),
        _ => panic!("expected <generic|deadline|scheduler|stable>-<min|max>"),
    }
}
