mod common;
use xnu_wkdm::{
    CompressError, Compression, DecodeError, Format, Profile, SPARSE_MAGIC, compress, decompress,
};

fn run(
    input: &[u32],
    profile: Profile,
    budget: u32,
) -> (Result<Compression, CompressError>, Vec<u8>) {
    let mut output = vec![0xa5; profile.max_encoded_bytes()];
    let mut scratch = vec![0xca; profile.scratch_bytes()];
    let result = compress(input, &mut output, &mut scratch, budget, profile);
    (result, output)
}

#[test]
fn zero_and_uniform_pages_are_out_of_band() {
    for profile in [Profile::X86_64_4K, Profile::Arm64_4K, Profile::Arm64_16K] {
        for value in [0, 1, 1023, 1024, 0xfffffc00, u32::MAX] {
            let (result, output) = run(
                &vec![value; profile.words()],
                profile,
                profile.page_bytes() as u32,
            );
            assert_eq!(result, Ok(Compression::Uniform(value)));
            assert!(output.iter().all(|&byte| byte == 0xa5));
        }
    }
}

#[test]
fn preserves_architecture_specific_initial_budget_policy() {
    for budget in [0, 1, 267, 268] {
        assert_eq!(
            run(&vec![0; 1024], Profile::X86_64_4K, budget).0,
            Err(CompressError::BudgetExhausted)
        );
        assert_eq!(
            run(&vec![0; 1024], Profile::Arm64_4K, budget).0,
            Ok(Compression::Uniform(0))
        );
    }
    assert_eq!(
        run(&vec![0; 1024], Profile::X86_64_4K, 269).0,
        Ok(Compression::Uniform(0))
    );
}

#[test]
fn sparse_wire_format_and_final_word_offset() {
    for profile in [Profile::X86_64_4K, Profile::Arm64_16K] {
        let mut page = vec![0; profile.words()];
        page[0] = 0x12345678;
        page[profile.words() - 1] = 0xabcd;
        let (result, output) = run(&page, profile, profile.page_bytes() as u32);
        assert_eq!(
            result,
            Ok(Compression::Encoded {
                bytes: 16,
                format: Format::Sparse
            })
        );
        assert_eq!(&output[..4], &SPARSE_MAGIC.to_le_bytes());
        assert_eq!(&output[4..8], &0x12345678u32.to_le_bytes());
        assert_eq!(&output[8..10], &[0, 0]);
        assert_eq!(
            &output[14..16],
            &((profile.page_bytes() - 4) as u16).to_le_bytes()
        );
        let mut decoded = vec![0xfeedface; profile.words()];
        assert_eq!(
            decompress(&output[..16], &mut decoded, profile),
            Ok(Format::Sparse)
        );
        assert_eq!(decoded, page);
        assert!(output[16..].iter().all(|&byte| byte == 0xa5));
    }
}

#[test]
fn deterministic_roundtrips_all_profiles() {
    let mut seed = 0x482b22a16f0392dc;
    let mut counts = [0usize; 4];
    for profile in [Profile::X86_64_4K, Profile::Arm64_4K, Profile::Arm64_16K] {
        for case in 0..420 {
            let page = common::page(case, profile.words(), &mut seed);
            let (result, output) = run(&page, profile, (profile.max_encoded_bytes() + 1) as u32);
            match result {
                Ok(Compression::Encoded { bytes, format }) => {
                    counts[usize::from(format == Format::Sparse)] += 1;
                    let mut decoded = vec![0x7f7f7f7f; profile.words()];
                    assert_eq!(
                        decompress(&output[..bytes], &mut decoded, profile),
                        Ok(format)
                    );
                    assert_eq!(decoded, page, "case {case}, {profile:?}");
                    assert!(output[bytes..].iter().all(|&byte| byte == 0xa5));
                }
                Ok(Compression::Uniform(value)) => {
                    counts[2] += 1;
                    assert!(page.iter().all(|&word| word == value));
                }
                Err(CompressError::CheckpointRejected) => counts[3] += 1,
                unexpected => panic!("case {case}: {unexpected:?}"),
            }
        }
    }
    assert!(counts.iter().all(|&count| count > 0), "{counts:?}");
}

#[test]
fn budget_boundaries_keep_partial_stream_strictness() {
    let profile = Profile::X86_64_4K;
    let mut page = vec![0x12345678; 1024];
    page[512] = 0x76543210;
    let (result, _) = run(&page, profile, 4096);
    let Compression::Encoded {
        bytes,
        format: Format::Dictionary,
    } = result.unwrap()
    else {
        panic!()
    };
    // Exact hits only after the two misses: the packed-index step permits zero remaining bytes.
    assert!(run(&page, profile, bytes as u32).0.is_ok());
    assert_eq!(
        run(&page, profile, bytes as u32 - 1).0,
        Err(CompressError::BudgetExhausted)
    );
    page[512] = 0x12345679; // a partial match changes the low-bits budget convention
    let (result, _) = run(&page, profile, 4096);
    let Compression::Encoded { bytes, .. } = result.unwrap() else {
        panic!()
    };
    assert_eq!(
        run(&page, profile, bytes as u32).0,
        Err(CompressError::BudgetExhausted)
    );
    assert!(run(&page, profile, bytes as u32 + 1).0.is_ok());
}

#[test]
fn early_checkpoint_rejects_incompressible_prefix() {
    let profile = Profile::X86_64_4K;
    let mut page = vec![0; 1024];
    // Each next high-bit pattern collides in dictionary entry zero.
    for (i, value) in page[..104].iter_mut().enumerate() {
        *value = (i as u32 + 1) << 18;
    }
    assert_eq!(
        run(&page, profile, 100_000).0,
        Err(CompressError::CheckpointRejected)
    );
}

#[test]
fn short_input_scratch_and_output_are_errors_without_output_changes() {
    let profile = Profile::X86_64_4K;
    let mut output = [0xa5; 9];
    let mut scratch = vec![0; 4096];
    let mut page = vec![0; 1024];
    page[7] = 0x12345678;
    assert_eq!(
        compress(&page[..1023], &mut output, &mut scratch, 4096, profile),
        Err(CompressError::WrongPageLength)
    );
    assert_eq!(
        compress(&page, &mut output, &mut scratch[..4095], 4096, profile),
        Err(CompressError::ScratchTooSmall)
    );
    assert_eq!(
        compress(&page, &mut output, &mut scratch, u32::MAX, profile),
        Err(CompressError::InvalidBudget)
    );
    assert_eq!(
        compress(&page, &mut output, &mut scratch, 4096, profile),
        Err(CompressError::OutputTooSmall { needed: 10 })
    );
    assert_eq!(output, [0xa5; 9]);
}

#[test]
fn decoder_checks_bounds_before_writing_output() {
    let profile = Profile::X86_64_4K;
    let mut output = [0xfeedface; 1024];
    assert_eq!(
        decompress(&[], &mut output, profile),
        Err(DecodeError::Truncated)
    );
    assert_eq!(
        decompress(&[0; 267], &mut output, profile),
        Err(DecodeError::Truncated)
    );
    let mut sparse = vec![0; 10];
    sparse[..4].copy_from_slice(&SPARSE_MAGIC.to_le_bytes());
    sparse[4..8].copy_from_slice(&12u32.to_le_bytes());
    sparse[8..10].copy_from_slice(&4096u16.to_le_bytes());
    assert_eq!(
        decompress(&sparse, &mut output, profile),
        Err(DecodeError::InvalidSparseOffset)
    );
    sparse[8..10].copy_from_slice(&1u16.to_le_bytes());
    assert_eq!(
        decompress(&sparse, &mut output, profile),
        Err(DecodeError::InvalidSparseOffset)
    );
    assert_eq!(
        decompress(&sparse[..9], &mut output, profile),
        Err(DecodeError::InvalidSparseLength)
    );
    assert_eq!(output, [0xfeedface; 1024]);
}

#[test]
fn every_stream_truncation_is_rejected_transactionally() {
    let profile = Profile::X86_64_4K;
    let page: Vec<u32> = (0..1024).map(|i| 0x00340000 | (i & 1023)).collect();
    let (result, encoded) = run(&page, profile, 4096);
    let Compression::Encoded {
        bytes,
        format: Format::Dictionary,
    } = result.unwrap()
    else {
        panic!()
    };
    for length in 0..bytes {
        let mut output = [0xfeedface; 1024];
        assert!(decompress(&encoded[..length], &mut output, profile).is_err());
        assert_eq!(output, [0xfeedface; 1024]);
    }
}

#[test]
fn inconsistent_section_counts_and_offsets_are_rejected() {
    let profile = Profile::X86_64_4K;
    let mut stream = vec![0; 268];
    for offset in [0, 4, 8] {
        stream[offset..offset + 4].copy_from_slice(&67u32.to_le_bytes());
    }
    stream[12] = 2; // one full pattern requested but the full-word section is empty
    let mut output = [0xfeedface; 1024];
    assert_eq!(
        decompress(&stream, &mut output, profile),
        Err(DecodeError::InconsistentSections)
    );
    stream[..4].copy_from_slice(&u32::MAX.to_le_bytes());
    assert_eq!(
        decompress(&stream, &mut output, profile),
        Err(DecodeError::InvalidBoundaries)
    );
    assert_eq!(output, [0xfeedface; 1024]);
}

#[test]
fn accepts_unaligned_byte_streams() {
    let profile = Profile::X86_64_4K;
    let page: Vec<u32> = (0..1024).map(|i| i % 256).collect();
    let mut storage = vec![0; profile.max_encoded_bytes() + 1];
    let mut scratch = vec![0; 4097];
    let Compression::Encoded { bytes, .. } =
        compress(&page, &mut storage[1..], &mut scratch[1..], 4096, profile).unwrap()
    else {
        panic!()
    };
    let mut decoded = [0; 1024];
    decompress(&storage[1..bytes + 1], &mut decoded, profile).unwrap();
    assert_eq!(&decoded[..], page);
}

#[test]
fn sparse_repeated_indices_follow_upstream_last_write_behavior() {
    let mut stream = vec![0; 16];
    stream[..4].copy_from_slice(&SPARSE_MAGIC.to_le_bytes());
    stream[4..8].copy_from_slice(&11u32.to_le_bytes());
    stream[10..14].copy_from_slice(&22u32.to_le_bytes());
    let mut output = [9; 1024];
    assert_eq!(
        decompress(&stream, &mut output, Profile::X86_64_4K),
        Ok(Format::Sparse)
    );
    assert_eq!(output[0], 22);
    assert!(output[1..].iter().all(|&word| word == 0));
}
