// Copyright (c) 2016-2016 Apple Inc. All rights reserved. See ../NOTICE.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecodeStop {
    /// All declared source bytes consumed at an instruction/literal boundary.
    InputEnd,
    /// Only a prefix of the decoded output fits. This is success in the C API.
    OutputFull,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DecodeProgress {
    /// Mirrors the C worker's source pointer, not a resumable partial-instruction state.
    pub consumed: usize,
    /// Newly written bytes; does not include preexisting history.
    pub produced: usize,
    pub stop: DecodeStop,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecodeErrorKind {
    TruncatedLength,
    TruncatedLiteral,
    TruncatedDistance,
    InvalidDistance,
    LengthOverflow,
    InvalidHistory,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct DecodeError {
    pub kind: DecodeErrorKind,
    /// Source position of last fully completed instruction.
    pub consumed: usize,
    /// Output count of last fully completed instruction; failed literals may
    /// have modified later bytes, as with the original worker.
    pub produced: usize,
}

/// Decode the raw stream. A smaller output buffer deliberately returns its
/// decoded prefix with `OutputFull`, matching `lz4raw_decode_buffer`.
/// Use `InputEnd` and the expected output length when complete output is required.
pub fn decode(input: &[u8], output: &mut [u8]) -> Result<DecodeProgress, DecodeError> {
    decode_with_history(input, output, 0)
}

/// Decode after `history` existing output bytes. Matches may refer to that prefix;
/// it is never overwritten. Both returned counts exclude the history.
///
/// The source cursor on output exhaustion may be inside an instruction, and
/// must not be used alone to resume. Retain/replay the original input for larger
/// output, or split only at a known complete-instruction boundary.
pub fn decode_with_history(
    input: &[u8],
    output: &mut [u8],
    history: usize,
) -> Result<DecodeProgress, DecodeError> {
    if history > output.len() {
        return Err(DecodeError {
            kind: DecodeErrorKind::InvalidHistory,
            consumed: 0,
            produced: 0,
        });
    }
    let (mut source, mut dest) = (0, history);
    if dest == output.len() {
        return Ok(DecodeProgress {
            consumed: 0,
            produced: 0,
            stop: DecodeStop::OutputFull,
        });
    }
    while source < input.len() {
        let (good_source, good_dest) = (source, dest);
        let error = |kind| DecodeError {
            kind,
            consumed: good_source,
            produced: good_dest - history,
        };
        let command = input[source];
        source += 1;
        let mut literal = usize::from(command >> 4);
        let mut matched = 4 + usize::from(command & 15);
        if literal == 15 {
            literal = length(input, &mut source, literal).map_err(error)?;
        }
        if literal > input.len() - source {
            return Err(error(DecodeErrorKind::TruncatedLiteral));
        }
        if literal > output.len() - dest {
            let n = output.len() - dest;
            output[dest..].copy_from_slice(&input[source..source + n]);
            return Ok(DecodeProgress {
                consumed: source,
                produced: output.len() - history,
                stop: DecodeStop::OutputFull,
            });
        }
        if literal <= 16 && source + 16 <= input.len() && dest + 16 <= output.len() {
            let mut tmp = [0u8; 16];
            tmp.copy_from_slice(&input[source..source + 16]);
            output[dest..dest + 16].copy_from_slice(&tmp);
        } else if literal > 0 {
            output[dest..dest + literal].copy_from_slice(&input[source..source + literal]);
        }
        source += literal;
        dest += literal;
        if source == input.len() {
            return Ok(DecodeProgress {
                consumed: source,
                produced: dest - history,
                stop: DecodeStop::InputEnd,
            });
        }
        if input.len() - source < 2 {
            return Err(error(DecodeErrorKind::TruncatedDistance));
        }
        let distance = usize::from(u16::from_le_bytes([input[source], input[source + 1]]));
        source += 2;
        if distance == 0 || distance > dest {
            return Err(error(DecodeErrorKind::InvalidDistance));
        }
        if matched == 19 {
            matched = length(input, &mut source, matched).map_err(error)?;
        }
        let copied = matched.min(output.len() - dest);
        // Forward byte semantics for overlapping/repeated matches:
        // inline fixed-width wild copies for common short non-overlapping matches,
        // vectorized copy_within / fill / exponential doubling for longer or overlapping ones.
        if copied <= 16 && distance >= 16 && dest + 16 <= output.len() {
            let mut tmp = [0u8; 16];
            tmp.copy_from_slice(&output[dest - distance..dest - distance + 16]);
            output[dest..dest + 16].copy_from_slice(&tmp);
        } else if copied <= 8 && distance >= 8 && dest + 8 <= output.len() {
            let mut tmp = [0u8; 8];
            tmp.copy_from_slice(&output[dest - distance..dest - distance + 8]);
            output[dest..dest + 8].copy_from_slice(&tmp);
        } else if distance >= copied {
            output.copy_within(dest - distance..dest - distance + copied, dest);
        } else if distance == 1 {
            let byte = output[dest - 1];
            output[dest..dest + copied].fill(byte);
        } else {
            let mut done = distance;
            output.copy_within(dest - distance..dest, dest);
            while done < copied {
                let chunk = done.min(copied - done);
                output.copy_within(dest..dest + chunk, dest + done);
                done += chunk;
            }
        }
        dest += copied;
        if copied < matched {
            return Ok(DecodeProgress {
                consumed: source,
                produced: dest - history,
                stop: DecodeStop::OutputFull,
            });
        }
    }
    Ok(DecodeProgress {
        consumed: source,
        produced: dest - history,
        stop: DecodeStop::InputEnd,
    })
}

#[cold]
#[inline(never)]
fn length(input: &[u8], position: &mut usize, mut total: usize) -> Result<usize, DecodeErrorKind> {
    loop {
        let &next = input
            .get(*position)
            .ok_or(DecodeErrorKind::TruncatedLength)?;
        *position += 1;
        total = total
            .checked_add(usize::from(next))
            .ok_or(DecodeErrorKind::LengthOverflow)?;
        // Upstream lengths are u32. Reject rather than silently wrap them.
        if total > u32::MAX as usize {
            return Err(DecodeErrorKind::LengthOverflow);
        }
        if next != 255 {
            return Ok(total);
        }
    }
}
