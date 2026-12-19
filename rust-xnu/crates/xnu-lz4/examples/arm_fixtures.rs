//! Produce valid Rust streams or verify original ARM streams from arm64_oracle.py.
use std::{
    env, fs,
    io::{self, Write},
};
use xnu_lz4::{HashTable, decode, encode, encode_bound};
fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().collect();
    assert_eq!(args.len(), 3, "arm_fixtures produce|verify PATH");
    if args[1] == "produce" {
        let mut file = fs::File::create(&args[2])?;
        file.write_all(b"LZ4TEST1")?;
        for case in 0..900usize {
            let length = match case % 7 {
                0 => case % 300 + 1,
                1 => 4096,
                2 => 16384,
                3 => 65536,
                _ => 256 + case * 3,
            };
            let mut state = case as u32 + 1;
            let mut input = vec![0; length];
            for i in 0..length {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                input[i] = match case % 8 {
                    0 => state as u8,
                    1 => 0,
                    2 => (i % 31) as u8,
                    3 => (state % 8) as u8,
                    4 => {
                        if i % 71 == 0 {
                            state as u8
                        } else {
                            0
                        }
                    }
                    5 => (i / 127) as u8,
                    6 => {
                        if i > 137 && i % 211 < 140 {
                            input[i - 137]
                        } else {
                            state as u8
                        }
                    }
                    _ => (i % 255) as u8,
                };
            }
            let mut output = vec![0; encode_bound(length).unwrap()];
            let size = encode(&input, &mut output, &mut HashTable::new()).unwrap();
            file.write_all(&(length as u32).to_le_bytes())?;
            file.write_all(&(size as u32).to_le_bytes())?;
            file.write_all(&input)?;
            file.write_all(&output[..size])?;
        }
        println!("900 valid fixtures written");
    } else {
        assert_eq!(args[1], "verify");
        let bytes = fs::read(&args[2])?;
        assert_eq!(&bytes[..8], b"LZ4TEST1");
        let (mut at, mut count) = (8, 0);
        while at < bytes.len() {
            let size = u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize;
            let packed = u32::from_le_bytes(bytes[at + 4..at + 8].try_into().unwrap()) as usize;
            at += 8;
            let original = &bytes[at..at + size];
            at += size;
            let stream = &bytes[at..at + packed];
            at += packed;
            let mut decoded = vec![0; size];
            let p = decode(stream, &mut decoded).unwrap();
            assert_eq!(p.produced, size);
            assert_eq!(decoded, original);
            count += 1;
        }
        assert_eq!(at, bytes.len());
        println!("{count} original ARM64 encoder streams decoded by Rust");
    }
    Ok(())
}
