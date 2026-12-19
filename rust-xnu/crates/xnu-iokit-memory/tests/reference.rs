#![cfg(feature = "c-reference")]
use xnu_iokit_memory as _;
#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
struct Result {
    out: [u64; 48],
    trace_len: u64,
    trace: [u64; 512],
}
extern "C" {
    fn reference_12_0_run(seed: u64, mode: u32, r: *mut Result);
    fn fallback_12_0_run(seed: u64, mode: u32, r: *mut Result);
    fn migrated_12_0_run(seed: u64, mode: u32, r: *mut Result);
    fn reference_12_1_run(seed: u64, mode: u32, r: *mut Result);
    fn fallback_12_1_run(seed: u64, mode: u32, r: *mut Result);
    fn migrated_12_1_run(seed: u64, mode: u32, r: *mut Result);
    fn reference_14_0_run(seed: u64, mode: u32, r: *mut Result);
    fn fallback_14_0_run(seed: u64, mode: u32, r: *mut Result);
    fn migrated_14_0_run(seed: u64, mode: u32, r: *mut Result);
    fn reference_14_1_run(seed: u64, mode: u32, r: *mut Result);
    fn fallback_14_1_run(seed: u64, mode: u32, r: *mut Result);
    fn migrated_14_1_run(seed: u64, mode: u32, r: *mut Result);
}
type Run = unsafe extern "C" fn(u64, u32, *mut Result);
fn check(modes: core::ops::Range<u32>) {
    let variants: [[Run; 3]; 4] = [
        [reference_12_0_run, fallback_12_0_run, migrated_12_0_run],
        [reference_12_1_run, fallback_12_1_run, migrated_12_1_run],
        [reference_14_0_run, fallback_14_0_run, migrated_14_0_run],
        [reference_14_1_run, fallback_14_1_run, migrated_14_1_run],
    ];
    for (v, runs) in variants.into_iter().enumerate() {
        for mode in modes.clone() {
            for s in 0..4096u64 {
                let seed = s.wrapping_mul(0x9e3779b97f4a7c15);
                let mut r = Result {
                    out: [0; 48],
                    trace_len: 0,
                    trace: [0; 512],
                };
                unsafe { runs[0](seed, mode, &mut r) };
                for (k, run) in runs[1..].iter().enumerate() {
                    let mut actual = Result {
                        out: [0; 48],
                        trace_len: 0,
                        trace: [0; 512],
                    };
                    unsafe { run(seed, mode, &mut actual) };
                    assert_eq!(
                        actual, r,
                        "config={v} mode={mode} seed={seed} candidate={k}"
                    );
                }
            }
        }
    }
}
#[test]
fn native_multi_and_sub_paths() {
    check(0..8);
}
#[test]
fn native_dma_and_connected_lifecycles() {
    check(8..13);
}
