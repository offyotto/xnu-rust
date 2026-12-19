use xnu_hash::*;

#[test]
fn known_values_and_wrapping() {
    assert_eq!(os_hash_jenkins_unseeded(b""), 0);
    assert_eq!(os_hash_jenkins_unseeded(b"a"), 0xca2e_9442);
    assert_eq!(
        os_hash_jenkins_unseeded(b"The quick brown fox jumps over the lazy dog"),
        0x519e_91f5
    );
    assert_eq!(os_hash_jenkins_update(&[], u32::MAX), u32::MAX);
    assert_eq!(os_hash_uint64(0), 0);
    assert_eq!(os_hash_kernel_pointer(0), 0);
    // Pointer helper discards sub-16-byte offsets by design.
    for offset in 0..16 {
        assert_eq!(
            os_hash_kernel_pointer(0x1234_5670 + offset),
            os_hash_kernel_pointer(0x1234_5670)
        );
    }
}

#[test]
fn updates_are_chunk_independent() {
    let data: Vec<u8> = (0..=255).cycle().take(1025).collect();
    for seed in [0, 1, 0x1234_5678, u32::MAX] {
        for split in 0..=data.len() {
            let state = os_hash_jenkins_update(&data[..split], seed);
            let state = os_hash_jenkins_update(&data[split..], state);
            assert_eq!(os_hash_jenkins_finish(state), os_hash_jenkins(&data, seed));
        }
    }
}

#[test]
fn evaluated_at_compile_time() {
    const A: u32 = os_hash_jenkins(b"compile time", 15);
    const B: u32 = os_hash_uint64(u64::MAX);
    const C: u32 = os_hash_kernel_pointer(usize::MAX);
    assert_eq!(A, os_hash_jenkins(b"compile time", 15));
    assert_eq!(B, os_hash_uint64(u64::MAX));
    assert_eq!(C, os_hash_kernel_pointer(usize::MAX));
}
