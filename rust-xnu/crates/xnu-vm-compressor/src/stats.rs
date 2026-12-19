// Copyright (c) 2000-2016 Apple Inc. All rights reserved. See ../NOTICE.
/// Original compressor_stats_t field order. Timers/hardware-only fields remain
/// zero unless a platform backend records them explicitly; no clock is invented.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Statistics {
    pub lz4_compressions: u64,
    pub lz4_compression_failures: u64,
    pub lz4_compressed_bytes: u64,
    pub lz4_wk_compression_delta: u64,
    pub lz4_wk_compression_negative_delta: u64,
    pub lz4_post_wk_compressions: u64,
    pub wk_compressions: u64,
    pub wk_cabstime: u64,
    pub wk_sv_compressions: u64,
    pub wk_mzv_compressions: u64,
    pub wk_compression_failures: u64,
    pub wk_compressed_bytes_total: u64,
    pub wk_compressions_exclusive: u64,
    pub wk_compressed_bytes_exclusive: u64,
    pub wkh_compressions: u64,
    pub wkh_cabstime: u64,
    pub wks_compressions: u64,
    pub wks_cabstime: u64,
    pub wks_compressed_bytes: u64,
    pub wks_compression_failures: u64,
    pub wks_sv_compressions: u64,
    pub lz4_decompressions: u64,
    pub lz4_decompressed_bytes: u64,
    pub uc_decompressions: u64,
    pub wk_decompressions: u64,
    pub wk_dabstime: u64,
    pub wkh_decompressions: u64,
    pub wkh_dabstime: u64,
    pub wks_decompressions: u64,
    pub wks_dabstime: u64,
    pub wk_decompressed_bytes: u64,
    pub wk_sv_decompressions: u64,
}
