use std::collections::BTreeMap;
use xnu_ipc_hash::*;

fn random(state: &mut u64) -> u64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    *state
}

#[test]
fn empty_table_preserves_data_and_reserves_entry_zero_only() {
    let mut entries = [
        Entry::from_parts(9, 10, 11, 12, 13),
        Entry::new(16, 0x4001_0001, 12),
    ];
    let mut table = ReverseTable::empty(&mut entries).unwrap();
    assert_eq!(table.entry(0).unwrap(), &Entry::new(9, 10, 11));
    assert!(table.is_empty());
    assert_eq!(table.lookup(0), None);
    table.insert(1).unwrap();
    assert_eq!(table.len(), 1);
    assert_eq!(
        table.lookup(16),
        Some(Found {
            index: 1,
            name: 0x143
        })
    );
    assert_eq!(table.entry(1).unwrap().request(), 12);
    table.validate().unwrap();
    table.remove(1).unwrap();
    assert!(table.is_empty());
    assert_eq!(table.entry(1).unwrap().object(), 16);
    assert!(
        table
            .entries()
            .iter()
            .all(|entry| entry.bucket_index() == 0)
    );
    table.validate().unwrap();
}

#[test]
fn name_and_generation_macros_match_all_low_byte_values() {
    for byte in 0..=255 {
        let bits = (byte << 24) | 0x56789;
        assert_eq!(entry_generation(bits), ((byte & 0xfc) | 3) << 24);
        for index in [0, 1, 0x1234, INDEX_MAX, u32::MAX] {
            let name = make_name(index, bits);
            assert_eq!(name_index(name), index & INDEX_MAX);
            assert_eq!(name_generation(name), byte << 24);
        }
    }
    let mut entries = [Entry::default(), Entry::new(16, 0, 0)];
    let mut table = ReverseTable::empty(&mut entries).unwrap();
    table.insert(1).unwrap();
    for byte in 0..=255 {
        table.set_metadata(1, (byte << 24) | 0x10001, byte).unwrap();
        assert_eq!(table.lookup(16).unwrap().name, 0x100 | ((byte & 0xfc) | 3));
        assert_eq!(table.entry(1).unwrap().request(), byte);
    }
}

#[test]
fn rejected_mutations_are_transactional() {
    assert_eq!(
        ReverseTable::empty(&mut []).unwrap_err(),
        Error::InvalidCapacity
    );
    let mut only_zero = [Entry::new(16, 0, 0)];
    let mut table = ReverseTable::empty(&mut only_zero).unwrap();
    assert_eq!(table.insert(0), Err(Error::InvalidIndex));
    assert_eq!(table.insert(1), Err(Error::InvalidIndex));
    table.validate().unwrap();

    let mut entries = [
        Entry::default(),
        Entry::new(16, 0, 0),
        Entry::new(16, 8, 2),
        Entry::new(0, 0, 0),
    ];
    let mut table = ReverseTable::empty(&mut entries).unwrap();
    table.insert(1).unwrap();
    let before = table.entries().to_vec();
    assert_eq!(table.insert(0), Err(Error::InvalidIndex));
    assert_eq!(table.insert(4), Err(Error::InvalidIndex));
    assert_eq!(table.insert(1), Err(Error::ObjectAlreadyHashed));
    assert_eq!(table.insert(2), Err(Error::ObjectAlreadyHashed));
    assert_eq!(table.insert(3), Err(Error::NullObject));
    assert_eq!(table.remove(2), Err(Error::EntryNotHashed));
    assert_eq!(table.remove(3), Err(Error::NullObject));
    assert_eq!(table.set_entry(1, 32, 8, 8), Err(Error::EntryAlreadyHashed));
    assert_eq!(table.set_metadata(0, 8, 8), Err(Error::InvalidIndex));
    assert_eq!(table.entries(), &before);
    assert_eq!(table.len(), 1);
    let mut small = [Entry::new(1, 2, 3); 2];
    assert_eq!(
        table.rehash_into(&mut small).unwrap_err(),
        Error::DestinationTooSmall
    );
    assert_eq!(small, [Entry::new(1, 2, 3); 2]);
}

#[test]
fn import_checks_indices_displacements_paths_and_duplicates() {
    let mut entries = [Entry::default(); 8];
    for (i, entry) in entries.iter_mut().enumerate().skip(1) {
        *entry = Entry::new(i * 16, (i as u32) << 26, i as u32);
    }
    let mut table = ReverseTable::empty(&mut entries).unwrap();
    for index in 1..8 {
        table.insert(index).unwrap();
    }
    let valid = table.entries().to_vec();
    let count = table.len();
    let original = table.into_entries();
    let table = ReverseTable::from_entries(original).unwrap();
    assert_eq!(table.len(), count);
    table.validate().unwrap();
    // Malformed imports are checked without ever modifying their buffers.
    for (position, value) in [
        (0, Entry::from_parts(0, 0, 0, 0, 9)),
        (0, Entry::from_parts(0, 0, 0, 1, 0)),
        (0, Entry::from_parts(0, 0, 0, u32::MAX, 1)),
    ] {
        let mut data = valid.clone();
        data[position] = value;
        let before = data.clone();
        assert_eq!(
            ReverseTable::from_entries(&mut data).unwrap_err(),
            Error::InvalidBuckets
        );
        assert_eq!(data, before);
    }
    let mut duplicate = vec![Entry::default(); 4];
    duplicate[1] = Entry::new(16, 0, 0);
    let home = xnu_hash::os_hash_kernel_pointer(16) as usize % duplicate.len();
    duplicate[home] = Entry::from_parts(duplicate[home].object(), 0, 0, 0, 1);
    let next = (home + 1) % duplicate.len();
    duplicate[next] = Entry::from_parts(duplicate[next].object(), 0, 0, 1, 1);
    assert_eq!(
        ReverseTable::from_entries(&mut duplicate).unwrap_err(),
        Error::InvalidBuckets
    );
}

#[test]
fn model_checked_operation_traces() {
    let mut state = 0xa3fc_1289_7b4d_6021;
    for size in [2, 3, 7, 16, 31, 32, 257, 1024] {
        let mut entries = vec![Entry::default(); size];
        let mut table = ReverseTable::empty(&mut entries).unwrap();
        let mut model = BTreeMap::new();
        let mut generation = 0usize;
        for step in 0..20_000 {
            let index = (random(&mut state) as usize % (size - 1) + 1) as u32;
            let entry = *table.entry(index).unwrap();
            if model.contains_key(&entry.object()) {
                if random(&mut state) & 3 == 0 {
                    let bits = random(&mut state) as u32;
                    table.set_metadata(index, bits, step).unwrap();
                    model.insert(
                        entry.object(),
                        Found {
                            index,
                            name: make_name(index, entry_generation(bits)),
                        },
                    );
                } else {
                    assert_eq!(
                        table.remove(index).unwrap(),
                        model.remove(&entry.object()).unwrap()
                    );
                }
            } else {
                generation += 1;
                let object = generation * 16;
                let bits = random(&mut state) as u32;
                table.set_entry(index, object, bits, step).unwrap();
                let expected = Found {
                    index,
                    name: make_name(index, entry_generation(bits)),
                };
                assert_eq!(table.insert(index).unwrap(), expected);
                model.insert(object, expected);
            }
            assert_eq!(table.len(), model.len());
            assert_eq!(
                table.lookup(entry.object()),
                model.get(&entry.object()).copied()
            );
            assert_eq!(table.lookup(generation.wrapping_add(1) * 16), None);
            if step % 512 == 0 {
                for (&object, &expected) in &model {
                    assert_eq!(table.lookup(object), Some(expected));
                }
                table.validate().unwrap();
            }
        }
        table.validate().unwrap();
    }
}

#[test]
fn rehash_retains_capabilities_not_unused_new_storage() {
    let mut entries = [Entry::default(); 17];
    entries[0] = Entry::new(0x1_0000, 0xaabb_ccdd, 7);
    let mut table = ReverseTable::empty(&mut entries).unwrap();
    for index in 1..17 {
        table
            .set_entry(index, index as usize * 16, index << 26, index * 3)
            .unwrap();
        if index % 3 != 0 {
            table.insert(index).unwrap();
        }
    }
    let before = table.entries().to_vec();
    for size in [17, 18, 63, 128] {
        let mut destination = vec![Entry::new(usize::MAX, u32::MAX, u32::MAX); size];
        let grown = table.rehash_into(&mut destination).unwrap();
        grown.validate().unwrap();
        assert_eq!(grown.len(), table.len());
        for index in 0..size {
            let entry = grown.entry(index as u32).unwrap();
            if index < before.len() {
                assert_eq!(entry.object(), before[index].object());
                assert_eq!(entry.bits(), before[index].bits());
                assert_eq!(entry.request(), before[index].request());
                assert_eq!(grown.lookup(entry.object()), table.lookup(entry.object()));
            } else {
                assert_eq!((entry.object(), entry.bits(), entry.request()), (0, 0, 0));
            }
        }
        assert_eq!(table.entries(), before);
    }
}
