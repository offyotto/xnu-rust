#![cfg(feature = "reference-tests")]
use std::sync::Mutex;
use xnu_vm_pager::ffi::Hooks;
// Keep Rust exports linked before the native object introduces references.
use xnu_vm_pager::ffi::{xnu_rust_vm_pager_get, xnu_rust_vm_pager_put, xnu_rust_vm_pager_query};
#[repr(C)]
#[derive(Clone, Copy, Debug, Default)]
struct Scenario {
    offset: u64,
    length: u64,
    operation: u32,
    slots: u32,
    null_lookup: u32,
    slot: i32,
    read_result: i32,
    write_result: i32,
    free_result: i32,
    clear_on_read: u32,
    flags: u32,
    page: u32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Snapshot {
    result: i32,
    fault: i32,
    delta: i32,
    slot: i32,
    panic: i32,
    assertion: i32,
    events: u32,
    queries: u64,
    gets: u64,
    puts: u64,
    trace: [u64; 64],
}
impl Default for Snapshot {
    fn default() -> Self {
        Self {
            result: 0,
            fault: 0,
            delta: 0,
            slot: 0,
            panic: 0,
            assertion: 0,
            events: 0,
            queries: 0,
            gets: 0,
            puts: 0,
            trace: [0; 64],
        }
    }
}
unsafe extern "C" {
    fn ref0_run(input: *const Scenario, output: *mut Snapshot);
    fn ref1_run(input: *const Scenario, output: *mut Snapshot);
    fn ref2_run(input: *const Scenario, output: *mut Snapshot);
    fn ref3_run(input: *const Scenario, output: *mut Snapshot);
    fn ref4_run(input: *const Scenario, output: *mut Snapshot);
    fn ref5_run(input: *const Scenario, output: *mut Snapshot);
    fn ref6_run(input: *const Scenario, output: *mut Snapshot);
    fn ref7_run(input: *const Scenario, output: *mut Snapshot);
    fn ref8_run(input: *const Scenario, output: *mut Snapshot);
    fn ref9_run(input: *const Scenario, output: *mut Snapshot);
    fn ref10_run(input: *const Scenario, output: *mut Snapshot);
    fn ref11_run(input: *const Scenario, output: *mut Snapshot);
}
type Runner = unsafe extern "C" fn(*const Scenario, *mut Snapshot);
const RUNNERS: [Runner; 12] = [
    ref0_run, ref1_run, ref2_run, ref3_run, ref4_run, ref5_run, ref6_run, ref7_run, ref8_run,
    ref9_run, ref10_run, ref11_run,
];
static LOCK: Mutex<()> = Mutex::new(());
fn compare(index: usize, input: &Scenario) {
    let mut old = Snapshot::default();
    let mut new = Snapshot::default();
    // SAFETY: valid immutable input and distinct initialized outputs; C shim
    // globals are serialized, and no panic/longjmp crosses an active Rust frame.
    unsafe {
        RUNNERS[index](input, &mut old);
        RUNNERS[index + 1](input, &mut new);
    }
    assert_eq!(old, new, "configuration={index} scenario={input:?}");
    // SAFETY: same shim contract; default-disabled changed C must stay original.
    unsafe {
        RUNNERS[index + 2](input, &mut new);
    }
    assert_eq!(
        old, new,
        "default-disabled configuration={index} scenario={input:?}"
    );
}
fn next(state: &mut u64) -> u64 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    *state ^ (*state >> 29)
}
#[test]
fn actual_c_entry_bodies_match_120000_state_and_callback_traces() {
    let _guard = LOCK.lock().unwrap();
    std::hint::black_box((
        xnu_rust_vm_pager_get as *const (),
        xnu_rust_vm_pager_put as *const (),
        xnu_rust_vm_pager_query as *const (),
    ));
    assert_eq!(
        std::mem::size_of::<Hooks>(),
        9 * std::mem::size_of::<usize>()
    );
    let mut random = 0x842b_u64;
    for index in [0, 3, 6, 9] {
        let page_size = if index < 6 { 4096 } else { 16384 };
        for step in 0..30000 {
            let n = next(&mut random);
            let offset = match step % 12 {
                0 => 0,
                1 => page_size - 1,
                2 => page_size,
                3 => 2 * page_size,
                4 => 127 * page_size,
                5 => 128 * page_size,
                6 => 129 * page_size,
                7 => u64::from(u32::MAX) * page_size,
                8 => (u64::from(u32::MAX) + 1) * page_size,
                9 => u64::MAX,
                _ => n % (300 * page_size),
            };
            let input = Scenario {
                offset,
                length: [0, 0, 0, page_size, 1][(next(&mut random) % 5) as usize],
                operation: (step % 3) as u32,
                slots: [0, 1, 2, 127, 128, 129, 300, u32::MAX][(next(&mut random) % 8) as usize],
                null_lookup: u32::from(n.is_multiple_of(5)),
                slot: [0, 1, 2, 7][(next(&mut random) % 4) as usize],
                read_result: [-7, -6, -5, -4, -3, -2, -1, 0, 1, 2]
                    [(next(&mut random) % 10) as usize],
                write_result: [0, 0, 5, 6, 10][(next(&mut random) % 5) as usize],
                free_result: [0, 0, -2, -5][(next(&mut random) % 4) as usize],
                clear_on_read: (next(&mut random) % 2) as u32,
                flags: next(&mut random) as u32,
                page: next(&mut random) as u32,
            };
            compare(index, &input);
        }
    }
}
#[test]
fn exhaustive_defined_read_results_and_ownership_flags() {
    let _guard = LOCK.lock().unwrap();
    for index in [0, 3, 6, 9] {
        for slot in [0, 1, 2] {
            for result in -7..=1 {
                for flags in 0..32 {
                    for clear in 0..=1 {
                        compare(
                            index,
                            &Scenario {
                                operation: 1,
                                slots: 2,
                                slot,
                                read_result: result,
                                flags,
                                clear_on_read: clear,
                                page: 77,
                                ..Scenario::default()
                            },
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn entry_guards_cover_offset_and_length_boundaries() {
    let _guard = LOCK.lock().unwrap();
    for index in [0, 3, 6, 9] {
        let size = if index < 6 { 4096_u64 } else { 16384_u64 };
        for operation in 0..3 {
            for offset in [
                0,
                1,
                size - 1,
                size,
                2 * size,
                127 * size,
                128 * size,
                u64::from(u32::MAX) * size,
                (u64::from(u32::MAX) + 1) * size,
                u64::MAX,
            ] {
                for length in [0, 1, size] {
                    for slots in [0, 1, 128, u32::MAX] {
                        for null_lookup in 0..=1 {
                            compare(
                                index,
                                &Scenario {
                                    operation,
                                    offset,
                                    length,
                                    slots,
                                    null_lookup,
                                    slot: 1,
                                    page: 47,
                                    flags: C_DONT_BLOCK_FOR_GUARDS,
                                    ..Scenario::default()
                                },
                            );
                        }
                    }
                }
            }
        }
    }
}
const C_DONT_BLOCK_FOR_GUARDS: u32 = 1;
