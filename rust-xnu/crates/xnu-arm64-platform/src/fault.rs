// Portions derived from Apple XNU; see ../NOTICE and root APPLE_LICENSE.
//! Exact `sleh.c` fault classification, including the T6020 parity erratum.

pub const VM: u32 = 1;
pub const TRANSLATION: u32 = 2;
pub const PERMISSION: u32 = 4;
pub const ALIGNMENT: u32 = 8;
pub const PARITY: u32 = 16;
pub const SYNC_EXTERNAL: u32 = 32;
pub const TABLE_WALK: u32 = 64;

/// The input is a full C `fault_status_t`, not an ISS. Unknown values are not
/// truncated to six bits and do not become valid fault codes.
pub const fn classify(status: u32, t6020: bool) -> u32 {
    let mut flags = 0;
    if matches!(status, 0x04..=0x07 | 0x09..=0x0b | 0x0d..=0x0f) {
        flags |= VM;
    }
    if matches!(status, 0x04..=0x07) {
        flags |= TRANSLATION;
    }
    if matches!(status, 0x0d..=0x0f) {
        flags |= PERMISSION;
    }
    if status == 0x21 {
        flags |= ALIGNMENT;
    }
    if !t6020 && matches!(status, 0x18 | 0x19 | 0x1d..=0x1f) {
        flags |= PARITY;
    }
    if status == 0x10 || (t6020 && status == 0x18) {
        flags |= SYNC_EXTERNAL;
    }
    if matches!(status, 0x15..=0x17) || (t6020 && matches!(status, 0x1d..=0x1f)) {
        flags |= TABLE_WALK;
    }
    flags
}

/// Public Mach protection bits; retain the original READ bit on write/execute.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Abort {
    pub status: u32,
    pub protection: u32,
}

/// Only decode access requirements. Counters, state validation and handlers are
/// deliberately not bypassed. Cache maintenance faults become reads *except*
/// for permission faults, just as in the original instruction/data inspectors.
pub const fn inspect(iss: u32, instruction: bool) -> Abort {
    let status = iss & 0x3f;
    let protection = if instruction {
        1 | 4
    } else if iss & (1 << 6) != 0
        && (iss & (1 << 8) == 0 || classify(status, false) & PERMISSION != 0)
    {
        1 | 2
    } else {
        1
    };
    Abort { status, protection }
}
