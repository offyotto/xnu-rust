use std::{
    sync::{
        atomic::{AtomicUsize, Ordering},
        mpsc,
    },
    thread,
    time::{Duration, Instant},
};
use xnu_mpsc_ring::{Storage, WriteError};

fn record(writer: u32, sequence: u32) -> [u8; 16] {
    let mut result = [0u8; 16];
    result[..4].copy_from_slice(&writer.to_le_bytes());
    result[4..8].copy_from_slice(&sequence.to_le_bytes());
    result[8..12].copy_from_slice(&(!writer).to_le_bytes());
    result[12..].copy_from_slice(&(!sequence).to_le_bytes());
    result
}
fn stress<const CAPACITY: usize>() {
    const COUNT: u32 = 10_000;
    let mut storage = Storage::<CAPACITY, 4>::new();
    let ring = storage.ring().unwrap();
    let completed = AtomicUsize::new(0);
    let started = Instant::now();
    thread::scope(|scope| {
        for writer in 0..4 {
            let mut producer = ring.producer(writer).unwrap();
            let completed = &completed;
            scope.spawn(move || {
                for sequence in 0..COUNT {
                    let bytes = record(u32::from(writer), sequence);
                    loop {
                        assert!(
                            started.elapsed() < Duration::from_secs(30),
                            "producer timed out"
                        );
                        match producer.begin_write(&bytes) {
                            Ok(pending) => {
                                if sequence.is_multiple_of(17) {
                                    thread::yield_now();
                                }
                                assert_eq!(pending.publish().written, 16);
                                break;
                            }
                            Err(WriteError::Full { .. }) => thread::yield_now(),
                            Err(error) => panic!("unexpected error {error:?}"),
                        }
                    }
                }
                completed.fetch_add(1, Ordering::Release);
            });
        }
        let mut consumer = ring.consumer().unwrap();
        let mut next = [0u32; 4];
        let mut received = 0u32;
        while received < COUNT * 4 {
            assert!(
                started.elapsed() < Duration::from_secs(30),
                "consumer timed out"
            );
            let mut cursor = consumer.read();
            assert_eq!(cursor.remaining() % 16, 0);
            let mut bytes = [0u8; 16];
            while cursor.advance(&mut bytes) {
                let writer = u32::from_le_bytes(bytes[..4].try_into().unwrap());
                let sequence = u32::from_le_bytes(bytes[4..8].try_into().unwrap());
                assert!(writer < 4);
                assert_eq!(
                    bytes,
                    record(writer, sequence),
                    "partially published or interleaved payload"
                );
                assert_eq!(
                    sequence, next[writer as usize],
                    "per-writer order or duplicate/loss"
                );
                next[writer as usize] += 1;
                received += 1;
                cursor.commit();
            }
            cursor.finish();
            thread::yield_now();
        }
        assert_eq!(next, [COUNT; 4]);
    });
    assert_eq!(completed.load(Ordering::Acquire), 4);
    assert_eq!(ring.available(), CAPACITY as u32);
}

#[test]
fn simultaneous_writers_preserve_whole_records_order_and_delivery() {
    stress::<64>();
    stress::<256>();
    stress::<4096>();
}

#[test]
fn held_writer_and_concurrent_later_publication_bound_the_reader() {
    let mut storage = Storage::<64, 2>::new();
    let ring = storage.ring().unwrap();
    let (ready_tx, ready_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    thread::scope(|scope| {
        let mut first = ring.producer(0).unwrap();
        scope.spawn(move || {
            let pending = first.begin_write(b"first---").unwrap();
            ready_tx.send(()).unwrap();
            release_rx.recv_timeout(Duration::from_secs(10)).unwrap();
            pending.publish();
        });
        ready_rx.recv_timeout(Duration::from_secs(10)).unwrap();
        let mut second = ring.producer(1).unwrap();
        second.write(b"second--").unwrap();
        let mut consumer = ring.consumer().unwrap();
        for _ in 0..1_000 {
            let mut cursor = consumer.read();
            assert_eq!(cursor.remaining(), 0);
            let mut output = [42; 1];
            assert!(!cursor.advance(&mut output));
            assert_eq!(output, [42]);
            cursor.finish();
        }
        release_tx.send(()).unwrap();
    });
    let mut consumer = ring.consumer().unwrap();
    let mut cursor = consumer.read();
    assert_eq!(cursor.remaining(), 16);
    let mut output = [0; 16];
    assert!(cursor.advance(&mut output));
    assert_eq!(&output, b"first---second--");
    cursor.commit();
    cursor.finish();
}

#[test]
fn cursor_keeps_unconsumed_bytes_reserved_during_concurrent_writes() {
    let mut storage = Storage::<64, 2>::new();
    let ring = storage.ring().unwrap();
    ring.producer(0).unwrap().write(&[0x55; 48]).unwrap();
    let mut consumer = ring.consumer().unwrap();
    let mut cursor = consumer.read();
    assert!(cursor.advance(&mut [0; 32]));
    cursor.commit();
    thread::scope(|scope| {
        let mut producer = ring.producer(1).unwrap();
        scope.spawn(move || {
            for _ in 0..10_000 {
                assert_eq!(
                    producer.write(&[0x66; 16]),
                    Err(WriteError::Full {
                        available_before: 16
                    })
                );
            }
        });
    });
    let mut tail = [0; 16];
    assert!(cursor.advance(&mut tail));
    assert_eq!(tail, [0x55; 16]);
    assert_eq!(cursor.finish(), 32);
    ring.producer(1).unwrap().write(&[0x66; 16]).unwrap();
    let mut cursor = consumer.read();
    let mut data = [0; 32];
    assert!(cursor.advance(&mut data));
    assert_eq!(data[..16], [0x55; 16]);
    assert_eq!(data[16..], [0x66; 16]);
}
