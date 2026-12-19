//! Valid-input fixtures for tests/arm64_oracle.py. No malformed data is sent to
//! the upstream assembly. This executable is not part of the no_std library.
#[path = "../tests/common/mod.rs"]
mod common;
use std::{
    fs::File,
    io::{BufWriter, Write},
};
use xnu_wkdm::{CompressError, Profile, compress};

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).expect("output fixture path");
    let mut file = BufWriter::new(File::create(path)?);
    file.write_all(b"WKDMT01\0")?;
    let mut seed = 0x1a352ce229b5f743;
    let mut cases = 0usize;
    for profile in [Profile::Arm64_4K, Profile::Arm64_16K] {
        for case in 0..210 {
            let page = common::page(case, profile.words(), &mut seed);
            let mut scratch = vec![0; profile.scratch_bytes()];
            let mut output = vec![0; profile.max_encoded_bytes()];
            let generous = (profile.max_encoded_bytes() + 1) as u32;
            let first = compress(&page, &mut output, &mut scratch, generous, profile);
            let mut budgets = vec![generous];
            if let Ok(result) = first {
                let size = result.upstream_size();
                if size > 0 {
                    for delta in [-1, 0, 1] {
                        budgets.push((size + delta) as u32);
                    }
                }
            }
            if case % 7 == 0 {
                budgets.extend([0, 1, profile.header_and_tags_bytes() as u32, 2048]);
            }
            for budget in budgets {
                let result = compress(&page, &mut output, &mut scratch, budget, profile);
                let size = match result {
                    Ok(value) => value.upstream_size(),
                    Err(CompressError::BudgetExhausted | CompressError::CheckpointRejected) => -1,
                    other => panic!("unexpected fixture result: {other:?}"),
                };
                file.write_all(&(profile.words() as u32).to_le_bytes())?;
                file.write_all(&budget.to_le_bytes())?;
                file.write_all(&size.to_le_bytes())?;
                for &word in &page {
                    file.write_all(&word.to_le_bytes())?;
                }
                if size > 0 {
                    file.write_all(&output[..size as usize])?;
                }
                cases += 1;
            }
        }
    }
    file.flush()?;
    eprintln!("Generated {cases} ARM64 valid-input cases");
    Ok(())
}
