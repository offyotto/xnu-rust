//! `timer.c` LP64 and `sched_stats_handle_runq_change` arithmetic.
//! Time and accumulation are modulo 2^64, including backwards timestamp input.
//! Stop does NOT update tstamp or mark a timer stopped; this preserves XNU's
//! caller-managed state. Repeated stop calls therefore add the same interval.

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Timer {
    pub tstamp: u64,
    pub all_bits: u64,
}
impl Timer {
    pub const fn new() -> Self {
        Self {
            tstamp: 0,
            all_bits: 0,
        }
    }
    pub fn start(&mut self, timestamp: u64) {
        self.tstamp = timestamp;
    }
    pub fn stop(&mut self, timestamp: u64) {
        self.all_bits = self
            .all_bits
            .wrapping_add(timestamp.wrapping_sub(self.tstamp));
    }
    pub fn update(&mut self, timestamp: u64) {
        self.stop(timestamp);
        self.start(timestamp);
    }
    pub const fn grab(&self) -> u64 {
        self.all_bits
    }
}

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct RunQueueStats {
    pub count_sum: u64,
    pub last_change_timestamp: u64,
}
impl RunQueueStats {
    /// Integrate the OLD queue length over the elapsed interval, exactly as C.
    /// Even negative old_count is cast to u64 by the original usual arithmetic
    /// conversions. Run-queue callers must separately guarantee count >= 0.
    pub fn change(&mut self, timestamp: u64, old_count: i32) {
        self.count_sum = self.count_sum.wrapping_add(
            timestamp
                .wrapping_sub(self.last_change_timestamp)
                .wrapping_mul(old_count as u64),
        );
        self.last_change_timestamp = timestamp;
    }
}
