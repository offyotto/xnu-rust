//! Bounded functional-parity model over a mock space, not a kernel race test.
//! The build compiles the actual pinned C, gate-off C, and gate-on C/Rust bodies.
//! Every implementation receives the identical deterministic writer schedule.
#![cfg(feature = "c-oracle")]

use core::ffi::c_void;
use xnu_ipc as _;
use xnu_ipc_hash::{entry_generation, make_name};

unsafe extern "C" {
    fn xnu26_right_new() -> *mut c_void;
    fn xnu26_right_free(f: *mut c_void);
    fn xnu26_right_setup(
        f: *mut c_void,
        bits: u32,
        flags: u32,
        request: u32,
        reqtype: u32,
        context: u64,
        srights: u32,
        phase: u32,
    );
    fn xnu26_right_schedule(f: *mut c_void, growth_at: u32, mutation_at: u32, kind: u32);
    fn xnu26_right_schedule_snapshot(f: *mut c_void, out: *mut u64) -> u32;
    fn xnu26_right_dump(f: *mut c_void, out: *mut u64) -> u32;
    fn xnu26_right_reference_dispatch(f: *mut c_void, op: u32, n: u32, n2: u32, r: u16) -> i32;
    fn xnu26_right_bridge_dispatch(f: *mut c_void, op: u32, n: u32, n2: u32, r: u16) -> i32;
    fn xnu26_right_default_dispatch(f: *mut c_void, op: u32, n: u32, n2: u32, r: u16) -> i32;
}

type Dispatch = unsafe extern "C" fn(*mut c_void, u32, u32, u32, u16) -> i32;
struct Fixture(*mut c_void);
impl Fixture {
    fn new() -> Self {
        let p = unsafe { xnu26_right_new() };
        assert!(!p.is_null());
        Self(p)
    }
    fn run(&self, call: Dispatch, bits: u32, g: u32, m: u32, kind: u32) -> Observation {
        unsafe {
            xnu26_right_setup(self.0, bits, 1 | 2 | 16 | 64, 0, 0, 0, 2, 0);
            xnu26_right_schedule(self.0, g, m, kind);
            let result = call(self.0, 0, make_name(1, entry_generation(bits)), 0, 0);
            let mut state = vec![0; 512];
            let len = xnu26_right_dump(self.0, state.as_mut_ptr()) as usize;
            assert!(len <= state.len());
            state.truncate(len);
            let mut model = [0; 16];
            assert_eq!(
                xnu26_right_schedule_snapshot(self.0, model.as_mut_ptr()),
                16
            );
            Observation {
                result,
                state,
                model,
            }
        }
    }
}
impl Drop for Fixture {
    fn drop(&mut self) {
        unsafe { xnu26_right_free(self.0) }
    }
}
#[derive(Debug, PartialEq, Eq)]
struct Observation {
    result: i32,
    state: Vec<u64>,
    model: [u64; 16],
}

#[test]
fn identical_mock_schedules_preserve_lookup_contract() {
    let fixtures = [Fixture::new(), Fixture::new(), Fixture::new()];
    let calls: [Dispatch; 3] = [
        xnu26_right_reference_dispatch,
        xnu26_right_bridge_dispatch,
        xnu26_right_default_dispatch,
    ];
    let mut schedules = 0;
    let mut blocked = 0;
    let mut agml = 0;
    for generation_and_roll in 0..256u32 {
        let bits = (generation_and_roll << 24) | (1 << 16) | 7;
        for growth in 0..6 {
            for mutation in 0..6 {
                for kind in 1..=3 {
                    let observations: [Observation; 3] = core::array::from_fn(|i| {
                        fixtures[i].run(calls[i], bits, growth, mutation, kind)
                    });
                    let c = &observations[0];
                    for other in &observations[1..] {
                        assert_eq!(
                            c, other,
                            "bits={bits:#x} G={growth} M={mutation} kind={kind}"
                        );
                    }
                    let s = c.model;
                    let mutated = s[1] != 0;
                    let denied = mutated && kind != 1;
                    assert_eq!(c.result, if denied { 15 } else { 0 });
                    assert_eq!(s[9], 0, "space lock cannot escape lookup");
                    assert_eq!(s[10], u64::from(!denied), "object lock handoff");
                    assert_eq!(s[11], 0, "SMR must be balanced");
                    let consumed = u64::from(mutated && kind == 2);
                    assert_eq!(s[12], 2 - consumed, "reader invents no references");
                    assert_eq!(s[13], 2 - consumed, "reader changes no send rights");
                    if denied {
                        assert_eq!(s[14], 0x5a5a5a5a, "failure preserves bits output");
                        assert_eq!(s[15], 4, "failure preserves object output");
                    } else {
                        assert_eq!(s[14], u64::from(bits) + u64::from(mutated));
                        assert_eq!(s[15], 1);
                    }
                    if s[2] != 0 {
                        blocked += 1;
                        assert!(!mutated && !denied);
                        assert_eq!(s[10], 1, "writer waits for held object lock");
                    }
                    // G and M after the first captured table but before L:
                    // the old table stays stale; reloading must observe the new one.
                    if (1..=2).contains(&growth) && (growth..=2).contains(&mutation) {
                        agml += 1;
                        assert_eq!(&s[..2], &[1, 1]);
                        assert_eq!((s[4], s[5]), (1, 2));
                        assert_eq!(s[7], u64::from(bits));
                        assert_ne!(s[8], s[7]);
                    }
                    schedules += 1;
                }
            }
        }
    }
    assert_eq!(schedules, 27_648);
    assert_eq!(agml, 2_304);
    assert!(blocked > 0);
    println!(
        "mock parity: {schedules} schedules; {} executions; {agml} A-G-M-L schedules; {blocked} blocked writers; no native kernel execution",
        schedules * 3
    );
}
