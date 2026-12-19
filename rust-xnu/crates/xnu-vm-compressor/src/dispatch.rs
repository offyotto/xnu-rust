// Copyright (c) 2010-2023 Apple Inc. All rights reserved. See ../NOTICE.
use crate::{Codec, Compressor, Mode, Profile, Selection};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CompressionOutcome {
    Incompressible,
    Uniform(u32),
    Encoded(u32),
}
impl CompressionOutcome {
    pub const fn upstream_size(self) -> i32 {
        match self {
            Self::Incompressible => -1,
            Self::Uniform(_) => 0,
            Self::Encoded(n) => n as i32,
        }
    }
}
/// Platform or test codec implementations. The dispatcher invokes methods in
/// exactly the order selected by upstream; callbacks own their buffers/scratch.
/// Encoded sizes must be positive and at most i32::MAX. LZ4 returns 0 on failure.
/// The software implementation below uses the existing checked Rust codecs.
pub trait Backend {
    fn compress_wkdm(&mut self) -> CompressionOutcome;
    fn compress_lz4(&mut self) -> u32;
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Compressed {
    pub codec: Codec,
    pub outcome: CompressionOutcome,
    pub population_count: u32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DispatchError {
    WrongPageLength,
    ScratchTooSmall,
    InvalidBudget,
    OutputTooSmall,
    DefaultCodecIsSeparate,
    Incompressible,
    InvalidBackendSize,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct CompressionFailure {
    pub error: DispatchError,
    pub codec: Option<Codec>,
    pub population_count: u32,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DecompressError {
    WrongPageLength,
    ScratchTooSmall,
    InputTooLarge,
    InvalidWkdmHeader,
    Wkdm(xnu_wkdm::DecodeError),
    Lz4(xnu_lz4::DecodeError),
    WrongDecodedSize(usize),
}

/// Encoding scratch is owned by the caller. Temporary needs one complete page;
/// the table is separate, not an overlapping C union. WKdm working bytes are
/// reused as the little-endian LZ4 source staging buffer after its attempt.
pub struct Scratch<'a> {
    pub temporary: &'a mut [u8],
    pub lz4: &'a mut xnu_lz4::HashTable,
}

impl Compressor {
    fn failure(&self, error: DispatchError, codec: Option<Codec>) -> CompressionFailure {
        CompressionFailure {
            error,
            codec,
            population_count: self.no_population_count(),
        }
    }

    /// Execute the original dispatcher, using a platform backend. The Default
    /// codec path belongs to vm_compressor.c and is explicitly rejected here.
    /// A failed LZ4 attempt does NOT fall back to a previous successful WKdm
    /// stream; preserving this detail is essential for selector parity.
    pub fn compress_using(
        &mut self,
        backend: &mut impl Backend,
    ) -> Result<Compressed, CompressionFailure> {
        let mode = self.mode();
        if mode == Mode::Default {
            return Err(self.failure(DispatchError::DefaultCodecIsSeparate, None));
        }
        let choice = if mode == Mode::Hybrid {
            self.preselect()
        } else if mode == Mode::Lz4 {
            Selection::Lz4
        } else {
            Selection::Wkdm
        };
        let do_wk = choice != Selection::Lz4;
        let mut outcome = CompressionOutcome::Incompressible;
        if do_wk {
            if self.collects_statistics() {
                self.statistics.wk_compressions = self.statistics.wk_compressions.wrapping_add(1);
            }
            outcome = backend.compress_wkdm();
            if self.collects_statistics() && self.profile() == Profile::Arm64_16K {
                self.statistics.wks_compressions = self.statistics.wks_compressions.wrapping_add(1);
            }
            if matches!(
                outcome,
                CompressionOutcome::Encoded(0)
                    | CompressionOutcome::Encoded(0x8000_0000..=u32::MAX)
            ) {
                return Err(self.failure(DispatchError::InvalidBackendSize, Some(Codec::Wkdm)));
            }
            if self.collects_statistics() {
                let bytes = match outcome {
                    CompressionOutcome::Incompressible => {
                        self.statistics.wk_compression_failures =
                            self.statistics.wk_compression_failures.wrapping_add(1);
                        self.page_bytes() as u64
                    }
                    CompressionOutcome::Uniform(_) => {
                        self.statistics.wk_sv_compressions =
                            self.statistics.wk_sv_compressions.wrapping_add(1);
                        4
                    }
                    CompressionOutcome::Encoded(n) => u64::from(n),
                };
                self.statistics.wk_compressed_bytes_total = self
                    .statistics
                    .wk_compressed_bytes_total
                    .wrapping_add(bytes);
            }
        }
        let do_lz4 = if choice == Selection::Lz4 {
            true
        } else if mode == Mode::Hybrid {
            choice != Selection::SkipLz4
                && (outcome == CompressionOutcome::Incompressible
                    || outcome.upstream_size() >= self.tunables.lz4_threshold)
        } else {
            false
        };
        if !do_lz4 {
            if mode == Mode::Hybrid && self.collects_statistics() {
                self.statistics.wk_compressions_exclusive =
                    self.statistics.wk_compressions_exclusive.wrapping_add(1);
                let bytes = if outcome == CompressionOutcome::Incompressible {
                    self.page_bytes() as u64
                } else {
                    outcome.upstream_size() as u64
                };
                self.statistics.wk_compressed_bytes_exclusive = self
                    .statistics
                    .wk_compressed_bytes_exclusive
                    .wrapping_add(bytes);
            }
            if outcome == CompressionOutcome::Incompressible {
                return Err(self.failure(DispatchError::Incompressible, Some(Codec::Wkdm)));
            }
            return Ok(Compressed {
                codec: Codec::Wkdm,
                outcome,
                population_count: self.no_population_count(),
            });
        }
        let wk_bytes = if outcome == CompressionOutcome::Incompressible {
            self.page_bytes() as u32
        } else {
            outcome.upstream_size() as u32
        };
        let bytes = backend.compress_lz4();
        if !self.selector_update(bytes, do_wk, wk_bytes) {
            return Err(self.failure(DispatchError::InvalidBackendSize, Some(Codec::Lz4)));
        }
        if bytes == 0 {
            return Err(self.failure(DispatchError::Incompressible, Some(Codec::Lz4)));
        }
        Ok(Compressed {
            codec: Codec::Lz4,
            outcome: CompressionOutcome::Encoded(bytes),
            population_count: self.no_population_count(),
        })
    }

    /// Actual software page compression, composing xnu-wkdm and xnu-lz4.
    /// Budget is the logical destination capacity. Rejects precondition errors
    /// before any state/output changes. Original incomp_copy remains unchanged
    /// on these CPU paths; no such ownership flag is fabricated in this API.
    pub fn compress(
        &mut self,
        input: &[u32],
        output: &mut [u8],
        scratch: &mut Scratch<'_>,
        budget: u32,
    ) -> Result<Compressed, CompressionFailure> {
        if input.len() != self.profile().words() {
            return Err(self.failure(DispatchError::WrongPageLength, None));
        }
        if scratch.temporary.len() < self.page_bytes() {
            return Err(self.failure(DispatchError::ScratchTooSmall, None));
        }
        if budget > i32::MAX as u32 {
            return Err(self.failure(DispatchError::InvalidBudget, None));
        }
        if output.len() < budget as usize {
            return Err(self.failure(DispatchError::OutputTooSmall, None));
        }
        let mut backend = Software {
            input,
            output: &mut output[..budget as usize],
            scratch,
            profile: self.profile(),
            budget,
        };
        self.compress_using(&mut backend)
    }

    /// Decode one stored page. Valid streams use the original codec-specific
    /// behavior and counters. Unlike the original assert/panic/void paths,
    /// checked errors are returned, and LZ4 failures leave destination unchanged.
    pub fn decompress(
        &mut self,
        codec: Codec,
        source: &[u8],
        output: &mut [u32],
        temporary: &mut [u8],
    ) -> Result<u32, DecompressError> {
        if output.len() != self.profile().words() {
            return Err(DecompressError::WrongPageLength);
        }
        if source.len() > u32::MAX as usize {
            return Err(DecompressError::InputTooLarge);
        }
        match codec {
            Codec::Lz4 => {
                if temporary.len() < self.page_bytes() {
                    return Err(DecompressError::ScratchTooSmall);
                }
                let result = xnu_lz4::decode(source, &mut temporary[..self.page_bytes()]);
                if self.collects_statistics() {
                    self.statistics.lz4_decompressions =
                        self.statistics.lz4_decompressions.wrapping_add(1);
                    self.statistics.lz4_decompressed_bytes = self
                        .statistics
                        .lz4_decompressed_bytes
                        .wrapping_add(source.len() as u64);
                }
                let p = result.map_err(DecompressError::Lz4)?;
                if p.produced != self.page_bytes() {
                    return Err(DecompressError::WrongDecodedSize(p.produced));
                }
                for (word, bytes) in output.iter_mut().zip(temporary.chunks_exact(4)) {
                    *word = u32::from_le_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]);
                }
            }
            Codec::Wkdm => {
                if self.collects_statistics() && source.len() >= 12 {
                    let a = u32::from_le_bytes([source[0], source[1], source[2], source[3]]);
                    let b = u32::from_le_bytes([source[4], source[5], source[6], source[7]]);
                    let c = u32::from_le_bytes([source[8], source[9], source[10], source[11]]);
                    if a != xnu_wkdm::SPARSE_MAGIC && (a | b | c) & 0xffff_0000 != 0 {
                        return Err(DecompressError::InvalidWkdmHeader);
                    }
                }
                let result = xnu_wkdm::decompress(source, output, self.profile());
                if self.collects_statistics() {
                    if self.profile() == Profile::Arm64_16K {
                        self.statistics.wks_decompressions =
                            self.statistics.wks_decompressions.wrapping_add(1);
                    }
                    self.statistics.wk_decompressions =
                        self.statistics.wk_decompressions.wrapping_add(1);
                    self.statistics.wk_decompressed_bytes = self
                        .statistics
                        .wk_decompressed_bytes
                        .wrapping_add(source.len() as u64);
                }
                result.map_err(DecompressError::Wkdm)?;
            }
        }
        Ok(self.no_population_count())
    }
}

struct Software<'a, 'b> {
    input: &'a [u32],
    output: &'a mut [u8],
    scratch: &'a mut Scratch<'b>,
    profile: Profile,
    budget: u32,
}
impl Backend for Software<'_, '_> {
    fn compress_wkdm(&mut self) -> CompressionOutcome {
        match xnu_wkdm::compress(
            self.input,
            self.output,
            self.scratch.temporary,
            self.budget,
            self.profile,
        ) {
            Ok(xnu_wkdm::Compression::Uniform(value)) => CompressionOutcome::Uniform(value),
            Ok(xnu_wkdm::Compression::Encoded { bytes, .. }) => {
                CompressionOutcome::Encoded(bytes as u32)
            }
            Err(_) => CompressionOutcome::Incompressible,
        }
    }
    fn compress_lz4(&mut self) -> u32 {
        let page = &mut self.scratch.temporary[..self.profile.page_bytes()];
        for (word, bytes) in self.input.iter().zip(page.chunks_exact_mut(4)) {
            bytes.copy_from_slice(&word.to_le_bytes());
        }
        xnu_lz4::encode(page, self.output, self.scratch.lz4).map_or(0, |n| n as u32)
    }
}
