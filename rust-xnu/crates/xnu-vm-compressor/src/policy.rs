// Copyright (c) 2010-2023 Apple Inc. All rights reserved. See ../NOTICE.
use crate::{Compressor, Profile};

#[repr(u16)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Codec {
    Wkdm = 0,
    Lz4 = 1,
}
impl Codec {
    pub const fn from_raw(value: u16) -> Option<Self> {
        match value {
            0 => Some(Self::Wkdm),
            1 => Some(Self::Lz4),
            _ => None,
        }
    }
}
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Mode {
    Wkdm = 0,
    Lz4 = 1,
    Hybrid = 2,
    Default = 3,
}
impl Mode {
    pub const fn from_raw(value: u32) -> Option<Self> {
        match value {
            0 => Some(Self::Wkdm),
            1 => Some(Self::Lz4),
            2 => Some(Self::Hybrid),
            3 => Some(Self::Default),
            _ => None,
        }
    }
}
#[repr(u32)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Selection {
    Lz4 = 0,
    SkipLz4 = 1,
    Wkdm = 2,
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Tunables {
    pub lz4_selection_max: u32,
    pub wkdm_reeval_threshold: i32,
    pub lz4_threshold: i32,
    pub lz4_max_failure_skips: u32,
    pub lz4_max_failure_run_length: u32,
    pub lz4_max_preselects: u32,
    pub lz4_run_preselection_threshold: u32,
    pub lz4_run_continue_bytes: u32,
    pub lz4_profitable_bytes: u32,
}
impl Default for Tunables {
    fn default() -> Self {
        Self {
            lz4_selection_max: 0,
            wkdm_reeval_threshold: 1536,
            lz4_threshold: 2048,
            lz4_max_failure_skips: 0,
            lz4_max_failure_run_length: u32::MAX,
            lz4_max_preselects: 0,
            lz4_run_preselection_threshold: u32::MAX,
            lz4_run_continue_bytes: 0,
            lz4_profitable_bytes: 0,
        }
    }
}
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct SelectorState {
    pub lz4_selection_run: u16,
    pub lz4_run_length: u16,
    pub lz4_preselects: u16,
    pub lz4_total_preselects: u32,
    pub lz4_failure_skips: u16,
    pub lz4_total_failure_skips: u32,
    pub lz4_failure_run_length: u16,
    pub lz4_total_unprofitables: u16,
    pub lz4_total_negatives: u32,
    pub lz4_total_failures: u32,
}
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct BootOptions {
    /// Parsed value of vm_compressor_codec. Parsing storage is a platform task.
    pub requested_mode: Option<u32>,
    /// Presence of -vm_compressor_wk. Has priority over force_hybrid.
    pub force_default_wk: bool,
    /// Presence of -vm_compressor_hybrid.
    pub force_hybrid: bool,
}
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InitError {
    InvalidMode(u32),
}

impl Compressor {
    /// Preserve the source's architecture policy: ARM defaults to Hybrid and
    /// writes the selected mode; x86 validates requests but does not assign its
    /// global mode. -vm_compressor_wk means Default, not explicit Wkdm.
    pub fn initialize(&mut self, options: BootOptions) -> Result<(), InitError> {
        let arm = !matches!(self.profile(), Profile::X86_64_4K);
        let mut selected = if arm { Mode::Hybrid } else { Mode::Default };
        if let Some(raw) = options.requested_mode {
            selected = Mode::from_raw(raw).ok_or(InitError::InvalidMode(raw))?;
        }
        if arm {
            if self.profile() == Profile::Arm64_16K {
                self.tunables.lz4_threshold = 12288;
            }
            if options.force_default_wk {
                selected = Mode::Default;
            } else if options.force_hybrid {
                selected = Mode::Hybrid;
            }
            self.set_mode(selected);
        }
        Ok(())
    }

    /// All original selector counter widths and wrapping behavior are retained.
    pub fn preselect(&mut self) -> Selection {
        let state = &mut self.state;
        let tune = &self.tunables;
        if u32::from(state.lz4_failure_skips) >= tune.lz4_max_failure_skips {
            state.lz4_failure_skips = 0;
            state.lz4_failure_run_length = 0;
        }
        if u32::from(state.lz4_failure_run_length) >= tune.lz4_max_failure_run_length {
            state.lz4_failure_skips = state.lz4_failure_skips.wrapping_add(1);
            state.lz4_total_failure_skips = state.lz4_total_failure_skips.wrapping_add(1);
            return Selection::SkipLz4;
        }
        if u32::from(state.lz4_preselects) >= tune.lz4_max_preselects {
            state.lz4_preselects = 0;
            return Selection::Wkdm;
        }
        if u32::from(state.lz4_run_length) >= tune.lz4_run_preselection_threshold {
            state.lz4_preselects = state.lz4_preselects.wrapping_add(1);
            state.lz4_total_preselects = state.lz4_total_preselects.wrapping_add(1);
            return Selection::Lz4;
        }
        Selection::Wkdm
    }

    /// Report a codec outcome with sizes in the upstream nonnegative i32 domain.
    /// The dispatcher supplies this automatically; platform backends may also use
    /// it. Returns false without mutation for out-of-domain sizes.
    pub fn selector_update(&mut self, lz4_bytes: u32, did_wkdm: bool, wkdm_bytes: u32) -> bool {
        if lz4_bytes > i32::MAX as u32 || wkdm_bytes > i32::MAX as u32 {
            return false;
        }
        let collecting = self.collects_statistics();
        let page_bytes = self.page_bytes() as u64;
        let (state, stats, tune) = (&mut self.state, &mut self.statistics, &self.tunables);
        if collecting {
            stats.lz4_compressions = stats.lz4_compressions.wrapping_add(1);
        }
        if lz4_bytes == 0 {
            if collecting {
                stats.lz4_compressed_bytes = stats.lz4_compressed_bytes.wrapping_add(page_bytes);
                stats.lz4_compression_failures = stats.lz4_compression_failures.wrapping_add(1);
                state.lz4_total_failures = state.lz4_total_failures.wrapping_add(1);
            }
            state.lz4_failure_run_length = state.lz4_failure_run_length.wrapping_add(1);
            state.lz4_run_length = 0;
        } else {
            state.lz4_failure_run_length = 0;
            if collecting {
                stats.lz4_compressed_bytes = stats
                    .lz4_compressed_bytes
                    .wrapping_add(u64::from(lz4_bytes));
            }
            if lz4_bytes as i32 <= tune.wkdm_reeval_threshold {
                state.lz4_run_length = 0;
            } else if !did_wkdm {
                state.lz4_run_length = state.lz4_run_length.wrapping_add(1);
            }
            if did_wkdm {
                if wkdm_bytes > lz4_bytes {
                    let delta = wkdm_bytes - lz4_bytes;
                    if collecting {
                        stats.lz4_wk_compression_delta = stats
                            .lz4_wk_compression_delta
                            .wrapping_add(u64::from(delta));
                    }
                    if delta >= tune.lz4_run_continue_bytes {
                        state.lz4_run_length = state.lz4_run_length.wrapping_add(1);
                    } else if delta <= tune.lz4_profitable_bytes {
                        state.lz4_failure_run_length = state.lz4_failure_run_length.wrapping_add(1);
                        if collecting {
                            state.lz4_total_unprofitables =
                                state.lz4_total_unprofitables.wrapping_add(1);
                        }
                        state.lz4_run_length = 0;
                    } else {
                        state.lz4_run_length = 0;
                    }
                } else {
                    if collecting {
                        stats.lz4_wk_compression_negative_delta = stats
                            .lz4_wk_compression_negative_delta
                            .wrapping_add(u64::from(lz4_bytes - wkdm_bytes));
                        state.lz4_total_negatives = state.lz4_total_negatives.wrapping_add(1);
                    }
                    state.lz4_failure_run_length = state.lz4_failure_run_length.wrapping_add(1);
                    state.lz4_run_length = 0;
                }
            }
        }
        true
    }
}
