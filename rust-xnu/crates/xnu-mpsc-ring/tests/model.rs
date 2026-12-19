use std::collections::VecDeque;
use xnu_mpsc_ring::{Storage, WriteError};

fn next(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state
}
fn model<const CAP: usize>(mut state: u64) {
    let mut storage = Storage::<CAP, 2>::new();
    let ring = storage.ring().unwrap();
    let mut producer = ring.producer(0).unwrap();
    let mut consumer = ring.consumer().unwrap();
    let mut model = VecDeque::<u8>::new();
    for _ in 0..50_000 {
        if next(&mut state) & 3 != 0 {
            let len = ((next(&mut state) >> 32) as usize) % (CAP + 1);
            let data: Vec<u8> = (0..len).map(|_| (next(&mut state) >> 40) as u8).collect();
            let available = (CAP - model.len()) as u32;
            if data.len() < available as usize {
                let report = producer.write(&data).unwrap();
                assert_eq!(report.available_before, available);
                assert_eq!(report.written as usize, len);
                model.extend(data);
            } else {
                assert_eq!(
                    producer.write(&data),
                    Err(WriteError::Full {
                        available_before: available
                    })
                );
            }
        } else {
            let mut cursor = consumer.read();
            assert_eq!(cursor.remaining() as usize, model.len());
            let mut position = 0;
            let mut commit = 0;
            for _ in 0..((next(&mut state) >> 32) % 7) {
                let len = ((next(&mut state) >> 32) as usize) % (CAP + 1);
                let mut output = vec![0x6d; len];
                let expected = len <= model.len() - position;
                assert_eq!(cursor.advance(&mut output), expected);
                if expected {
                    assert_eq!(
                        output,
                        model
                            .iter()
                            .copied()
                            .skip(position)
                            .take(len)
                            .collect::<Vec<_>>()
                    );
                    position += len;
                } else {
                    assert_eq!(output, vec![0x6d; len]);
                }
                if next(&mut state) & 4 == 0 {
                    cursor.commit();
                    commit = position;
                }
            }
            if next(&mut state) & 8 == 0 {
                assert_eq!(cursor.finish() as usize, commit);
                model.drain(..commit);
            } else {
                cursor.cancel();
            }
        }
        assert_eq!(ring.available() as usize, CAP - model.len());
    }
}

#[test]
fn byte_deque_model_matches_bounded_transactions() {
    for seed in [1, 0xdeadbeefcafe, u64::MAX] {
        model::<2>(seed);
        model::<8>(seed);
        model::<64>(seed);
        model::<512>(seed);
    }
}
