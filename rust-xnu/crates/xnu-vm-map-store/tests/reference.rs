#![cfg(feature = "reference-tests")]
use xnu_vm_map_store::ffi;
#[repr(C)]
struct Output {
    used: u32,
    diagnostics: u32,
    assertion: u32,
    reserved: u32,
    words: [u64; 8192],
}
type Run = unsafe extern "C" fn(u64, u32, u32, u32, *mut Output);
unsafe extern "C" {
    fn ref0_run(seed: u64, shift: u32, flags: u32, mode: u32, out: *mut Output);
    fn ref1_run(seed: u64, shift: u32, flags: u32, mode: u32, out: *mut Output);
    fn ref2_run(seed: u64, shift: u32, flags: u32, mode: u32, out: *mut Output);
    fn ref3_run(seed: u64, shift: u32, flags: u32, mode: u32, out: *mut Output);
    fn ref4_run(seed: u64, shift: u32, flags: u32, mode: u32, out: *mut Output);
    fn ref5_run(seed: u64, shift: u32, flags: u32, mode: u32, out: *mut Output);
}
fn output() -> Box<Output> {
    Box::new(Output {
        used: 0,
        diagnostics: 0,
        assertion: 0,
        reserved: 0,
        words: [0; 8192],
    })
}
fn compare(seed: u64, shift: u32, flags: u32, mode: u32) {
    // Force resolution of the Rust ABI symbols used by the native callers.
    let _ = ffi::xnu_rust_vm_map_init as *const ();
    for group in [
        [ref0_run as Run, ref1_run, ref2_run],
        [ref3_run, ref4_run, ref5_run],
    ] {
        let mut expected = output();
        // SAFETY: C writes only the supplied repr(C) fixture output, synchronously.
        unsafe { group[0](seed, shift, flags, mode, &mut *expected) };
        for run in &group[1..] {
            let mut actual = output();
            // SAFETY: same native output ABI and independent initialized fixtures.
            unsafe { run(seed, shift, flags, mode, &mut *actual) };
            let context = format!("seed={seed:#x} shift={shift} flags={flags} mode={mode}");
            assert_eq!(actual.assertion, expected.assertion, "{context}");
            assert_eq!(actual.diagnostics, expected.diagnostics, "{context}");
            assert_eq!(actual.used, expected.used, "{context}");
            assert_eq!(
                actual.words[..actual.used as usize],
                expected.words[..expected.used as usize],
                "{context}"
            );
        }
    }
}
#[test]
fn pinned_c_and_actual_c_gate_selections_match_mutation_lookup_and_reset() {
    for seed in 1..=128 {
        for shift in [12, 14] {
            for flags in 0..4 {
                for mode in [0, 4] {
                    compare(seed * 0x9e3779b9, shift, flags, mode);
                }
            }
        }
    }
}
#[test]
fn original_alignment_guards_and_full_subpage_sentinel_traversal_match() {
    for shift in [12, 14] {
        for flags in 0..4 {
            for seed in 0..8 {
                for mode in 1..=3 {
                    compare(seed, shift, flags, mode);
                }
            }
        }
    }
}
