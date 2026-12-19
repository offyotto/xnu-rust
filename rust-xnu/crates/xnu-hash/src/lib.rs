// Copyright (c) 2018 Apple Inc. All rights reserved.
// Derived from libkern/os/hash.h, distributed under APSL-2.0. See LICENSES.

//! Functional ports of XNU's non-cryptographic table hash helpers.
//!
//! These are **not cryptographic hashes**. In particular the integer and
//! kernel-pointer helpers retain upstream's restriction to trusted internal
//! values. They must not be used for authentication, password storage, or
//! hostile-input hash tables. This crate provides implementation parity, not
//! any claim or assessment of cryptographic strength.

#![no_std]
#![forbid(unsafe_code)]
#![warn(missing_docs)]

/// Update Jenkins's one-at-a-time hash without finalizing it.
pub const fn os_hash_jenkins_update(data: &[u8], mut hash: u32) -> u32 {
    let mut i = 0;
    while i < data.len() {
        hash = hash.wrapping_add(data[i] as u32);
        hash = hash.wrapping_add(hash << 10);
        hash ^= hash >> 6;
        i += 1;
    }
    hash
}

/// Finalize the Jenkins hash state once, after all updates.
pub const fn os_hash_jenkins_finish(mut hash: u32) -> u32 {
    hash = hash.wrapping_add(hash << 3);
    hash ^= hash >> 11;
    hash.wrapping_add(hash << 15)
}

/// Hash bytes with an explicit seed, corresponding to the three-argument C overload.
pub const fn os_hash_jenkins(data: &[u8], seed: u32) -> u32 {
    os_hash_jenkins_finish(os_hash_jenkins_update(data, seed))
}

/// Hash bytes with seed zero, corresponding to the two-argument C overload.
pub const fn os_hash_jenkins_unseeded(data: &[u8]) -> u32 {
    os_hash_jenkins(data, 0)
}

/// Hash an internal kernel address using the native pointer width.
///
/// `address` is an integer token, never dereferenced. Shifts and multiplication
/// have explicit wrapping semantics. This corresponds to the target's
/// two's-complement C calculation; native-width behavior differs on ILP32/LP64.
/// Pointer authentication, stripping and object lifetime are the caller's job.
pub const fn os_hash_kernel_pointer(address: usize) -> u32 {
    let key = (address << 16) >> 20;
    let key = key.wrapping_mul(0x5052_acdb) as u32;
    key ^ key.swap_bytes()
}

/// Hash a trusted internal 64-bit integer, retaining the original truncated result.
pub const fn os_hash_uint64(mut value: u64) -> u32 {
    value ^= value >> 31;
    value = value.wrapping_mul(0x7fb5_d329_728e_a185);
    value ^= value >> 27;
    value = value.wrapping_mul(0x81da_def4_bc2d_d44d);
    value ^= value >> 33;
    value as u32
}
