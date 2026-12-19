use xnu_vm_compressor::*;
struct Mock {
    wk: CompressionOutcome,
    lz4: u32,
    calls: [u32; 2],
}
impl Backend for Mock {
    fn compress_wkdm(&mut self) -> CompressionOutcome {
        self.calls[0] += 1;
        self.wk
    }
    fn compress_lz4(&mut self) -> u32 {
        self.calls[1] += 1;
        self.lz4
    }
}
fn mock(wk: CompressionOutcome, lz4: u32) -> Mock {
    Mock {
        wk,
        lz4,
        calls: [0, 0],
    }
}

#[test]
fn bootstrap_policy_is_architecture_specific() {
    for profile in [Profile::X86_64_4K, Profile::Arm64_4K, Profile::Arm64_16K] {
        let mut c = Compressor::new(profile, Mode::Default, true);
        c.initialize(BootOptions::default()).unwrap();
        assert_eq!(
            c.mode(),
            if profile == Profile::X86_64_4K {
                Mode::Default
            } else {
                Mode::Hybrid
            }
        );
        assert_eq!(
            c.tunables.lz4_threshold,
            if profile == Profile::Arm64_16K {
                12288
            } else {
                2048
            }
        );
        c.initialize(BootOptions {
            requested_mode: Some(1),
            force_default_wk: true,
            force_hybrid: true,
        })
        .unwrap();
        assert_eq!(c.mode(), Mode::Default);
        let original = c.clone();
        assert_eq!(
            c.initialize(BootOptions {
                requested_mode: Some(4),
                ..BootOptions::default()
            }),
            Err(InitError::InvalidMode(4))
        );
        assert_eq!(c, original);
    }
    let mut x86 = Compressor::new(Profile::X86_64_4K, Mode::Wkdm, false);
    x86.initialize(BootOptions {
        requested_mode: Some(Mode::Lz4 as u32),
        ..BootOptions::default()
    })
    .unwrap();
    assert_eq!(x86.mode(), Mode::Wkdm);
}

#[test]
fn hybrid_does_not_fall_back_after_lz4_failure() {
    let mut c = Compressor::new(Profile::X86_64_4K, Mode::Hybrid, true);
    let mut backend = mock(CompressionOutcome::Encoded(2500), 0);
    let e = c.compress_using(&mut backend).unwrap_err();
    assert_eq!(e.codec, Some(Codec::Lz4));
    assert_eq!(e.error, DispatchError::Incompressible);
    assert_eq!(backend.calls, [1, 1]);
    assert_eq!(c.statistics.wk_compressed_bytes_total, 2500);
    assert_eq!(c.statistics.lz4_compression_failures, 1);
    assert_eq!(c.state.lz4_failure_run_length, 1);
}

#[test]
fn negative_threshold_can_replace_uniform_with_lz4() {
    let mut c = Compressor::new(Profile::Arm64_16K, Mode::Hybrid, true);
    c.tunables.lz4_threshold = -1;
    let mut backend = mock(CompressionOutcome::Uniform(42), 300);
    assert_eq!(c.compress_using(&mut backend).unwrap().codec, Codec::Lz4);
    assert_eq!(backend.calls, [1, 1]);
    assert_eq!(c.statistics.wk_compressed_bytes_total, 4);
    assert_eq!(c.statistics.wks_compressions, 1);
    assert_eq!(c.statistics.lz4_wk_compression_negative_delta, 300);
}

#[test]
fn default_codec_is_not_invented_here() {
    let mut c = Compressor::new(Profile::Arm64_4K, Mode::Default, true);
    let before = c.clone();
    let mut backend = mock(CompressionOutcome::Encoded(100), 200);
    assert_eq!(
        c.compress_using(&mut backend).unwrap_err().error,
        DispatchError::DefaultCodecIsSeparate
    );
    assert_eq!(backend.calls, [0, 0]);
    assert_eq!(c, before);
}

#[test]
fn counters_wrap_and_statistics_can_be_disabled() {
    for collect in [false, true] {
        let mut c = Compressor::new(Profile::X86_64_4K, Mode::Lz4, collect);
        c.state.lz4_failure_run_length = u16::MAX;
        c.state.lz4_total_failures = u32::MAX;
        c.statistics.lz4_compressions = u64::MAX;
        assert!(c.selector_update(0, false, 4096));
        assert_eq!(c.state.lz4_failure_run_length, 0);
        assert_eq!(
            c.state.lz4_total_failures,
            if collect { 0 } else { u32::MAX }
        );
        assert_eq!(
            c.statistics.lz4_compressions,
            if collect { 0 } else { u64::MAX }
        );
    }
}

#[test]
fn scratch_sizes_and_population_sentinel() {
    for profile in [Profile::X86_64_4K, Profile::Arm64_4K, Profile::Arm64_16K] {
        let mut c = Compressor::new(profile, Mode::Default, false);
        assert_eq!(c.legacy_encode_scratch_bytes(), c.page_bytes());
        c.set_mode(Mode::Hybrid);
        assert_eq!(c.legacy_decode_scratch_bytes(), c.page_bytes().max(8192));
        assert_eq!(c.encode_scratch_bytes(), c.page_bytes() + 8192);
        assert_eq!(c.decode_scratch_bytes(), c.page_bytes());
        assert_eq!(
            c.no_population_count(),
            if profile == Profile::X86_64_4K {
                65535
            } else {
                262143
            }
        );
    }
}

fn page(case: usize, words: usize) -> Vec<u32> {
    let mut seed = case as u32 + 1;
    (0..words)
        .map(|i| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            match case % 8 {
                0 => 0,
                1 => 0x2145_6012,
                2 => (i % 31) as u32,
                3 => (seed & 1023) | 0x1234_0000,
                4 => {
                    if i % 113 == 0 {
                        seed
                    } else {
                        0
                    }
                }
                5 => seed,
                6 => (i % 511) as u32 * 3,
                _ => ((i / 4 + i % 4) % 4096) as u32,
            }
        })
        .collect()
}

#[test]
fn real_composed_page_roundtrips() {
    let mut successes = [0; 3];
    let mut failures = 0;
    for profile in [Profile::X86_64_4K, Profile::Arm64_4K, Profile::Arm64_16K] {
        for mode in [Mode::Wkdm, Mode::Lz4, Mode::Hybrid] {
            let mut c = Compressor::new(profile, mode, true);
            if profile == Profile::Arm64_16K {
                c.tunables.lz4_threshold = 12288;
            }
            let mut table = xnu_lz4::HashTable::new();
            let mut temp = vec![0; profile.page_bytes()];
            for case in 0..240 {
                let input = page(case, profile.words());
                let mut output = vec![0xa5; profile.page_bytes() + 512];
                let result = c.compress(
                    &input,
                    &mut output,
                    &mut Scratch {
                        temporary: &mut temp,
                        lz4: &mut table,
                    },
                    profile.page_bytes() as u32,
                );
                match result {
                    Ok(Compressed {
                        outcome: CompressionOutcome::Uniform(value),
                        ..
                    }) => {
                        assert!(input.iter().all(|&word| word == value));
                        successes[0] += 1;
                    }
                    Ok(Compressed {
                        codec,
                        outcome: CompressionOutcome::Encoded(bytes),
                        population_count,
                    }) => {
                        assert_eq!(population_count, c.no_population_count());
                        let mut decoded = vec![0; profile.words()];
                        assert_eq!(
                            c.decompress(codec, &output[..bytes as usize], &mut decoded, &mut temp)
                                .unwrap(),
                            c.no_population_count()
                        );
                        assert_eq!(decoded, input);
                        successes[if codec == Codec::Wkdm { 1 } else { 2 }] += 1;
                    }
                    Err(e) => {
                        assert_eq!(e.error, DispatchError::Incompressible);
                        failures += 1;
                    }
                    other => panic!("unexpected {other:?}"),
                }
            }
        }
    }
    assert!(successes.iter().all(|&count| count > 0));
    assert!(failures > 0);
}

#[test]
fn preflight_errors_leave_state_and_output_unchanged() {
    let mut c = Compressor::new(Profile::Arm64_16K, Mode::Hybrid, true);
    let before = c.clone();
    let mut table = xnu_lz4::HashTable::new();
    let mut temp = [0; 16384];
    let mut output = [0xa5; 16384];
    let mut scratch = Scratch {
        temporary: &mut temp,
        lz4: &mut table,
    };
    assert_eq!(
        c.compress(&[0; 1024], &mut output, &mut scratch, 16384)
            .unwrap_err()
            .error,
        DispatchError::WrongPageLength
    );
    assert_eq!(
        c.compress(&[0; 4096], &mut output, &mut scratch, u32::MAX)
            .unwrap_err()
            .error,
        DispatchError::InvalidBudget
    );
    assert_eq!(
        c.compress(&[0; 4096], &mut output, &mut scratch, 16385)
            .unwrap_err()
            .error,
        DispatchError::OutputTooSmall
    );
    assert_eq!(c, before);
    assert_eq!(output, [0xa5; 16384]);
}

#[test]
fn checked_decode_errors_do_not_claim_page_success() {
    let mut c = Compressor::new(Profile::X86_64_4K, Mode::Hybrid, true);
    let mut page = [0x1234_5678; 1024];
    let mut temp = [0; 4096];
    assert_eq!(
        c.decompress(Codec::Lz4, b"\x30abc", &mut page, &mut temp),
        Err(DecompressError::WrongDecodedSize(3))
    );
    assert_eq!(page, [0x1234_5678; 1024]);
    assert_eq!(c.statistics.lz4_decompressions, 1);
    assert_eq!(
        c.decompress(Codec::Wkdm, &[0xff; 12], &mut page, &mut temp),
        Err(DecompressError::InvalidWkdmHeader)
    );
    assert_eq!(c.statistics.wk_decompressions, 0);
    assert_eq!(page, [0x1234_5678; 1024]);
}

#[test]
fn invalid_backend_sizes_are_explicit() {
    let mut c = Compressor::new(Profile::X86_64_4K, Mode::Wkdm, true);
    assert_eq!(
        c.compress_using(&mut mock(CompressionOutcome::Encoded(0), 0))
            .unwrap_err()
            .error,
        DispatchError::InvalidBackendSize
    );
    c.set_mode(Mode::Lz4);
    assert_eq!(
        c.compress_using(&mut mock(CompressionOutcome::Incompressible, u32::MAX))
            .unwrap_err()
            .error,
        DispatchError::InvalidBackendSize
    );
    let before = c.clone();
    assert!(!c.selector_update(u32::MAX, true, 4096));
    assert_eq!(c, before);
}
