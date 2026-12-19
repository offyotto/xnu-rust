#![cfg(feature = "c-oracle")]
use xnu_net_buffer as _;
unsafe extern "C" {
    fn net_test_chain(seed: u64, rounds: u32) -> i32;
    fn net_test_cat(seed: u64, rounds: u32) -> i32;
    fn net_test_sockbuf(seed: u64, rounds: u32) -> i32;
    fn net_test_drop(seed: u64, rounds: u32) -> i32;
    fn net_test_panics() -> i32;
    fn net_test_append(seed: u64, rounds: u32) -> i32;
    fn net_test_pullup(seed: u64, rounds: u32, copyup: i32) -> i32;
}
#[test]
fn chain_copy_trim_lengths_locations_and_aliases() {
    assert_eq!(
        unsafe { net_test_chain(0xd573e371, 30_000) },
        0,
        "C harness failing line"
    );
}
#[test]
fn coalescing_free_order_and_exact_capacity() {
    assert_eq!(
        unsafe { net_test_cat(0xbec143777b, 30_000) },
        0,
        "C harness failing line"
    );
}
#[test]
fn limits_space_and_protocol_accounting() {
    assert_eq!(
        unsafe { net_test_sockbuf(0x164abc38717, 100_000) },
        0,
        "C harness failing line"
    );
}
#[test]
fn actual_record_drop_entry_and_accounting_lifecycle() {
    assert_eq!(
        unsafe { net_test_drop(0x6c97e37a19, 20_000) },
        0,
        "C harness failing line"
    );
}
#[test]
fn native_fatal_argument_checks() {
    assert_eq!(unsafe { net_test_panics() }, 0, "C harness failing line");
}

#[test]
fn native_allocation_partial_append_and_readonly_storage() {
    assert_eq!(
        unsafe { net_test_append(0xa8531e689c, 30_000) },
        0,
        "C harness failing line"
    );
}

#[test]
fn pullup_copyup_header_ownership_and_failure_cleanup() {
    for mode in 0..=1 {
        assert_eq!(
            unsafe { net_test_pullup(0xc1539d781a, 30_000, mode) },
            0,
            "C harness failing line"
        );
    }
}
