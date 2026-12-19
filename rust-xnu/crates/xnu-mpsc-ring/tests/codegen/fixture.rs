//! Concrete cross-codegen check, not an installed kernel ABI.
#![no_std]
use xnu_mpsc_ring::Storage;

#[unsafe(no_mangle)]
pub extern "C" fn xnu_ring_codegen_roundtrip(seed: u8) -> u64 {
    let mut storage = Storage::<64, 2>::new();
    let ring = match storage.ring() {
        Ok(ring) => ring,
        Err(_) => return 1,
    };
    let mut first = match ring.producer(0) {
        Ok(writer) => writer,
        Err(_) => return 2,
    };
    let mut second = match ring.producer(1) {
        Ok(writer) => writer,
        Err(_) => return 3,
    };
    let mut reader = match ring.consumer() {
        Ok(reader) => reader,
        Err(_) => return 4,
    };
    let a = [seed; 8];
    let b = [seed.wrapping_add(1); 8];
    let pending = match first.begin_write(&a) {
        Ok(pending) => pending,
        Err(_) => return 5,
    };
    if second.write(&b).is_err() {
        return 6;
    }
    let blocked = reader.read();
    if blocked.remaining() != 0 {
        return 7;
    }
    blocked.cancel();
    pending.publish();
    let mut cursor = reader.read();
    let mut output = [0; 16];
    if !cursor.advance(&mut output) {
        return 8;
    }
    cursor.commit();
    let consumed = cursor.finish();
    (u64::from(consumed) << 32)
        | (u64::from(output[0]) << 16)
        | (u64::from(output[15]) << 8)
        | u64::from(ring.available())
}
