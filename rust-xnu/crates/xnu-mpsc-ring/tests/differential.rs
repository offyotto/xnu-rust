#![cfg(feature = "c-oracle")]
use core::{
    ffi::c_void,
    mem::{align_of, offset_of, size_of},
};
use xnu_mpsc_ring::{CursorState, Storage, WriteError};

unsafe extern "C" {
    fn ring_oracle_new(power: u8, writers: u8) -> *mut c_void;
    fn ring_oracle_delete(ring: *mut c_void);
    fn ring_oracle_write(ring: *mut c_void, writer: u8, data: *const u8, size: u32) -> u32;
    fn ring_oracle_start(ring: *mut c_void) -> CursorState;
    fn ring_oracle_advance(
        ring: *mut c_void,
        cursor: *mut CursorState,
        target: *mut u8,
        size: u32,
    ) -> bool;
    fn ring_oracle_commit(ring: *mut c_void, cursor: *mut CursorState);
    fn ring_oracle_finish(ring: *mut c_void, cursor: CursorState);
    fn ring_oracle_cancel(ring: *mut c_void, cursor: CursorState);
    fn ring_oracle_available(ring: *mut c_void) -> u32;
    fn ring_oracle_head(ring: *mut c_void) -> u32;
    fn ring_oracle_tail(ring: *mut c_void) -> u32;
    fn ring_oracle_bytes(ring: *mut c_void, target: *mut u8);
    fn ring_oracle_cursor_size() -> usize;
    fn ring_oracle_cursor_alignment() -> usize;
    fn ring_oracle_cursor_position_offset() -> usize;
    fn ring_oracle_cursor_limit_offset() -> usize;
}
struct Oracle(*mut c_void);
impl Drop for Oracle {
    fn drop(&mut self) {
        unsafe { ring_oracle_delete(self.0) }
    }
}
fn random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn cursor_value_layout_matches_original_header() {
    unsafe {
        assert_eq!(size_of::<CursorState>(), ring_oracle_cursor_size());
        assert_eq!(align_of::<CursorState>(), ring_oracle_cursor_alignment());
        assert_eq!(
            offset_of!(CursorState, position),
            ring_oracle_cursor_position_offset()
        );
        assert_eq!(
            offset_of!(CursorState, limit),
            ring_oracle_cursor_limit_offset()
        );
    }
}

fn run<const CAP: usize>(seed: u64, steps: usize) {
    let oracle = Oracle(unsafe { ring_oracle_new(CAP.trailing_zeros() as u8, 3) });
    assert!(!oracle.0.is_null());
    let mut storage = Storage::<CAP, 3>::new();
    let ring = storage.ring().unwrap();
    let mut producers = [
        ring.producer(0).unwrap(),
        ring.producer(1).unwrap(),
        ring.producer(2).unwrap(),
    ];
    let mut consumer = ring.consumer().unwrap();
    let mut rng = seed;
    let mut expected_bytes = vec![0u8; CAP];
    let mut payload = vec![0u8; CAP + 2];
    let mut oracle_bytes = vec![0u8; CAP];
    for step in 0..steps {
        if !random(&mut rng).is_multiple_of(3) {
            let size = (random(&mut rng) as usize) % (CAP + 2);
            let writer = (random(&mut rng) % 3) as usize;
            for byte in &mut payload[..size] {
                *byte = random(&mut rng) as u8;
            }
            let head = unsafe { ring_oracle_head(oracle.0) };
            let actual = producers[writer].write(&payload[..size]);
            let available =
                unsafe { ring_oracle_write(oracle.0, writer as u8, payload.as_ptr(), size as u32) };
            let rust_available = match actual {
                Ok(report) => {
                    assert!((size as u32) < available);
                    assert_eq!(report.written, size as u32);
                    for (index, &byte) in payload[..size].iter().enumerate() {
                        expected_bytes[(head as usize + index) % CAP] = byte;
                    }
                    report.available_before
                }
                Err(WriteError::Full { available_before }) => {
                    assert!(size as u32 >= available);
                    available_before
                }
                Err(error) => panic!("unexpected {error:?}"),
            };
            assert_eq!(
                rust_available, available,
                "capacity {CAP}, seed {seed}, step {step}"
            );
        } else {
            let mut rust_cursor = consumer.read();
            let mut c_cursor = unsafe { ring_oracle_start(oracle.0) };
            let start = c_cursor.position;
            assert_eq!(rust_cursor.state(), c_cursor);
            for _ in 0..(random(&mut rng) % 9) {
                let size = random(&mut rng) as usize % (CAP + 2);
                let mut a = vec![0xE5; size];
                let mut b = a.clone();
                let ok = rust_cursor.advance(&mut a);
                let c_ok = unsafe {
                    ring_oracle_advance(oracle.0, &mut c_cursor, b.as_mut_ptr(), size as u32)
                };
                assert_eq!(ok, c_ok);
                assert_eq!(a, b);
                assert_eq!(rust_cursor.state(), c_cursor);
                if random(&mut rng).is_multiple_of(2) {
                    rust_cursor.commit();
                    unsafe { ring_oracle_commit(oracle.0, &mut c_cursor) };
                    assert_eq!(rust_cursor.state(), c_cursor);
                }
            }
            if random(&mut rng).is_multiple_of(3) {
                rust_cursor.cancel();
                unsafe { ring_oracle_cancel(oracle.0, c_cursor) };
            } else {
                assert_eq!(
                    rust_cursor.finish(),
                    c_cursor.commit_position.wrapping_sub(start)
                );
                unsafe { ring_oracle_finish(oracle.0, c_cursor) };
            }
        }
        assert_eq!(ring.available(), unsafe { ring_oracle_available(oracle.0) });
        let cursor = consumer.read();
        assert_eq!(cursor.state().position, unsafe {
            ring_oracle_tail(oracle.0)
        });
        assert_eq!(cursor.state().limit, unsafe { ring_oracle_head(oracle.0) });
        unsafe { ring_oracle_bytes(oracle.0, oracle_bytes.as_mut_ptr()) };
        assert_eq!(oracle_bytes, expected_bytes);
    }
}

#[test]
fn seeded_operation_traces_match_pinned_c() {
    for seed in [1, 0x1f3bc954, 0x987654321abcdef, u64::MAX] {
        run::<2>(seed, 10_000);
        run::<4>(seed, 10_000);
        run::<8>(seed, 10_000);
        run::<32>(seed, 10_000);
        run::<256>(seed, 10_000);
    }
}
