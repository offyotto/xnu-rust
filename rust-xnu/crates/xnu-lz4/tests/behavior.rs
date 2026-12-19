use xnu_lz4::*;

fn roundtrip(data: &[u8]) -> Vec<u8> {
    let mut scratch = HashTable::new();
    let mut wire = vec![0xa5; encode_bound(data.len()).unwrap()];
    let size = encode(data, &mut wire, &mut scratch).unwrap();
    wire.truncate(size);
    let mut result = vec![0xcc; data.len() + 7];
    let p = decode(&wire, &mut result).unwrap();
    assert_eq!(p.stop, DecodeStop::InputEnd);
    assert_eq!((p.consumed, p.produced), (size, data.len()));
    assert_eq!(&result[..data.len()], data);
    assert_eq!(&result[data.len()..], &[0xcc; 7]);
    wire
}

#[test]
fn table_layout_and_initial_state() {
    assert_eq!(ENCODE_SCRATCH_SIZE, 8192);
    assert_eq!(core::mem::size_of::<HashEntry>(), 8);
    assert_eq!(core::mem::align_of::<HashEntry>(), 4);
    assert_eq!(core::mem::offset_of!(HashEntry, word), 4);
    assert!(
        HashTable::new()
            .entries()
            .iter()
            .all(|e| e.offset == 0x8000_0000 && e.word == 0)
    );
    assert_eq!(DECODE_SCRATCH_SIZE, 0);
}

#[test]
fn empty_and_small_buffers() {
    assert_eq!(encode(&[], &mut [], &mut HashTable::new()), Ok(0));
    for size in 0..300 {
        for pattern in 0..3 {
            let data: Vec<u8> = (0..size)
                .map(|i| match pattern {
                    0 => 0,
                    1 => i as u8,
                    _ => (i % 7) as u8,
                })
                .collect();
            roundtrip(&data);
        }
    }
}

#[test]
fn large_roundtrip_corpus() {
    let mut state = 0x926d_2ac1_u32;
    for case in 0..1200 {
        let size = match case % 8 {
            0 => 4096,
            1 => 16384,
            2 => 65535,
            3 => 65536,
            4 => 65537,
            _ => (case * 29) % 10000,
        };
        let mut data = vec![0; size];
        for i in 0..size {
            state ^= state << 13;
            state ^= state >> 17;
            state ^= state << 5;
            data[i] = match case % 7 {
                0 => state as u8,
                1 => 0,
                2 => (i % (case % 113 + 1)) as u8,
                3 => {
                    if i % 47 == 0 {
                        state as u8
                    } else {
                        0
                    }
                }
                4 => (state % 4) as u8,
                5 => {
                    if i > 64 && i % 79 < 40 {
                        data[i - 63]
                    } else {
                        state as u8
                    }
                }
                _ => (i / 127) as u8,
            };
        }
        roundtrip(&data);
    }
}

#[test]
fn final_literals_and_length_extensions() {
    for size in [1, 14, 15, 16, 269, 270, 271, 524, 525, 526, 4350, 4351] {
        // Force all literals through a block shorter than the match-search zone.
        let data = vec![0x51; size];
        let wire = roundtrip(&data);
        assert!(!wire.is_empty());
    }
    assert_eq!(roundtrip(b"abcdefghijklmno"), b"\xf0\0abcdefghijklmno");
    assert_eq!(roundtrip(b"abc"), b"\x30abc");
}

#[test]
fn repeated_match_uses_forward_copy_not_memmove() {
    for distance in 1..32 {
        let prefix: Vec<u8> = (0..distance).map(|i| 65 + i as u8).collect();
        let mut wire = vec![((distance.min(15) as u8) << 4) | 15];
        if distance >= 15 {
            wire.push((distance - 15) as u8);
        }
        wire.extend(&prefix);
        wire.extend((distance as u16).to_le_bytes());
        wire.extend([255, 5]); // 279 matched bytes
        let mut output = vec![0; distance + 279];
        let p = decode(&wire, &mut output).unwrap();
        assert_eq!(p.produced, output.len());
        for (i, byte) in output.iter().enumerate() {
            assert_eq!(*byte, prefix[i % distance]);
        }
    }
}

#[test]
fn history_is_readable_but_not_overwritten() {
    let mut output = [b'a', b'b', b'c', 0, 0, 0, 0, 0, 0, 0];
    let p = decode_with_history(&[3, 3, 0], &mut output, 3).unwrap();
    assert_eq!(&output, b"abcabcabca");
    assert_eq!((p.consumed, p.produced), (3, 7));
    assert_eq!(
        decode_with_history(&[], &mut output, 11).unwrap_err().kind,
        DecodeErrorKind::InvalidHistory
    );
}

#[test]
fn short_output_returns_prefix_and_original_cursor() {
    let mut out = [0; 3];
    let p = decode(b"\x60abcdef", &mut out).unwrap();
    assert_eq!(
        p,
        DecodeProgress {
            consumed: 1,
            produced: 3,
            stop: DecodeStop::OutputFull
        }
    );
    assert_eq!(&out, b"abc");
    let mut out = [0; 8];
    let p = decode(b"\x1fa\x01\x00\x00", &mut out).unwrap();
    assert_eq!(
        p,
        DecodeProgress {
            consumed: 5,
            produced: 8,
            stop: DecodeStop::OutputFull
        }
    );
    assert_eq!(&out, b"aaaaaaaa");
    assert_eq!(decode(&[], &mut []).unwrap().stop, DecodeStop::OutputFull);
}

#[test]
fn checked_decoder_errors_and_last_good_progress() {
    let cases: &[(&[u8], DecodeErrorKind)] = &[
        (&[0xf0], DecodeErrorKind::TruncatedLength),
        (&[0x30, b'a'], DecodeErrorKind::TruncatedLiteral),
        (&[0x10, b'a', 1], DecodeErrorKind::TruncatedDistance),
        (&[0x10, b'a', 0, 0], DecodeErrorKind::InvalidDistance),
        (&[0x10, b'a', 2, 0], DecodeErrorKind::InvalidDistance),
        (&[0x1f, b'a', 1, 0], DecodeErrorKind::TruncatedLength),
    ];
    for (wire, kind) in cases {
        let e = decode(wire, &mut [0xcc; 64]).unwrap_err();
        assert_eq!((e.kind, e.consumed, e.produced), (*kind, 0, 0));
    }
    let mut out = [0; 30];
    let e = decode(b"\x10a\x01\x00\xf0", &mut out).unwrap_err();
    assert_eq!((e.consumed, e.produced), (4, 5));
    assert_eq!(&out[..5], b"aaaaa");
}

#[test]
fn xnu_margin_budget_is_not_wire_length() {
    let mut scratch = HashTable::new();
    assert_eq!(
        encode(b"abc", &mut [0; 128], &mut scratch),
        Err(EncodeError::OutputFull)
    );
    assert_eq!(encode(b"abc", &mut [0; 129], &mut scratch), Ok(4));
    let data = [42; 15];
    assert_eq!(
        encode(&data, &mut [0; 145], &mut scratch),
        Err(EncodeError::OutputFull)
    );
    assert_eq!(encode(&data, &mut [0; 146], &mut scratch), Ok(17));
    assert_eq!(encode_bound(usize::MAX), None);
}

#[test]
fn incremental_worker_concatenation() {
    let data: Vec<u8> = (0..16384)
        .map(|i| ((i / 1200 + i % 31) % 256) as u8)
        .collect();
    let mut scratch = HashTable::new();
    let mut worker = Encoder::new(&data, &mut scratch);
    let mut wire = Vec::new();
    for limit in [1024, 2048, 4096] {
        let mut out = vec![0; encode_bound(limit).unwrap()];
        let p = worker.process(&mut out, limit, true).unwrap();
        assert!(p.consumed <= limit);
        assert_eq!(p.stop, EncodeStop::FinalLiteralsSkipped);
        wire.extend_from_slice(&out[..p.produced]);
    }
    let mut out = vec![0; encode_bound(worker.remaining()).unwrap()];
    let p = worker.process(&mut out, worker.remaining(), false).unwrap();
    assert_eq!(p.stop, EncodeStop::InputComplete);
    wire.extend_from_slice(&out[..p.produced]);
    assert_eq!(worker.position(), data.len());
    let mut decoded = vec![0; data.len()];
    assert_eq!(decode(&wire, &mut decoded).unwrap().produced, data.len());
    assert_eq!(decoded, data);
}

#[test]
fn encoder_range_errors_do_not_mutate_output() {
    let input = [0; 512];
    let mut scratch = HashTable::new();
    let mut worker = Encoder::new(&input, &mut scratch);
    let mut out = [0xa5; 1024];
    assert_eq!(
        worker.process(&mut out, 513, false),
        Err(EncodeError::InvalidRange)
    );
    assert_eq!(
        worker.process(&mut out, usize::MAX, false),
        Err(EncodeError::InvalidRange)
    );
    assert_eq!(out, [0xa5; 1024]);
    assert_eq!(worker.position(), 0);
}

#[test]
fn skip_literals_can_make_zero_progress() {
    let mut scratch = HashTable::new();
    let mut worker = Encoder::new(b"abcdefg", &mut scratch);
    let p = worker.process(&mut [0; 512], 7, true).unwrap();
    assert_eq!(
        p,
        EncodeProgress {
            consumed: 0,
            produced: 0,
            stop: EncodeStop::FinalLiteralsSkipped
        }
    );
    assert_eq!(worker.position(), 0);
}

#[test]
fn optional_early_abort_is_per_session() {
    let mut seed = 0x218c_437b_u32;
    let input: Vec<_> = (0..4096)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as u8
        })
        .collect();
    let mut scratch = HashTable::new();
    let mut encoder =
        Encoder::with_options(&input, &mut scratch, EncodeOptions { early_abort: true });
    let mut output = [0xa5; 8192];
    let p = encoder.process(&mut output, input.len(), false).unwrap();
    assert_eq!(p.stop, EncodeStop::EarlyAbort);
    assert_eq!((p.consumed, p.produced, encoder.early_aborts()), (0, 0, 1));
    assert_eq!(output, [0xa5; 8192]);
    let p = encoder.process(&mut output, 128, false).unwrap();
    assert_eq!(p.stop, EncodeStop::InputComplete);
    assert_eq!(encoder.early_aborts(), 1);
    // This configurable path does not alter the default complete-buffer encoder.
    assert!(encode(&input, &mut output, &mut scratch).is_ok());
}
