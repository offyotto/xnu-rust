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
        // The fast path stops at the start of any instruction it cannot finish,
        // so the checked code below alone decides errors and final progress.
        let (left, written) = decode_fast(&input[source..], output, dest);
        (source, dest) = (input.len() - left, written);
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

/// Input a fast step may look at: token, 14 literals, distance, one extension.
const FAST_INPUT: usize = 32;
/// Output a fast step may scribble on beyond the bytes it reports.
const FAST_OUTPUT: usize = 48;
/// Output a match without extension bytes may touch. A constant here lets the
/// compiler prove every short copy in bounds.
const SHORT_COPY: usize = 32;

#[inline(always)]
fn load<const N: usize>(bytes: &[u8], position: usize) -> Option<[u8; N]> {
    bytes.get(position..position + N)?.first_chunk().copied()
}

#[inline(always)]
fn store<const N: usize>(bytes: &mut [u8], position: usize, value: [u8; N]) -> Option<()> {
    bytes
        .get_mut(position..position + N)?
        .copy_from_slice(&value);
    Some(())
}

/// Decode whole instructions while both buffers have room for fixed-width copies.
///
/// Returns the input length left and the output cursor, both at the last
/// instruction boundary. Bytes after the output cursor may already hold part of
/// the next instruction, which the caller redoes.
///
/// Kept out of line so the shrinking slice stays a plain pointer. Merged into
/// the caller it becomes base plus index, which adds a step to the chain that
/// links each token to the next one and limits the speed of the whole loop.
#[inline(never)]
fn decode_fast(mut rest: &[u8], output: &mut [u8], mut dest: usize) -> (usize, usize) {
    while let Some((used, next_dest)) = fast_step(rest, output, dest) {
        let Some(next) = rest.get(used..) else { break };
        (rest, dest) = (next, next_dest);
    }
    (rest.len(), dest)
}

/// Each slice below is cut to a length the compiler can relate to the offsets
/// used inside it, which removes all but a few bounds checks per instruction.
#[inline(always)]
fn fast_step(rest: &[u8], output: &mut [u8], dest: usize) -> Option<(usize, usize)> {
    let head = rest.first_chunk::<FAST_INPUT>()?;
    let space = output.get_mut(dest..)?;
    let short_match = usize::from(head[0] & 15);
    let mut literal = usize::from(head[0] >> 4);
    let (mut used, tail);
    if literal < 15 {
        *space.first_chunk_mut::<16>()? = *head[1..].first_chunk::<16>()?;
        used = 3 + literal;
        tail = *head[1 + literal..].first_chunk::<4>()?;
    } else {
        // Runs with a second length byte are rare enough for the checked path.
        if head[1] == 255 {
            return None;
        }
        literal += usize::from(head[1]);
        // Runs up to 64 bytes share one unconditional copy: their exact length
        // is close to random, so a loop would mispredict its exit on most.
        let from = &rest[2..];
        *space.first_chunk_mut::<64>()? = *from.first_chunk::<64>()?;
        if literal > 64 {
            let more = (literal - 64).next_multiple_of(32);
            let from = from[64..].get(..more)?.as_chunks::<32>().0;
            let to = space[64..].get_mut(..more)?.as_chunks_mut::<32>().0;
            for (to, from) in to.iter_mut().zip(from) {
                *to = *from;
            }
        }
        used = 4 + literal;
        tail = load::<4>(rest, 2 + literal)?;
    }
    let at = dest + literal;
    let tail = u32::from_le_bytes(tail);
    let distance = usize::from(tail as u16);
    let extension = usize::from((tail >> 16) as u8);
    // One comparison rejects both a zero distance and one before the history.
    if distance.wrapping_sub(1) >= at {
        return None;
    }
    let mut matched = short_match + 4;
    if short_match == 15 {
        if extension == 255 {
            return None;
        }
        used += 1;
        matched += extension;
    }
    let history = output.get_mut(at - distance..)?;
    if history.len() < distance + matched + FAST_OUTPUT {
        return None;
    }
    let window = history.get_mut(..distance + SHORT_COPY)?;
    // Largest distance multiple below 33. It is an equally valid distance once
    // that many bytes exist, and lets every later copy move 16 bytes at a time.
    const FAR: [u8; 16] = [
        0, 32, 32, 30, 32, 30, 30, 28, 32, 27, 30, 22, 24, 26, 28, 30,
    ];
    if distance >= 8 {
        // Three words cover every match without extension bytes, so the usual
        // case needs no branch on the length or on distances of 8 to 15.
        for offset in [0, 8, 16] {
            store(window, distance + offset, load::<8>(window, offset)?)?;
        }
        if matched > 24 {
            store(history, distance + 24, load::<8>(history, 24)?)?;
            let far = if distance >= 16 {
                distance
            } else {
                usize::from(FAR[distance & 15])
            };
            repeat(history, distance + 32, distance + matched, far)?;
        }
    } else {
        // Multiplying by a repeated one spreads the first `distance` bytes over
        // a word without reading back bytes that were only just written.
        const SPREAD: [u64; 8] = [
            0,
            0x0101_0101_0101_0101,
            0x0001_0001_0001_0001,
            0x0001_0000_0100_0001,
            0x0000_0001_0000_0001,
            0x0000_0100_0000_0001,
            0x0001_0000_0000_0001,
            0x0100_0000_0000_0001,
        ];
        // Largest multiple of the distance that fits in one word.
        const STEP: [u8; 8] = [0, 8, 8, 6, 8, 5, 6, 7];
        let first = u64::from_le_bytes(load(window, 0)?);
        let kept = first & (u64::MAX >> (64 - 8 * distance));
        let word = kept.wrapping_mul(SPREAD[distance & 7]).to_le_bytes();
        let step = usize::from(STEP[distance & 7]).min(8);
        for index in 0..4 {
            store(window, distance + index * step, word)?;
        }
        if matched > 20 {
            for index in 4..7 {
                store(history, distance + index * step, word)?;
            }
            let far = usize::from(FAR[distance & 7]);
            repeat(history, distance + 32, distance + matched, far)?;
        }
    }
    Some((used, at + matched))
}

/// Continue a match from `to` until `end`: at least 32 bytes, in steps of 32.
#[inline(always)]
fn repeat(output: &mut [u8], mut to: usize, end: usize, distance: usize) -> Option<()> {
    loop {
        store(output, to, load::<16>(output, to - distance)?)?;
        store(output, to + 16, load::<16>(output, to + 16 - distance)?)?;
        to += 32;
        if to >= end {
            return Some(());
        }
    }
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
