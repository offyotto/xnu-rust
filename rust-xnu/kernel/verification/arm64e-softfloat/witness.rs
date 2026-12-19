// Integer-only compiler witness. Not an aggregate, native service or runnable test.
#![no_std]

unsafe extern "C" {
    fn xnu_arm64e_witness_native(value: u64) -> u64;
}

#[unsafe(no_mangle)]
pub extern "C" fn xnu_arm64e_witness_leaf(value: u64) -> u64 {
    value.wrapping_add(1)
}

#[unsafe(no_mangle)]
pub extern "C" fn xnu_arm64e_witness_nonleaf(value: u64) -> u64 {
    // SAFETY: this object is only disassembled. The external symbol is never
    // defined, linked or invoked. Adding after the call rules out a tail call.
    let result = unsafe { xnu_arm64e_witness_native(value) };
    result.wrapping_add(1)
}
