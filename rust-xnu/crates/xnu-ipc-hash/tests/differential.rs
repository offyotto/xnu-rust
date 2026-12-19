#![cfg(feature = "c-oracle")]
use core::mem::{align_of, offset_of, size_of};
use xnu_ipc_hash::*;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
struct RawEntry {
    object: usize,
    bits: u32,
    request: u32,
    distance: u32,
    index: u32,
}

impl From<Entry> for RawEntry {
    fn from(entry: Entry) -> Self {
        Self {
            object: entry.object(),
            bits: entry.bits(),
            request: entry.request(),
            distance: entry.bucket_distance(),
            index: entry.bucket_index(),
        }
    }
}

unsafe extern "C" {
    fn reference_insert(
        entries: *mut RawEntry,
        size: u32,
        count: u32,
        index: u32,
        local: i32,
    ) -> u32;
    fn reference_remove(
        entries: *mut RawEntry,
        size: u32,
        count: u32,
        index: u32,
        local: i32,
    ) -> u32;
    fn reference_lookup(
        entries: *mut RawEntry,
        size: u32,
        object: usize,
        name: *mut u32,
        index: *mut u32,
        local: i32,
    ) -> i32;
    fn reference_make_name(index: u32, bits: u32) -> u32;
    fn reference_name_index(name: u32) -> u32;
    fn reference_name_generation(name: u32) -> u32;
    fn reference_entry_generation(bits: u32) -> u32;
    fn reference_entry_size() -> usize;
    fn reference_entry_align() -> usize;
    fn reference_entry_offset(field: i32) -> usize;
}

struct Oracle {
    entries: Vec<RawEntry>,
    count: u32,
}
impl Oracle {
    fn new(entries: &[Entry]) -> Self {
        Self {
            entries: entries.iter().copied().map(Into::into).collect(),
            count: 0,
        }
    }
    fn insert(&mut self, index: u32, local: bool) {
        self.count = unsafe {
            reference_insert(
                self.entries.as_mut_ptr(),
                self.entries.len() as u32,
                self.count,
                index,
                local as i32,
            )
        };
    }
    fn remove(&mut self, index: u32, local: bool) {
        self.count = unsafe {
            reference_remove(
                self.entries.as_mut_ptr(),
                self.entries.len() as u32,
                self.count,
                index,
                local as i32,
            )
        };
    }
    fn lookup(&mut self, object: usize, local: bool) -> Option<Found> {
        let mut name = 0xaabb_ccdd;
        let mut index = 0x1122_3344;
        let found = unsafe {
            reference_lookup(
                self.entries.as_mut_ptr(),
                self.entries.len() as u32,
                object,
                &mut name,
                &mut index,
                local as i32,
            )
        };
        if found != 0 {
            Some(Found { index, name })
        } else {
            assert_eq!(name, 0xaabb_ccdd, "failed lookup must retain outputs");
            assert_eq!(index, 0x1122_3344);
            None
        }
    }
    fn compare(&self, rust: &ReverseTable<'_>) {
        assert_eq!(self.count as usize, rust.len());
        for (i, (&actual, expected)) in rust.entries().iter().zip(&self.entries).enumerate() {
            assert_eq!(RawEntry::from(actual), *expected, "entry {i}");
        }
    }
}

fn random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn host_shim_layout() {
    assert_eq!(size_of::<Entry>(), unsafe { reference_entry_size() });
    assert_eq!(align_of::<Entry>(), unsafe { reference_entry_align() });
    assert_eq!(size_of::<RawEntry>(), size_of::<Entry>());
    for (field, offset) in [
        offset_of!(RawEntry, object),
        offset_of!(RawEntry, bits),
        offset_of!(RawEntry, request),
        offset_of!(RawEntry, distance),
        offset_of!(RawEntry, index),
    ]
    .iter()
    .enumerate()
    {
        assert_eq!(*offset, unsafe { reference_entry_offset(field as i32) });
    }
}

#[test]
fn seeded_operation_trace_matches_entire_c_table() {
    let mut state = 0x78ab_c531_4ef0_689d;
    for size in [2, 3, 4, 7, 16, 31, 32, 97, 257] {
        let mut storage = vec![Entry::default(); size];
        storage[0] = Entry::new(0xfedc_0000, 0xabcd_1234, 9);
        let mut rust = ReverseTable::empty(&mut storage).unwrap();
        let mut c = Oracle::new(rust.entries());
        let mut active = vec![false; size];
        let mut generation = 0usize;
        for step in 0..25_000 {
            let index = (random(&mut state) as usize % (size - 1) + 1) as u32;
            let local = step & 1 == 0;
            let old_object = rust.entry(index).unwrap().object();
            if active[index as usize] {
                if random(&mut state) & 7 == 0 {
                    let bits = random(&mut state) as u32;
                    rust.set_metadata(index, bits, step).unwrap();
                    c.entries[index as usize].bits = bits;
                    c.entries[index as usize].request = step;
                } else {
                    rust.remove(index).unwrap();
                    c.remove(index, local);
                    active[index as usize] = false;
                }
            } else {
                generation += 1;
                let object = generation * 16;
                let bits = random(&mut state) as u32;
                rust.set_entry(index, object, bits, step).unwrap();
                c.entries[index as usize].object = object;
                c.entries[index as usize].bits = bits;
                c.entries[index as usize].request = step;
                rust.insert(index).unwrap();
                c.insert(index, local);
                active[index as usize] = true;
            }
            c.compare(&rust);
            for object in [
                0,
                old_object,
                rust.entry(index).unwrap().object(),
                generation * 16 + 16,
            ] {
                assert_eq!(rust.lookup(object), c.lookup(object, local));
            }
            if step % 257 == 0 {
                rust.validate().unwrap();
            }
        }
    }
}

#[test]
fn all_small_insertion_permutations_and_deletions() {
    fn permutations(values: &mut [u32], begin: usize, visit: &mut dyn FnMut(&[u32])) {
        if begin == values.len() {
            visit(values);
            return;
        }
        for other in begin..values.len() {
            values.swap(begin, other);
            permutations(values, begin + 1, visit);
            values.swap(begin, other);
        }
    }
    let mut indices = [1, 2, 3, 4, 5, 6];
    permutations(&mut indices, 0, &mut |order| {
        let mut storage = [Entry::default(); 7];
        for (index, entry) in storage.iter_mut().enumerate().skip(1) {
            *entry = Entry::new(index * 16, (index as u32) << 26, index as u32);
        }
        let mut rust = ReverseTable::empty(&mut storage).unwrap();
        let mut c = Oracle::new(rust.entries());
        for &index in order {
            rust.insert(index).unwrap();
            c.insert(index, true);
            c.compare(&rust);
        }
        rust.validate().unwrap();
        for &index in order.iter().rev() {
            rust.remove(index).unwrap();
            c.remove(index, false);
            c.compare(&rust);
            for object in (0..10).map(|index| index * 16) {
                assert_eq!(rust.lookup(object), c.lookup(object, true));
            }
        }
        assert!(rust.is_empty());
    });
}

#[test]
#[cfg(target_pointer_width = "64")]
fn saturated_distances_wrap_and_recompute_exactly_like_c() {
    let size = DISTANCE_MAX as usize + 61;
    let mut storage = vec![Entry::default(); size];
    // Unique opaque object IDs with a common low 48 bits exercise one long
    // valid probe cluster. No pointed-to memory is read by either implementation.
    let mut base = 16usize;
    while xnu_hash::os_hash_kernel_pointer(base) as usize % size < size - 16 {
        base += 16;
    }
    for (index, entry) in storage.iter_mut().enumerate().skip(1) {
        *entry = Entry::new((index << 48) | base, (index as u32) << 26, index as u32);
    }
    let mut rust = ReverseTable::empty(&mut storage).unwrap();
    let mut c = Oracle::new(rust.entries());
    for index in 1..size as u32 {
        rust.insert(index).unwrap();
        c.insert(index, true);
    }
    c.compare(&rust);
    assert!(
        rust.entries()
            .iter()
            .any(|entry| entry.bucket_distance() == DISTANCE_MAX)
    );
    for index in 1..size as u32 {
        let object = rust.entry(index).unwrap().object();
        assert_eq!(rust.lookup(object), c.lookup(object, index % 2 == 0));
    }
    rust.validate().unwrap();
    for index in [
        1,
        2,
        17,
        DISTANCE_MAX - 1,
        DISTANCE_MAX,
        DISTANCE_MAX + 1,
        size as u32 - 1,
    ] {
        let object = rust.entry(index).unwrap().object();
        rust.remove(index).unwrap();
        c.remove(index, false);
        c.compare(&rust);
        assert_eq!(rust.lookup(object), None);
        assert_eq!(rust.lookup(object), c.lookup(object, false));
        rust.validate().unwrap();
    }
    // Re-insertion after holes shift checks steal/saturation rules again.
    for index in [17, 1, DISTANCE_MAX, 2] {
        rust.insert(index).unwrap();
        c.insert(index, false);
        c.compare(&rust);
    }
    for index in [3, 16, 18, DISTANCE_MAX - 2, size as u32 - 2] {
        let object = rust.entry(index).unwrap().object();
        assert_eq!(rust.lookup(object), c.lookup(object, false));
    }
}

#[test]
fn original_name_and_generation_header_macros() {
    let mut state = 0xab3e_cd87_2f10_6549;
    for _ in 0..100_000 {
        let index = random(&mut state) as u32;
        let bits = random(&mut state) as u32;
        assert_eq!(make_name(index, bits), unsafe {
            reference_make_name(index, bits)
        });
        assert_eq!(name_index(bits), unsafe { reference_name_index(bits) });
        assert_eq!(name_generation(bits), unsafe {
            reference_name_generation(bits)
        });
        assert_eq!(entry_generation(bits), unsafe {
            reference_entry_generation(bits)
        });
    }
}
