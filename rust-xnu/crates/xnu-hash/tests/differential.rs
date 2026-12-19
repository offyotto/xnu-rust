#![cfg(feature = "c-oracle")]
use xnu_hash::*;

unsafe extern "C" {
    fn reference_jenkins_update(p: *const u8, n: usize, h: u32) -> u32;
    fn reference_jenkins_finish(h: u32) -> u32;
    fn reference_jenkins(p: *const u8, n: usize, h: u32) -> u32;
    fn reference_kernel_pointer(p: usize) -> u32;
    fn reference_uint64(x: u64) -> u32;
}

fn random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn native_integer_and_pointer_parity() {
    let mut state = 0x245c_193a_ef87_623b;
    for input in [0, 1, 15, 16, u32::MAX as u64, u64::MAX, 1 << 63] {
        assert_eq!(os_hash_uint64(input), unsafe { reference_uint64(input) });
        assert_eq!(os_hash_kernel_pointer(input as usize), unsafe {
            reference_kernel_pointer(input as usize)
        });
    }
    for _ in 0..250_000 {
        let input = random(&mut state);
        assert_eq!(os_hash_uint64(input), unsafe { reference_uint64(input) });
        assert_eq!(os_hash_kernel_pointer(input as usize), unsafe {
            reference_kernel_pointer(input as usize)
        });
        assert_eq!(os_hash_jenkins_finish(input as u32), unsafe {
            reference_jenkins_finish(input as u32)
        });
    }
}

#[test]
fn byte_stream_parity() {
    let mut state = 0xa9cb_2871_31f8_604d;
    let mut input = [0_u8; 2048];
    for case in 0..10_000 {
        let len = case % (input.len() + 1);
        for byte in &mut input[..len] {
            *byte = random(&mut state) as u8;
        }
        let seed = random(&mut state) as u32;
        let split = if len == 0 {
            0
        } else {
            random(&mut state) as usize % len
        };
        let first = os_hash_jenkins_update(&input[..split], seed);
        let cfirst = unsafe { reference_jenkins_update(input.as_ptr(), split, seed) };
        assert_eq!(first, cfirst);
        let updated = os_hash_jenkins_update(&input[split..len], first);
        let cupdated =
            unsafe { reference_jenkins_update(input[split..len].as_ptr(), len - split, cfirst) };
        assert_eq!(updated, cupdated);
        assert_eq!(os_hash_jenkins(&input[..len], seed), unsafe {
            reference_jenkins(input.as_ptr(), len, seed)
        });
    }
    // Every one-byte value and an empty input at boundary seeds.
    for seed in [0, 1, u32::MAX] {
        for byte in 0..=255_u8 {
            assert_eq!(os_hash_jenkins(&[byte], seed), unsafe {
                reference_jenkins(&byte, 1, seed)
            });
        }
    }
}
