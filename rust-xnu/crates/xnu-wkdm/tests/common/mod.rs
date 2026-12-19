#![allow(dead_code)]

pub fn next(state: &mut u64) -> u32 {
    *state = state
        .wrapping_mul(6364136223846793005)
        .wrapping_add(1442695040888963407);
    (*state >> 32) as u32
}

pub fn page(case: usize, words: usize, state: &mut u64) -> Vec<u32> {
    let repeated = next(state);
    let group = (next(state) & 0x3fff) << 10;
    let mut prior = 0u32;
    (0..words)
        .map(|index| {
            let random = next(state);
            let value = match case % 14 {
                0 => 0,
                1 => repeated,
                2 => u32::from(index == words - 1) * repeated,
                3 => {
                    if random % 100 < 3 {
                        random
                    } else {
                        0
                    }
                }
                4 => {
                    if random % 100 < 25 {
                        random
                    } else {
                        0
                    }
                }
                5 => {
                    if random % 100 < 80 {
                        random
                    } else {
                        0
                    }
                }
                6 => {
                    if random % 100 < 98 {
                        random
                    } else {
                        0
                    }
                }
                7 => random & 1023,
                8 => group | (random & 1023),
                9 => {
                    if index % 7 != 0 {
                        prior
                    } else {
                        random
                    }
                }
                10 => [0, 1, 1023, 1024, 0xfffffc00, 0xffffffff, repeated][index % 7],
                11 => (random % 16) << 10,
                12 => {
                    if index < words / 10 {
                        0
                    } else {
                        random
                    }
                }
                _ => {
                    if random & 1 == 0 {
                        repeated
                    } else {
                        repeated ^ (random & 1023)
                    }
                }
            };
            prior = value;
            value
        })
        .collect()
}
