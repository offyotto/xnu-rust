#![cfg(feature = "upstream-oracle")]
mod common;
use xnu_wkdm::{CompressError, Compression, Profile, compress, decompress};

#[repr(align(16))]
struct Aligned<T>(T);

unsafe extern "C" {
    #[link_name = "_WKdm_compress_new"]
    fn original_compress(
        source: *const u32,
        output: *mut u32,
        scratch: *mut u32,
        budget: u32,
    ) -> i32;
    #[link_name = "_WKdm_decompress_new"]
    fn original_decompress(source: *const u32, output: *mut u32, scratch: *mut u32, bytes: u32);
}

fn compare(page: &[u32], budget: u32) -> i32 {
    let mut original_output = Aligned([0xa5a5a5a5u32; 1091]);
    let mut original_scratch = Aligned([0xcacacacau32; 1024]);
    // SAFETY: page has 1024 words; writable buffers have documented full
    // capacities, are 16-byte aligned, and none of the regions overlap.
    let original_size = unsafe {
        original_compress(
            page.as_ptr(),
            original_output.0.as_mut_ptr(),
            original_scratch.0.as_mut_ptr(),
            budget,
        )
    };
    let original_bytes: Vec<u8> = original_output
        .0
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .collect();
    let mut output = [0xa5; 4364];
    let mut scratch = [0xca; 4096];
    let rust = compress(page, &mut output, &mut scratch, budget, Profile::X86_64_4K);
    let rust_size = match rust {
        Ok(result) => result.upstream_size(),
        Err(CompressError::BudgetExhausted | CompressError::CheckpointRejected) => -1,
        other => panic!("unexpected Rust status {other:?}, budget={budget}"),
    };
    assert_eq!(
        rust_size, original_size,
        "budget={budget}, Rust result={rust:?}"
    );
    if original_size > 0 {
        let bytes = original_size as usize;
        assert_eq!(
            &output[..bytes],
            &original_bytes[..bytes],
            "compressed bytes at budget {budget}"
        );
        let mut from_original = [0xfeedface; 1024];
        decompress(
            &original_bytes[..bytes],
            &mut from_original,
            Profile::X86_64_4K,
        )
        .unwrap();
        assert_eq!(&from_original[..], page, "original -> Rust");
        let mut rust_words = Aligned([0u32; 1091]);
        for (index, &byte) in output[..bytes].iter().enumerate() {
            rust_words.0[index / 4] |= u32::from(byte) << (index % 4 * 8);
        }
        let mut from_rust = Aligned([0xfeedfaceu32; 1024]);
        // SAFETY: only valid compressor-produced input reaches the legacy decoder.
        unsafe {
            original_decompress(
                rust_words.0.as_ptr(),
                from_rust.0.as_mut_ptr(),
                original_scratch.0.as_mut_ptr(),
                bytes as u32,
            );
        }
        assert_eq!(&from_rust.0[..], page, "Rust -> original");
        assert!(output[bytes..].iter().all(|&byte| byte == 0xa5));
    } else if let Ok(Compression::Uniform(value)) = rust {
        assert!(page.iter().all(|&word| word == value));
        assert!(output.iter().all(|&byte| byte == 0xa5));
    }
    original_size
}

#[test]
fn original_assembly_differential_and_bidirectional_interoperability() {
    let mut seed = 0x4e251bbd5087a992;
    let mut outcomes = [0; 3];
    for case in 0..1400 {
        let page = common::page(case, 1024, &mut seed);
        let result = compare(&page, 4365);
        outcomes[if result < 0 {
            0
        } else if result == 0 {
            1
        } else {
            2
        }] += 1;
        // Exercise each representation's exact budget boundary, including the
        // original strict-versus-nonstrict difference between packing sections.
        if result > 0 {
            for delta in [-1i32, 0, 1] {
                compare(&page, (result + delta) as u32);
            }
        }
        if case % 14 < 4 || case % 19 == 0 {
            for budget in [0, 1, 267, 268, 269, 271, 272, 273, 512, 1024, 2048, 4096] {
                compare(&page, budget);
            }
        }
    }
    assert!(outcomes.iter().all(|&count| count > 0), "{outcomes:?}");
}

#[test]
fn original_assembly_padding_boundaries_and_dictionary_collisions() {
    for hits in 1..40 {
        let mut page = vec![0; 1024];
        for (index, word) in page.iter_mut().take(100 + hits).enumerate() {
            *word = 0x18c000 | ((index % hits + 1) as u32);
        }
        compare(&page, 4096);
    }
    let mut seed = 0xa7231425691584dc;
    for case in 0..200 {
        let page: Vec<u32> = (0..1024)
            .map(|index| {
                let x = common::next(&mut seed);
                if index < case {
                    x & 1023
                } else {
                    (x % 8) << 18 | (x & 1023)
                }
            })
            .collect();
        compare(&page, 4365);
    }
}

#[cfg(feature = "ffi")]
#[test]
fn c_consumer_uses_all_six_rust_abi_symbols() {
    unsafe extern "C" {
        fn wkdm_rust_c_abi_roundtrip() -> i32;
    }
    // SAFETY: the C consumer allocates separate, correctly sized/aligned local
    // arrays and passes only encoder-generated valid streams to the decoder.
    assert_eq!(unsafe { wkdm_rust_c_abi_roundtrip() }, 0);
}
