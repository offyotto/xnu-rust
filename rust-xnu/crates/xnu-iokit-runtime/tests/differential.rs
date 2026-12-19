#![cfg(feature = "c-reference")]

// Compiled actual source entry points, not a Rust reimplementation oracle.
// Taking the exported functions also ensures migrated C++ -> Rust symbols
// resolve in the test executable.
use xnu_iokit_runtime::object::xnu_iokit_object_count;

#[repr(C)]
#[derive(Default, Debug, PartialEq, Eq)]
struct ObjectResult {
    raw: u32,
    returned: i32,
    freed: u32,
    panic: u32,
}
#[repr(C)]
#[derive(Debug, PartialEq, Eq)]
struct MatchResult {
    returned: u32,
    keys_raw: u32,
    keys_freed: u32,
    iterator_raw: u32,
    iterator_freed: u32,
    property_raw: u32,
    property_freed: u32,
    compares: u32,
    lookups: u32,
    copies: u32,
    equals: u32,
    trace_len: u32,
    trace: [u32; 96],
}
impl Default for MatchResult {
    fn default() -> Self {
        // Every member is an integer or integer array.
        unsafe { core::mem::zeroed() }
    }
}
type ObjectFn = unsafe extern "C" fn(u32, u32, u32, i32, *mut ObjectResult);
type MatchingFn = unsafe extern "C" fn(u32, u32, u32, u32, u32, *mut MatchResult);
extern "C" {
    fn reference_0_object(raw: u32, op: u32, tag: u32, when: i32, out: *mut ObjectResult);
    fn reference_1_object(raw: u32, op: u32, tag: u32, when: i32, out: *mut ObjectResult);
    fn fallback_0_object(raw: u32, op: u32, tag: u32, when: i32, out: *mut ObjectResult);
    fn fallback_1_object(raw: u32, op: u32, tag: u32, when: i32, out: *mut ObjectResult);
    fn migrated_0_object(raw: u32, op: u32, tag: u32, when: i32, out: *mut ObjectResult);
    fn migrated_1_object(raw: u32, op: u32, tag: u32, when: i32, out: *mut ObjectResult);
    fn reference_0_matching(
        kind: u32,
        flags: u32,
        n: u32,
        nonstr: u32,
        fail: u32,
        out: *mut MatchResult,
    );
    fn reference_1_matching(
        kind: u32,
        flags: u32,
        n: u32,
        nonstr: u32,
        fail: u32,
        out: *mut MatchResult,
    );
    fn fallback_0_matching(
        kind: u32,
        flags: u32,
        n: u32,
        nonstr: u32,
        fail: u32,
        out: *mut MatchResult,
    );
    fn fallback_1_matching(
        kind: u32,
        flags: u32,
        n: u32,
        nonstr: u32,
        fail: u32,
        out: *mut MatchResult,
    );
    fn migrated_0_matching(
        kind: u32,
        flags: u32,
        n: u32,
        nonstr: u32,
        fail: u32,
        out: *mut MatchResult,
    );
    fn migrated_1_matching(
        kind: u32,
        flags: u32,
        n: u32,
        nonstr: u32,
        fail: u32,
        out: *mut MatchResult,
    );
}
const OBJECTS: [[ObjectFn; 3]; 2] = [
    [reference_0_object, fallback_0_object, migrated_0_object],
    [reference_1_object, fallback_1_object, migrated_1_object],
];
const MATCHING: [[MatchingFn; 3]; 2] = [
    [
        reference_0_matching,
        fallback_0_matching,
        migrated_0_matching,
    ],
    [
        reference_1_matching,
        fallback_1_matching,
        migrated_1_matching,
    ],
];
fn object(raw: u32, op: u32, tag: u32, when: i32, debug: usize) {
    let mut results = core::array::from_fn::<_, 3, _>(|_| ObjectResult::default());
    for (call, result) in OBJECTS[debug].iter().zip(&mut results) {
        unsafe { call(raw, op, tag, when, result) };
    }
    for result in &results[1..] {
        assert_eq!(
            &results[0], result,
            "raw={raw:#x} op={op} tag={tag} when={when} DEBUG={debug}"
        );
    }
}

#[test]
fn exhaustive_low_count_and_collection_transitions() {
    // Explicit reference forces inclusion of the Rust implementation when all
    // calls under test originate in the native object files.
    assert_ne!(xnu_iokit_object_count as *const () as usize, 0);
    for low in 0..=0xffff {
        for high in [0, 1] {
            for tag in 0..=1 {
                for debug in 0..=1 {
                    for op in [1, 4] {
                        object((high << 16) | low, op, tag, 1, debug);
                    }
                }
            }
        }
    }
}

#[test]
fn signed_thresholds_sentinels_public_overloads_and_c_entrypoints() {
    for high in [0, 1, 2, 3, 0x7fff, 0xfffd, 0xfffe, 0xffff] {
        for low in [0, 1, 2, 3, 0x7fff, 0xfffc, 0xfffd, 0xfffe, 0xffff] {
            for when in [i32::MIN, -1, 0, 1, 2, 65534, 65535, 65536, i32::MAX] {
                for tag in 0..=1 {
                    for debug in 0..=1 {
                        for op in 0..10 {
                            object((high << 16) | low, op, tag, when, debug);
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn randomized_raw_state_snapshots() {
    let mut state = 0x7581_39acu32;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        state
    };
    for _ in 0..100_000 {
        let raw = next();
        let op = next() % 10;
        let tag = next() & 1;
        let when = next() as i32;
        for debug in 0..=1 {
            object(raw, op, tag, when, debug);
        }
    }
}

#[test]
fn production_matching_cleanup_and_virtual_dispatch_matrix() {
    for kind in 0..4 {
        for flags in 0..128 {
            for n in 0..=4 {
                for nonstring in 0..=5 {
                    for fail in 0..=5 {
                        for (debug, functions) in MATCHING.iter().enumerate() {
                            let mut results =
                                core::array::from_fn::<_, 3, _>(|_| MatchResult::default());
                            for (call, result) in functions.iter().zip(&mut results) {
                                unsafe { call(kind, flags, n, nonstring, fail, result) };
                            }
                            for result in &results[1..] {
                                assert_eq!(&results[0], result,
                                    "kind={kind} flags={flags} n={n} nonstring={nonstring} fail={fail} DEBUG={debug}");
                            }
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn matching_contract_is_not_simplified_into_conventional_error_rules() {
    let run = |flags, n, nonstr, fail| {
        let mut out = MatchResult::default();
        unsafe { migrated_0_matching(2, flags, n, nonstr, fail, &mut out) };
        out
    };
    let absent = run(1, 2, 0, 0);
    assert_eq!(
        (absent.returned, absent.keys_raw, absent.keys_freed),
        (0, 1, 0)
    );
    assert_eq!(absent.trace_len, 0);
    let failed_iterator = run(4, 2, 0, 0);
    assert_eq!(
        (failed_iterator.returned, failed_iterator.keys_freed),
        (1, 1)
    );
    assert_eq!(
        &failed_iterator.trace[..failed_iterator.trace_len as usize],
        &[40, 83]
    );
    let nonstring = run(0, 3, 2, 3);
    assert_eq!((nonstring.returned, nonstring.compares), (1, 1));
    assert_eq!(
        (
            nonstring.keys_freed,
            nonstring.iterator_freed,
            nonstring.property_raw
        ),
        (1, 1, 1)
    );
    let short_circuit = run(0, 3, 0, 2);
    assert_eq!(
        (
            short_circuit.returned,
            short_circuit.compares,
            short_circuit.copies
        ),
        (0, 2, 1)
    );
    let equal_null = run(16 | 64, 1, 0, 0);
    assert_eq!(
        (equal_null.returned, equal_null.equals, equal_null.copies),
        (1, 1, 1)
    );
}
