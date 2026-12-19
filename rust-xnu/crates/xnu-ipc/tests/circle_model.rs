use core::ptr;
use std::collections::VecDeque;
use xnu_ipc::circle::{self, QueueEntry, QueueError};
fn random(s: &mut u32) -> u32 {
    *s ^= *s << 13;
    *s ^= *s >> 17;
    *s ^= *s << 5;
    *s
}

#[test]
fn circle_head_not_sentinel_reuses_existing_links_across_three_queues() {
    let mut nodes = (0..32)
        .map(|_| QueueEntry::detached())
        .collect::<Vec<_>>()
        .into_boxed_slice();
    let base = nodes.as_mut_ptr();
    let mut heads: [*mut QueueEntry; 3] = [ptr::null_mut(); 3];
    let head = heads.as_mut_ptr();
    let mut lists: [VecDeque<usize>; 3] = Default::default();
    let mut member = [None; 32];
    let mut rng = 0x93a4c5e1;
    for _ in 0..50000 {
        let r = random(&mut rng);
        let q = (r as usize >> 8) % 3;
        let index = (r as usize >> 16) % 32;
        let other = (q + 1 + (r as usize & 1)) % 3;
        unsafe {
            match r % 3 {
                0 if member[index].is_none() => {
                    assert_eq!(
                        circle::enqueue_tail(head.add(q), base.add(index)),
                        Ok(lists[q].is_empty())
                    );
                    lists[q].push_back(index);
                    member[index] = Some(q);
                }
                1 => {
                    if let Some(q) = member[index].take() {
                        circle::dequeue(head.add(q), base.add(index)).unwrap();
                        let at = lists[q].iter().position(|&i| i == index).unwrap();
                        lists[q].remove(at);
                        assert!(
                            (*base.add(index)).next.is_null() && (*base.add(index)).prev.is_null()
                        );
                    }
                }
                2 => {
                    assert_eq!(
                        circle::concat_tail(head.add(q), head.add(other)),
                        Ok(lists[q].is_empty() && !lists[other].is_empty())
                    );
                    while let Some(index) = lists[other].pop_front() {
                        lists[q].push_back(index);
                        member[index] = Some(q);
                    }
                }
                _ => {}
            }
            for (q, list) in lists.iter().enumerate() {
                assert_eq!(
                    *head.add(q),
                    list.front().map_or(ptr::null_mut(), |&i| base.add(i))
                );
                for (at, &index) in list.iter().enumerate() {
                    assert_eq!(
                        (*base.add(index)).next,
                        base.add(list[(at + 1) % list.len()])
                    );
                    assert_eq!(
                        (*base.add(index)).prev,
                        base.add(list[(at + list.len() - 1) % list.len()])
                    );
                }
            }
        }
    }
}

#[test]
fn only_live_malformed_links_rejected_without_mutation() {
    let mut nodes = [
        QueueEntry::detached(),
        QueueEntry::detached(),
        QueueEntry::detached(),
    ];
    let base = nodes.as_mut_ptr();
    let mut h = ptr::null_mut();
    unsafe {
        circle::enqueue_tail(&mut h, base).unwrap();
        circle::enqueue_tail(&mut h, base.add(1)).unwrap();
        (*base.add(1)).next = base.add(1);
        assert_eq!(
            circle::enqueue_tail(&mut h, base.add(2)),
            Err(QueueError::InconsistentLink)
        );
        assert_eq!(h, base);
        assert!((*base.add(2)).next.is_null());
        assert_eq!(
            circle::dequeue(&mut h, base),
            Err(QueueError::InconsistentLink)
        );
        assert_eq!(h, base);
        assert_eq!(
            circle::concat_tail(&raw mut h, &raw mut h),
            Err(QueueError::InconsistentLink)
        );
    }
}

#[test]
fn self_concat_retains_the_sources_defined_return_value() {
    let mut node = QueueEntry::detached();
    let link = &raw mut node;
    let mut head = ptr::null_mut();
    let location = &raw mut head;
    unsafe {
        assert_eq!(circle::concat_tail(location, location), Ok(false));
        circle::enqueue_tail(location, link).unwrap();
        assert_eq!(circle::concat_tail(location, location), Ok(true));
        assert_eq!(*location, link);
        assert_eq!((*link).next, link);
        assert_eq!((*link).prev, link);
        circle::dequeue(location, link).unwrap();
        assert!((*location).is_null());
    }
}
