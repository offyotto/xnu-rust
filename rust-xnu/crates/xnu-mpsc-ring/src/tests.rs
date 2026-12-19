extern crate std;
use super::*;
use std::panic::{AssertUnwindSafe, catch_unwind};

#[test]
fn validates_dimensions_before_modifying_backing() {
    let mut bytes = [const { AtomicU8::new(13) }; 3];
    let mut slots = [const { WriterSlot::new() }; 1];
    assert_eq!(
        Ring::new(&mut bytes, &mut slots).unwrap_err(),
        InitError::Capacity
    );
    assert_eq!(bytes[0].load(ORDER), 13);
    let mut bytes = [const { AtomicU8::new(42) }; 8];
    let mut slots = [];
    assert_eq!(
        Ring::new(&mut bytes, &mut slots).unwrap_err(),
        InitError::WriterCount
    );
    assert_eq!(bytes[0].load(ORDER), 42);
    let mut slots = [const { WriterSlot::new() }; 256];
    assert_eq!(
        Ring::new(&mut bytes, &mut slots).unwrap_err(),
        InitError::WriterCount
    );
    let mut slots = [const { WriterSlot::new() }; 255];
    let ring = Ring::new(&mut bytes, &mut slots).unwrap();
    assert_eq!(ring.writer_count(), 255);
    assert_eq!(ring.capacity(), 8);
    assert_eq!(ring.available(), 8);
}

#[test]
fn exclusive_endpoint_claims_and_reuse() {
    let mut storage = Storage::<8, 2>::new();
    let ring = storage.ring().unwrap();
    assert!(matches!(ring.producer(2), Err(ClaimError::InvalidWriter)));
    let p = ring.producer(0).unwrap();
    assert_eq!(p.writer_id(), 0);
    assert!(matches!(ring.producer(0), Err(ClaimError::WriterInUse)));
    let _other = ring.producer(1).unwrap();
    drop(p);
    let _replacement = ring.producer(0).unwrap();
    let c = ring.consumer().unwrap();
    assert!(matches!(ring.consumer(), Err(ClaimError::ConsumerInUse)));
    drop(c);
    let _replacement = ring.consumer().unwrap();
}

#[test]
fn exact_full_rule_zero_length_and_physical_wrap() {
    let mut storage = Storage::<8, 1>::new();
    let ring = storage.ring().unwrap();
    let mut p = ring.producer(0).unwrap();
    let mut c = ring.consumer().unwrap();
    assert_eq!(
        p.write(b"12345678"),
        Err(WriteError::Full {
            available_before: 8
        })
    );
    assert_eq!(
        p.write(b"1234567").unwrap(),
        WriteReport {
            available_before: 8,
            written: 7
        }
    );
    assert_eq!(
        p.write(b"x"),
        Err(WriteError::Full {
            available_before: 1
        })
    );
    assert_eq!(
        p.write(b"").unwrap(),
        WriteReport {
            available_before: 1,
            written: 0
        }
    );
    let mut cursor = c.read();
    let mut first = [0; 5];
    assert!(cursor.advance(&mut first));
    assert_eq!(&first, b"12345");
    cursor.commit();
    assert_eq!(cursor.finish(), 5);
    assert_eq!(p.write(b"abcde").unwrap().available_before, 6);
    let mut cursor = c.read();
    let mut all = [0; 7];
    assert!(cursor.advance(&mut all));
    assert_eq!(&all, b"67abcde");
    cursor.commit();
    assert_eq!(cursor.finish(), 7);
    assert_eq!(ring.available(), 8);
}

#[test]
fn cursor_commit_cancel_snapshot_and_failure_are_precise() {
    let mut storage = Storage::<16, 1>::new();
    let ring = storage.ring().unwrap();
    let mut p = ring.producer(0).unwrap();
    let mut c = ring.consumer().unwrap();
    p.write(b"abcdef").unwrap();
    let mut read = c.read();
    p.write(b"gh").unwrap();
    assert_eq!(read.remaining(), 6);
    let original = read.state();
    let mut too_big = [99; 7];
    assert!(!read.advance(&mut too_big));
    assert_eq!(too_big, [99; 7]);
    assert_eq!(read.state(), original);
    assert!(read.advance(&mut [0; 2]));
    read.commit();
    assert!(read.advance(&mut [0; 3]));
    assert_eq!(read.finish(), 2);
    let mut read = c.read();
    assert_eq!(read.remaining(), 6);
    let mut output = [0; 6];
    assert!(read.advance(&mut output));
    assert_eq!(&output, b"cdefgh");
    read.commit();
    read.cancel();
    let mut read = c.read();
    assert_eq!(read.remaining(), 6);
    assert!(read.advance(&mut output));
    assert_eq!(read.finish(), 0);
    assert_eq!(ring.available(), 10);
}

#[test]
fn reserve_publish_blocks_at_earliest_hold() {
    let mut storage = Storage::<32, 3>::new();
    let ring = storage.ring().unwrap();
    let mut first = ring.producer(0).unwrap();
    let mut second = ring.producer(1).unwrap();
    let mut third = ring.producer(2).unwrap();
    let mut consumer = ring.consumer().unwrap();
    first.write(b"pre").unwrap();
    let a = first.begin_write(b"AAAA").unwrap();
    let b = second.begin_write(b"BBBB").unwrap();
    third.write(b"CCCC").unwrap();
    let mut read = consumer.read();
    assert_eq!(read.remaining(), 3);
    assert!(read.advance(&mut [0; 3]));
    read.commit();
    read.finish();
    b.publish();
    assert_eq!(consumer.read().remaining(), 0);
    assert_eq!(a.publish().written, 4);
    let mut read = consumer.read();
    assert_eq!(read.remaining(), 12);
    let mut output = [0; 12];
    assert!(read.advance(&mut output));
    assert_eq!(&output, b"AAAABBBBCCCC");
    read.commit();
    read.finish();
    assert_eq!(ring.available(), 32);
}

#[test]
fn dropping_or_unwinding_pending_write_completes_but_forgetting_cannot_expose_it() {
    let mut storage = Storage::<32, 2>::new();
    let ring = storage.ring().unwrap();
    let mut p = ring.producer(0).unwrap();
    let mut p2 = ring.producer(1).unwrap();
    let mut c = ring.consumer().unwrap();
    drop(p.begin_write(b"drop").unwrap());
    let result = catch_unwind(AssertUnwindSafe(|| {
        let _pending = p.begin_write(b"panic").unwrap();
        panic!("deliberate unwind after reservation");
    }));
    assert!(result.is_err());
    let mut read = c.read();
    let mut data = [0; 9];
    assert!(read.advance(&mut data));
    assert_eq!(&data, b"droppanic");
    read.commit();
    read.finish();
    core::mem::forget(p.begin_write(b"hidden").unwrap());
    assert_eq!(p.write(b"x"), Err(WriteError::ReservationOutstanding));
    drop(p);
    assert!(matches!(ring.producer(0), Err(ClaimError::WriterInUse)));
    p2.write(b"later").unwrap();
    assert_eq!(c.read().remaining(), 0);
}

#[test]
fn positions_wrap_with_pending_writes_at_every_u32_boundary() {
    // Tests the Rust sequence domain. The C oracle is deliberately not used
    // for held-write rollover; this representation is an intentional change.
    for start in (u32::MAX - 64)..=u32::MAX {
        let mut storage = Storage::<64, 2>::new();
        let ring = storage.ring().unwrap();
        ring.head_tail.store(packed(start, start), ORDER);
        let mut p = ring.producer(0).unwrap();
        let mut p2 = ring.producer(1).unwrap();
        let mut c = ring.consumer().unwrap();
        let a = p.begin_write(b"ABCDEFGH").unwrap();
        p2.write(b"abcdefgh").unwrap();
        assert_eq!(c.read().remaining(), 0, "start={start}");
        a.publish();
        let mut read = c.read();
        assert_eq!(read.remaining(), 16, "start={start}");
        let mut output = [0; 16];
        assert!(read.advance(&mut output));
        assert_eq!(&output, b"ABCDEFGHabcdefgh");
        assert_eq!(read.state().position, start.wrapping_add(16));
        read.commit();
        assert_eq!(read.finish(), 16);
        assert_eq!(ring.available(), 64);
    }
}

#[test]
fn speculative_holds_outside_snapshot_do_not_regress_cursor() {
    let mut storage = Storage::<64, 2>::new();
    let ring = storage.ring().unwrap();
    ring.head_tail.store(packed(24, 16), ORDER);
    ring.writers[0].hold.store(8, ORDER);
    ring.writers[1].hold.store(32, ORDER);
    assert_eq!(
        ring.snapshot(),
        CursorState {
            commit_position: 16,
            position: 16,
            limit: 24
        }
    );
    ring.head_tail.store(packed(4, u32::MAX - 7), ORDER);
    ring.writers[0].hold.store(u64::from(u32::MAX - 15), ORDER);
    ring.writers[1].hold.store(8, ORDER);
    assert_eq!(ring.snapshot().limit, 4);
    ring.writers[0].hold.store(u64::from(u32::MAX), ORDER);
    assert_eq!(ring.snapshot().limit, u32::MAX);
}

#[cfg(feature = "alloc")]
#[test]
fn owned_storage_allocation_and_reinitialization() {
    use crate::owned::{AllocationError, OwnedStorage};
    assert!(matches!(
        OwnedStorage::new(0, 1),
        Err(AllocationError::Dimensions(InitError::Capacity))
    ));
    assert!(matches!(
        OwnedStorage::new(30, 1),
        Err(AllocationError::Dimensions(InitError::Capacity))
    ));
    assert!(matches!(
        OwnedStorage::new(4, 0),
        Err(AllocationError::Dimensions(InitError::WriterCount))
    ));
    let mut storage = OwnedStorage::new(8, 2).unwrap();
    {
        let ring = storage.ring();
        ring.producer(0).unwrap().write(b"old").unwrap();
        assert_eq!(ring.available(), 253);
    }
    let ring = storage.ring();
    assert_eq!(ring.available(), 256);
    assert_eq!(ring.consumer().unwrap().read().remaining(), 0);
}

#[test]
fn debug_is_bounded_and_does_not_expose_payload_or_source() {
    let mut storage = Storage::<1024, 1>::new();
    {
        let ring = storage.ring().unwrap();
        let mut producer = ring.producer(0).unwrap();
        let pending = producer.begin_write(b"hidden source bytes").unwrap();
        for rendered in [std::format!("{ring:?}"), std::format!("{pending:?}")] {
            assert!(rendered.len() < 160);
            assert!(!rendered.contains("104, 105, 100, 100, 101, 110"));
            assert!(!rendered.contains("hidden"));
            assert!(!rendered.contains("data"));
            assert!(!rendered.contains("bytes"));
        }
        pending.publish();
        drop(producer);
    }
    assert!(std::format!("{storage:?}").len() < 100);
    #[cfg(feature = "alloc")]
    {
        let storage = crate::owned::OwnedStorage::new(12, 2).unwrap();
        assert!(std::format!("{storage:?}").len() < 100);
    }
}
