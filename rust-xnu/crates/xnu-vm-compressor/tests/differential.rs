#![cfg(feature = "reference-tests")]
use std::sync::Mutex;
use xnu_vm_compressor::*;
static C_GLOBALS: Mutex<()> = Mutex::new(());
#[repr(C)]
#[derive(Default, Debug)]
struct Probe {
    codec: u16,
    reserved: u16,
    size: i32,
    population: u32,
    wk_calls: u32,
    lz4_calls: u32,
    incomp_copy: i32,
}
type Policy = unsafe extern "C" fn(
    *const Tunables,
    *mut SelectorState,
    *mut Statistics,
    i32,
    i32,
    i32,
    i32,
) -> i32;
type Compress = unsafe extern "C" fn(
    i32,
    *const Tunables,
    *mut SelectorState,
    *mut Statistics,
    i32,
    i32,
    i32,
    *const u8,
    *mut u8,
    i32,
    *mut Probe,
);
type Decompress =
    unsafe extern "C" fn(*const u8, *mut u8, u32, u32, *mut Statistics, *mut u32) -> i32;
type Init = unsafe extern "C" fn(i32, *mut Tunables, i32, i32, i32) -> i32;
type ScratchFn = unsafe extern "C" fn(i32) -> usize;
type Layout = unsafe extern "C" fn(i32) -> usize;
struct Oracle {
    profile: Profile,
    stats: bool,
    policy: Policy,
    compress: Compress,
    decompress: Decompress,
    init: Init,
    scratch: ScratchFn,
    layout: Layout,
}
macro_rules! declare {
    ($p:ident, $c:ident, $d:ident, $i:ident, $s:ident, $l:ident) => {
        unsafe extern "C" {
            fn $p(
                t: *const Tunables,
                s: *mut SelectorState,
                st: *mut Statistics,
                a: i32,
                l: i32,
                d: i32,
                w: i32,
            ) -> i32;
            fn $c(
                m: i32,
                t: *const Tunables,
                s: *mut SelectorState,
                st: *mut Statistics,
                w: i32,
                l: i32,
                r: i32,
                src: *const u8,
                dst: *mut u8,
                b: i32,
                p: *mut Probe,
            );
            fn $d(
                s: *const u8,
                d: *mut u8,
                n: u32,
                c: u32,
                st: *mut Statistics,
                p: *mut u32,
            ) -> i32;
            fn $i(m: i32, t: *mut Tunables, r: i32, w: i32, h: i32) -> i32;
            fn $s(m: i32) -> usize;
            fn $l(w: i32) -> usize;
        }
    };
}
declare!(
    ref0_policy,
    ref0_compress,
    ref0_decompress,
    ref0_init,
    ref0_scratch,
    ref0_layout
);
declare!(
    ref1_policy,
    ref1_compress,
    ref1_decompress,
    ref1_init,
    ref1_scratch,
    ref1_layout
);
declare!(
    ref2_policy,
    ref2_compress,
    ref2_decompress,
    ref2_init,
    ref2_scratch,
    ref2_layout
);
declare!(
    ref3_policy,
    ref3_compress,
    ref3_decompress,
    ref3_init,
    ref3_scratch,
    ref3_layout
);
declare!(
    ref4_policy,
    ref4_compress,
    ref4_decompress,
    ref4_init,
    ref4_scratch,
    ref4_layout
);
declare!(
    ref5_policy,
    ref5_compress,
    ref5_decompress,
    ref5_init,
    ref5_scratch,
    ref5_layout
);
fn oracles() -> [Oracle; 6] {
    [
        Oracle {
            profile: Profile::X86_64_4K,
            stats: false,
            policy: ref0_policy,
            compress: ref0_compress,
            decompress: ref0_decompress,
            init: ref0_init,
            scratch: ref0_scratch,
            layout: ref0_layout,
        },
        Oracle {
            profile: Profile::X86_64_4K,
            stats: true,
            policy: ref1_policy,
            compress: ref1_compress,
            decompress: ref1_decompress,
            init: ref1_init,
            scratch: ref1_scratch,
            layout: ref1_layout,
        },
        Oracle {
            profile: Profile::Arm64_4K,
            stats: false,
            policy: ref2_policy,
            compress: ref2_compress,
            decompress: ref2_decompress,
            init: ref2_init,
            scratch: ref2_scratch,
            layout: ref2_layout,
        },
        Oracle {
            profile: Profile::Arm64_4K,
            stats: true,
            policy: ref3_policy,
            compress: ref3_compress,
            decompress: ref3_decompress,
            init: ref3_init,
            scratch: ref3_scratch,
            layout: ref3_layout,
        },
        Oracle {
            profile: Profile::Arm64_16K,
            stats: false,
            policy: ref4_policy,
            compress: ref4_compress,
            decompress: ref4_decompress,
            init: ref4_init,
            scratch: ref4_scratch,
            layout: ref4_layout,
        },
        Oracle {
            profile: Profile::Arm64_16K,
            stats: true,
            policy: ref5_policy,
            compress: ref5_compress,
            decompress: ref5_decompress,
            init: ref5_init,
            scratch: ref5_scratch,
            layout: ref5_layout,
        },
    ]
}
fn next(seed: &mut u32) -> u32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    *seed
}
fn tune(seed: &mut u32) -> Tunables {
    let values = [0, 1, 2, 16, 65535, 65536, u32::MAX];
    let mut choose = || values[next(seed) as usize % values.len()];
    Tunables {
        lz4_selection_max: choose(),
        wkdm_reeval_threshold: choose() as i32,
        lz4_threshold: choose() as i32,
        lz4_max_failure_skips: choose(),
        lz4_max_failure_run_length: choose(),
        lz4_max_preselects: choose(),
        lz4_run_preselection_threshold: choose(),
        lz4_run_continue_bytes: choose(),
        lz4_profitable_bytes: choose(),
    }
}
fn state(seed: &mut u32) -> SelectorState {
    SelectorState {
        lz4_selection_run: next(seed) as u16,
        lz4_run_length: next(seed) as u16,
        lz4_preselects: next(seed) as u16,
        lz4_total_preselects: next(seed),
        lz4_failure_skips: next(seed) as u16,
        lz4_total_failure_skips: next(seed),
        lz4_failure_run_length: next(seed) as u16,
        lz4_total_unprofitables: next(seed) as u16,
        lz4_total_negatives: next(seed),
        lz4_total_failures: next(seed),
    }
}
fn stats() -> Statistics {
    Statistics {
        lz4_compressions: u64::MAX,
        lz4_compression_failures: u64::MAX,
        lz4_compressed_bytes: u64::MAX - 10,
        lz4_wk_compression_delta: u64::MAX - 1,
        lz4_wk_compression_negative_delta: u64::MAX - 7,
        wk_compressions: u64::MAX,
        wk_sv_compressions: u64::MAX,
        wk_compression_failures: u64::MAX,
        wk_compressed_bytes_total: u64::MAX - 100,
        wk_compressions_exclusive: u64::MAX,
        wk_compressed_bytes_exclusive: u64::MAX - 100,
        wks_compressions: u64::MAX,
        ..Statistics::default()
    }
}

#[test]
fn exact_selector_counters_and_optional_statistics() {
    let _lock = C_GLOBALS.lock().unwrap();
    let mut seed = 0x1453_6589;
    for oracle in oracles() {
        let mut r = Compressor::new(oracle.profile, Mode::Hybrid, oracle.stats);
        r.state = state(&mut seed);
        r.statistics = stats();
        let (mut cs, mut ct) = (r.state, r.statistics);
        for step in 0..20000 {
            if step % 5 == 0 {
                r.tunables = tune(&mut seed);
            }
            if step % 3 == 0 {
                let c = unsafe { (oracle.policy)(&r.tunables, &mut cs, &mut ct, 0, 0, 0, 0) };
                assert_eq!(r.preselect() as i32, c);
            } else {
                let lz4 = [0, 1, 500, 1536, 2048, 4095, 16383][next(&mut seed) as usize % 7];
                let wk = next(&mut seed) % 16385;
                let did = next(&mut seed) & 1 != 0;
                unsafe {
                    (oracle.policy)(&r.tunables, &mut cs, &mut ct, 1, lz4, did as i32, wk as i32);
                }
                assert!(r.selector_update(lz4 as u32, did, wk));
            }
            assert_eq!(
                r.state, cs,
                "step={step} profile={:?} stats={}",
                oracle.profile, oracle.stats
            );
            assert_eq!(r.statistics, ct);
        }
    }
}

struct Mock {
    wk: i32,
    lz4: u32,
    calls: [u32; 2],
}
impl Backend for Mock {
    fn compress_wkdm(&mut self) -> CompressionOutcome {
        self.calls[0] += 1;
        match self.wk {
            -1 => CompressionOutcome::Incompressible,
            0 => CompressionOutcome::Uniform(0),
            v => CompressionOutcome::Encoded(v as u32),
        }
    }
    fn compress_lz4(&mut self) -> u32 {
        self.calls[1] += 1;
        self.lz4
    }
}
#[repr(align(64))]
struct Aligned<T>(T);

#[test]
fn exact_dispatch_paths_over_all_profiles_and_stats_builds() {
    let _lock = C_GLOBALS.lock().unwrap();
    let mut seed = 0x8131_9632;
    let input = Aligned([0u8; 16384]);
    let mut output = Aligned([0u8; 20000]);
    for oracle in oracles() {
        for case in 0..6000 {
            let mode = Mode::from_raw(next(&mut seed) % 4).unwrap();
            let mut r = Compressor::new(oracle.profile, mode, oracle.stats);
            r.tunables = tune(&mut seed);
            r.state = state(&mut seed);
            r.statistics = stats();
            let (mut cs, mut ct) = (r.state, r.statistics);
            let wk = [-1, 0, 1, 500, 2048, 2500, 4095, 12288, 16383][next(&mut seed) as usize % 9];
            let lz4 = [0, 1, 500, 1536, 2048, 4095, 16383][next(&mut seed) as usize % 7];
            let mut p = Probe::default();
            unsafe {
                (oracle.compress)(
                    mode as i32,
                    &r.tunables,
                    &mut cs,
                    &mut ct,
                    wk,
                    lz4,
                    0,
                    input.0.as_ptr(),
                    output.0.as_mut_ptr(),
                    20000,
                    &mut p,
                );
            }
            let mut b = Mock {
                wk,
                lz4: lz4 as u32,
                calls: [0, 0],
            };
            let (size, codec, pop) = match r.compress_using(&mut b) {
                Ok(c) => (
                    c.outcome.upstream_size(),
                    c.codec as u16,
                    c.population_count,
                ),
                Err(e) => (-1, e.codec.map_or(0xffff, |c| c as u16), e.population_count),
            };
            assert_eq!(
                (size, codec, pop),
                (p.size, p.codec, p.population),
                "case={case}, {p:?}"
            );
            assert_eq!(b.calls, [p.wk_calls, p.lz4_calls]);
            assert_eq!(p.incomp_copy, 7);
            assert_eq!(r.state, cs);
            assert_eq!(r.statistics, ct);
        }
    }
}

#[test]
fn actual_upstream_x86_composed_codec_interoperability() {
    let _lock = C_GLOBALS.lock().unwrap();
    let mut seed = 0x132c_4431;
    for oracle in oracles().into_iter().take(2) {
        for case in 0..600 {
            let mut input = Aligned([0u32; 1024]);
            for (i, w) in input.0.iter_mut().enumerate() {
                let n = next(&mut seed);
                *w = match case % 8 {
                    0 => 0,
                    1 => 0x1245_6789,
                    2 => (i % 17) as u32,
                    3 => (n & 1023) | 0x1234_0000,
                    4 => {
                        if i % 47 == 0 {
                            n
                        } else {
                            0
                        }
                    }
                    5 => n,
                    6 => (i / 127) as u32,
                    _ => ((i % 511) * 3) as u32,
                };
            }
            for mode in [Mode::Wkdm, Mode::Lz4, Mode::Hybrid] {
                let mut r = Compressor::new(oracle.profile, mode, oracle.stats);
                if case % 7 == 0 {
                    r.tunables = tune(&mut seed);
                    r.state = state(&mut seed);
                }
                let (mut cs, mut ct) = (r.state, r.statistics);
                let mut c_out = Aligned([0xa5; 8192]);
                let mut r_out = Aligned([0xa5; 8192]);
                let mut p = Probe::default();
                let budget = [128, 512, 2048, 4096, 5000][case % 5];
                unsafe {
                    (oracle.compress)(
                        mode as i32,
                        &r.tunables,
                        &mut cs,
                        &mut ct,
                        0,
                        0,
                        1,
                        input.0.as_ptr().cast(),
                        c_out.0.as_mut_ptr(),
                        budget,
                        &mut p,
                    );
                }
                let mut temp = [0; 4096];
                let mut table = xnu_lz4::HashTable::new();
                let result = r.compress(
                    &input.0,
                    &mut r_out.0,
                    &mut Scratch {
                        temporary: &mut temp,
                        lz4: &mut table,
                    },
                    budget as u32,
                );
                let (size, codec, pop) = match result {
                    Ok(c) => (
                        c.outcome.upstream_size(),
                        c.codec as u16,
                        c.population_count,
                    ),
                    Err(e) => (-1, e.codec.map_or(0xffff, |c| c as u16), e.population_count),
                };
                assert_eq!(
                    (size, codec, pop),
                    (p.size, p.codec, p.population),
                    "case={case} mode={mode:?} budget={budget}"
                );
                assert_eq!(r.state, cs);
                assert_eq!(r.statistics, ct);
                if size > 0 {
                    let n = size as usize;
                    assert_eq!(&r_out.0[..n], &c_out.0[..n]);
                    let mut from_c = Aligned([0u32; 1024]);
                    r.decompress(
                        Codec::from_raw(codec).unwrap(),
                        &c_out.0[..n],
                        &mut from_c.0,
                        &mut temp,
                    )
                    .unwrap();
                    assert_eq!(from_c.0, input.0);
                    let mut from_r = Aligned([0u32; 1024]);
                    let mut c_pop = 0;
                    let success = unsafe {
                        (oracle.decompress)(
                            r_out.0.as_ptr(),
                            from_r.0.as_mut_ptr().cast(),
                            n as u32,
                            codec as u32,
                            &mut ct,
                            &mut c_pop,
                        )
                    };
                    assert_eq!(success, 1);
                    assert_eq!(from_r.0, input.0);
                    assert_eq!(c_pop, pop);
                    assert_eq!(r.statistics, ct);
                }
            }
        }
    }
}

#[test]
fn boot_options_sizes_and_native_layout() {
    let _lock = C_GLOBALS.lock().unwrap();
    for oracle in oracles() {
        let expected = [
            core::mem::size_of::<SelectorState>(),
            core::mem::size_of::<Tunables>(),
            core::mem::size_of::<Statistics>(),
            core::mem::offset_of!(SelectorState, lz4_total_preselects),
            core::mem::offset_of!(SelectorState, lz4_total_failure_skips),
            core::mem::offset_of!(SelectorState, lz4_total_failures),
        ];
        for (i, &size) in expected.iter().enumerate() {
            assert_eq!(unsafe { (oracle.layout)(i as i32) }, size);
        }
        for initial in 0..4 {
            for requested in -1..4 {
                for flags in 0..4 {
                    let mut r = Compressor::new(
                        oracle.profile,
                        Mode::from_raw(initial).unwrap(),
                        oracle.stats,
                    );
                    let mut tune = r.tunables;
                    let expected = unsafe {
                        (oracle.init)(
                            initial as i32,
                            &mut tune,
                            requested,
                            flags & 1,
                            (flags >> 1) & 1,
                        )
                    };
                    r.initialize(BootOptions {
                        requested_mode: if requested < 0 {
                            None
                        } else {
                            Some(requested as u32)
                        },
                        force_default_wk: flags & 1 != 0,
                        force_hybrid: flags & 2 != 0,
                    })
                    .unwrap();
                    assert_eq!(r.mode() as i32, expected);
                    assert_eq!(r.tunables, tune);
                    assert_eq!(r.legacy_encode_scratch_bytes(), unsafe {
                        (oracle.scratch)(r.mode() as i32)
                    });
                }
            }
        }
    }
}
