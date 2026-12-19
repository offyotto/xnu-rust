// Copyright (c) 2010-2023 Apple Inc. All rights reserved. See ../NOTICE.
#![no_std]
#![forbid(unsafe_code)]
//! XNU VM compressor dispatch with owned state and actual Rust codec backends.
//!
//! No allocator, kernel globals, locks, clocks or boot-argument parser are
//! assumed. Mutable borrows serialize state. This does not replace the pager
//! or the separate default-codec path in `vm_compressor.c`.
mod dispatch;
mod policy;
mod stats;
pub use dispatch::{
    Backend, Compressed, CompressionFailure, CompressionOutcome, DecompressError, DispatchError,
    Scratch,
};
pub use policy::{BootOptions, Codec, InitError, Mode, Selection, SelectorState, Tunables};
pub use stats::Statistics;
pub use xnu_wkdm::Profile;

/// State formerly stored in vmctune, vmcstate, compressor_stats and the codec
/// global. Callers choose where to allocate and synchronize one or more owners.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Compressor {
    pub tunables: Tunables,
    pub state: SelectorState,
    pub statistics: Statistics,
    profile: Profile,
    mode: Mode,
    collect_statistics: bool,
}
impl Compressor {
    /// Explicit mode, matching already-configured kernel globals. Use
    /// `initialize` to apply the upstream architecture/boot-option policy.
    pub fn new(profile: Profile, mode: Mode, collect_statistics: bool) -> Self {
        Self {
            tunables: Tunables::default(),
            state: SelectorState::default(),
            statistics: Statistics::default(),
            profile,
            mode,
            collect_statistics,
        }
    }
    pub const fn profile(&self) -> Profile {
        self.profile
    }
    pub const fn mode(&self) -> Mode {
        self.mode
    }
    pub fn set_mode(&mut self, mode: Mode) {
        self.mode = mode;
    }
    pub const fn collects_statistics(&self) -> bool {
        self.collect_statistics
    }
    pub const fn page_bytes(&self) -> usize {
        self.profile.page_bytes()
    }
    /// C_SLOT_NO_POPCOUNT: LP64 ARM64 reserves 14 size bits even for 4K pages.
    pub const fn no_population_count(&self) -> u32 {
        match self.profile {
            Profile::X86_64_4K => 0xffff,
            Profile::Arm64_4K | Profile::Arm64_16K => 0x3ffff,
        }
    }
    /// Original union scratch size, not the safe Rust scratch layout.
    pub const fn legacy_encode_scratch_bytes(&self) -> usize {
        if matches!(self.mode, Mode::Default) || self.page_bytes() > xnu_lz4::ENCODE_SCRATCH_SIZE {
            self.page_bytes()
        } else {
            xnu_lz4::ENCODE_SCRATCH_SIZE
        }
    }
    pub const fn legacy_decode_scratch_bytes(&self) -> usize {
        self.legacy_encode_scratch_bytes()
    }
    /// Rust encoding uses one page of temporary bytes plus a separately borrowed
    /// LZ4 table. It does not reinterpret an aliased union or allocate implicitly.
    pub const fn encode_scratch_bytes(&self) -> usize {
        self.page_bytes() + xnu_lz4::ENCODE_SCRATCH_SIZE
    }
    /// Decoding only needs one page of temporary byte storage for the LZ4 path.
    pub const fn decode_scratch_bytes(&self) -> usize {
        self.page_bytes()
    }
}
