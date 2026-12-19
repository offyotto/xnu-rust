#![cfg(feature = "c-oracle")]
mod common;
use common::*;
use std::ffi::c_void;
unsafe extern "C" {
    fn queue_oracle_new() -> *mut c_void;
    fn queue_oracle_delete(p: *mut c_void);
    fn queue_oracle_apply(p: *mut c_void, kind: i32, op: i32, h: i32, n: i32, at: i32);
    fn queue_oracle_snapshot(p: *mut c_void, kind: i32, out: *mut i32);
    fn queue_oracle_walk(p: *mut c_void, kind: i32, h: i32, reverse: i32, out: *mut i32) -> i32;
    fn queue_oracle_drain(p: *mut c_void, kind: i32, h: i32, reverse: i32);
    #[cfg(not(feature = "queue-debug"))]
    fn queue_oracle_layout(out: *mut usize);
}
struct Oracle(*mut c_void);
impl Drop for Oracle {
    fn drop(&mut self) {
        unsafe {
            queue_oracle_delete(self.0);
        }
    }
}

#[test]
fn pinned_c_macros_match_all_heads_and_live_and_detached_links() {
    for kind in 0..6 {
        let mut rust = Harness::new();
        let c = Oracle(unsafe { queue_oracle_new() });
        let mut model = [Vec::new(), Vec::new()];
        let mut rng = Rng(0x9137b4caf04867da ^ kind as u64);
        let mut seen = [0u32; 10];
        for step in 0..30_000 {
            let op = generate(kind, &mut model, &mut rng);
            seen[op.code] += 1;
            unsafe {
                rust.apply(kind, op);
                queue_oracle_apply(
                    c.0,
                    kind as i32,
                    op.code as i32,
                    op.head as i32,
                    op.node as i32,
                    op.at as i32,
                );
                let mut expected = [0; SNAPSHOT];
                queue_oracle_snapshot(c.0, kind as i32, expected.as_mut_ptr());
                assert_eq!(
                    rust.snapshot(kind),
                    expected,
                    "kind {kind}, step {step}, operation {op:?}"
                );
                if step % 257 == 0 {
                    rust.verify(kind, &model);
                    for (head, expected) in model.iter().enumerate() {
                        for reverse in [false, true] {
                            if reverse && ![3, 4].contains(&kind) {
                                continue;
                            }
                            let mut values = [0i32; N];
                            let len = queue_oracle_walk(
                                c.0,
                                kind as i32,
                                head as i32,
                                reverse as i32,
                                values.as_mut_ptr(),
                            );
                            let mut want: Vec<_> = expected.iter().map(|i| *i as i32).collect();
                            if reverse {
                                want.reverse();
                            }
                            assert_eq!(&values[..len as usize], want.as_slice());
                        }
                    }
                }
            }
        }
        eprintln!("kind {kind} operation counts: {seen:?}");
    }
}

#[cfg(not(feature = "queue-debug"))]
#[test]
fn nondebug_layout_matches_native_upstream_header() {
    use std::mem::{offset_of, size_of};
    use xnu_bsd_queue::{circleq, legacy, list, slist, stailq, tailq, *};
    let mut c = [0usize; 17];
    unsafe {
        queue_oracle_layout(c.as_mut_ptr());
    }
    let rust = [
        size_of::<Node>(),
        offset_of!(Node, s),
        offset_of!(Node, st),
        offset_of!(Node, l),
        offset_of!(Node, t),
        offset_of!(Node, c),
        offset_of!(Node, second),
        size_of::<slist::Head<Node>>(),
        size_of::<stailq::Head<Node>>(),
        size_of::<list::Head<Node>>(),
        size_of::<tailq::Head<Node>>(),
        size_of::<circleq::Head<Node>>(),
        size_of::<legacy::QueHead>(),
        size_of::<SingleEntry<Node>>(),
        size_of::<ListEntry<Node>>(),
        size_of::<TailEntry<Node>>(),
        size_of::<CircleEntry<Node>>(),
    ];
    assert_eq!(rust, c);
}

#[test]
fn pinned_safe_iteration_macros_match_detached_link_state() {
    for kind in 0..6 {
        for reverse in [false, true] {
            if reverse && kind != 3 {
                continue;
            }
            let mut rust = Harness::new();
            let c = Oracle(unsafe { queue_oracle_new() });
            for head in 0..2 {
                for i in 0..8 {
                    let node = i + head * 8;
                    let op = Op {
                        code: 0,
                        head,
                        node,
                        at: 0,
                    };
                    unsafe {
                        rust.apply(kind, op);
                        queue_oracle_apply(c.0, kind as i32, 0, head as i32, node as i32, 0);
                    }
                }
                let mut order: Vec<_> = (0..8).rev().map(|i| i + head * 8).collect();
                if reverse {
                    order.reverse();
                }
                unsafe {
                    for node in order {
                        rust.apply(
                            kind,
                            Op {
                                code: 4,
                                head,
                                node,
                                at: 0,
                            },
                        );
                    }
                    queue_oracle_drain(c.0, kind as i32, head as i32, reverse as i32);
                    let mut expected = [0; SNAPSHOT];
                    queue_oracle_snapshot(c.0, kind as i32, expected.as_mut_ptr());
                    assert_eq!(rust.snapshot(kind), expected);
                }
            }
        }
    }
}
