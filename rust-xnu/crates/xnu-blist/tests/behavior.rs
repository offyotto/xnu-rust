use xnu_blist::{Blist, Error, Layout, Metadata, NodeState, MAX_BLOCKS};

fn list(blocks: u32) -> Blist<Vec<Metadata>> {
    let n = Layout::new(blocks).unwrap().metadata_len();
    Blist::new(blocks, vec![Metadata::ZERO; n]).unwrap()
}
fn allocated_run(model: &[bool], count: usize) -> Option<usize> {
    // true means free. The original allocator never bridges a leaf boundary.
    for (leaf, bits) in model.chunks(32).enumerate() {
        if count <= bits.len() {
            for start in 0..=bits.len() - count {
                if bits[start..start + count].iter().all(|b| *b) {
                    return Some(leaf * 32 + start);
                }
            }
        }
    }
    None
}
fn next(seed: &mut u64) -> u64 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    *seed
}
fn compare(list: &Blist<Vec<Metadata>>, model: &[bool]) {
    assert_eq!(
        list.free_blocks(),
        model.iter().filter(|b| **b).count() as u32
    );
    assert_eq!(list.allocated_blocks() + list.free_blocks(), list.blocks());
    for (i, bit) in model.iter().enumerate() {
        assert_eq!(list.is_free(i as u32), Ok(*bit));
    }
    list.inspect(|v| {
        if let NodeState::Branch { available } = v.state {
            let end = model.len().min((v.first_block + v.radix) as usize);
            assert_eq!(
                available as usize,
                model[v.first_block as usize..end]
                    .iter()
                    .filter(|b| **b)
                    .count()
            );
        }
    });
}

#[test]
fn layouts_and_capacity_are_checked_before_writes() {
    assert_eq!(Layout::new(0), Err(Error::InvalidBlocks));
    assert_eq!(Layout::new(MAX_BLOCKS + 1), Err(Error::InvalidBlocks));
    for (n, radix, skip, len) in [
        (1, 32, 0, 1),
        (32, 32, 0, 1),
        (33, 512, 16, 4),
        (512, 512, 16, 18),
        (513, 8192, 272, 36),
        (8192, 8192, 272, 274),
        (8193, 131072, 4368, 548),
    ] {
        let layout = Layout::new(n).unwrap();
        assert_eq!(
            (layout.radix(), layout.skip(), layout.metadata_len()),
            (radix, skip, len)
        );
        let mut data = vec![Metadata::ZERO; len - 1];
        assert!(matches!(
            Blist::new(n, &mut data[..]),
            Err(Error::InsufficientStorage { .. })
        ));
        assert!(data.iter().all(|v| *v == Metadata::ZERO));
    }
    assert_eq!(core::mem::size_of::<Metadata>(), 8);
    assert_eq!(core::mem::align_of::<Metadata>(), 4);
    assert_eq!(Layout::new(MAX_BLOCKS).unwrap().radix(), MAX_BLOCKS);
    let mut data = [Metadata::ZERO; 7];
    let l = Blist::new(8, &mut data[..]).unwrap();
    assert_eq!(l.into_storage().len(), 7);
    assert!(data.iter().all(|v| *v == Metadata::ZERO));
}

#[test]
fn allocation_policy_and_leaf_boundary() {
    let mut l = list(100);
    assert_eq!(l.allocate(1), Ok(None));
    l.free(30, 10).unwrap();
    assert_eq!(l.free_blocks(), 10);
    assert_eq!(l.allocate(9), Ok(None));
    assert_eq!(l.allocate(8), Ok(Some(32)));
    assert_eq!(l.allocate(2), Ok(Some(30)));
    assert_eq!(l.allocate(1), Ok(None));
    l.free(0, 100).unwrap();
    assert_eq!(l.allocate(32), Ok(Some(0)));
    assert_eq!(l.allocate(32), Ok(Some(32)));
    assert_eq!(l.allocate(32), Ok(Some(64)));
    assert_eq!(l.allocate(5), Ok(None));
    assert_eq!(l.allocate(4), Ok(Some(96)));
}

#[test]
fn invalid_and_double_free_are_transactional_even_across_subtrees() {
    let mut l = list(1500);
    l.free(1020, 3).unwrap();
    let before = l.metadata().to_vec();
    for (first, count, error) in [
        (0, 0, Error::InvalidCount),
        (u32::MAX, 1, Error::RangeOutsideList),
        (1499, 2, Error::RangeOutsideList),
        (500, 1000, Error::AlreadyFree),
        (1021, 1, Error::AlreadyFree),
    ] {
        assert_eq!(l.free(first, count), Err(error));
        assert_eq!(l.metadata(), before);
        assert_eq!(l.free_blocks(), 3);
    }
    for count in [0, 33, u32::MAX] {
        assert_eq!(l.allocate(count), Err(Error::InvalidCount));
        assert_eq!(l.metadata(), before);
    }
    assert_eq!(l.is_free(1500), Err(Error::RangeOutsideList));
    l.free(0, 1020).unwrap();
    l.free(1023, 477).unwrap();
    assert_eq!(l.free_blocks(), 1500);
    let before = l.metadata().to_vec();
    assert_eq!(l.free(0, 1500), Err(Error::AlreadyFree));
    assert_eq!(l.metadata(), before);
}

#[test]
fn deterministic_operation_model_covers_hints_and_collapsed_states() {
    let mut seed = 0x0001_2348_96ab_12c4_u64;
    for blocks in [
        1, 2, 31, 32, 33, 63, 127, 128, 511, 512, 513, 2049, 8192, 8193, 16384, 131073,
    ] {
        let mut l = list(blocks);
        let mut model = vec![false; blocks as usize];
        l.free(0, blocks).unwrap();
        model.fill(true);
        for step in 0..6000 {
            let r = next(&mut seed);
            if r % 5 < 3 {
                let count = ((r >> 8) % 32 + 1) as usize;
                let expected = allocated_run(&model, count);
                assert_eq!(
                    l.allocate(count as u32).unwrap(),
                    expected.map(|x| x as u32),
                    "blocks={blocks} step={step}"
                );
                if let Some(start) = expected {
                    model[start..start + count].fill(false);
                }
            } else {
                let start = (r >> 16) as usize % model.len();
                let count = 1 + (r >> 32) as usize % (model.len() - start).min(800);
                let result = l.free(start as u32, count as u32);
                if model[start..start + count].iter().any(|v| *v) {
                    assert_eq!(result, Err(Error::AlreadyFree));
                } else {
                    result.unwrap();
                    model[start..start + count].fill(true);
                }
            }
            if step % 311 == 0 {
                compare(&l, &model);
            }
        }
        compare(&l, &model);
    }
}

#[test]
fn copy_resize_keeps_source_and_preserves_overlapping_map() {
    for size in [1, 31, 32, 33, 511, 512, 513, 8192, 8193] {
        let mut src = list(size);
        for i in (0..size).step_by(3) {
            src.free(i, 1).unwrap();
        }
        let source = src.metadata().to_vec();
        for new_size in [1, 31, 32, 33, 511, 512, 513, 8192, 8193] {
            for free_new in [false, true] {
                let data = vec![Metadata::ZERO; Layout::new(new_size).unwrap().metadata_len()];
                let dest = src.resized_into(new_size, data, free_new).unwrap();
                let model = (0..new_size)
                    .map(|i| if i < size { i % 3 == 0 } else { free_new })
                    .collect::<Vec<_>>();
                compare(&dest, &model);
                assert_eq!(src.metadata(), source);
            }
        }
    }
}

#[test]
fn debug_writer_and_inspection_match_collapsed_semantics() {
    let mut l = list(512);
    let mut text = String::new();
    l.write_tree(&mut text).unwrap();
    assert_eq!(text, "BLIST {\n    (0000,512) ALL ALLOCATED\n}\n");
    l.free(0, 512).unwrap();
    text.clear();
    l.write_tree(&mut text).unwrap();
    assert_eq!(text, "BLIST {\n    (0000,512) ALL FREE\n}\n");
    l.allocate(1).unwrap();
    let mut seen = Vec::new();
    l.inspect(|v| seen.push(v));
    assert_eq!(seen.len(), 17);
    assert_eq!(seen[1].state, NodeState::Bitmap(u32::MAX - 1));
    let mut l = list(33);
    l.free(0, 33).unwrap();
    text.clear();
    l.write_tree(&mut text).unwrap();
    assert_eq!(text,"BLIST {\n    (0000,512): subtree (33/512) big=33 {\n        (0000,32): bitmap ffffffff big=32\n        (0020,32): bitmap 00000001 big=32\n        (0040,32): Terminator\n    }\n}\n");
}

#[cfg(feature = "alloc")]
#[test]
fn owned_resize_and_identifier_growth() {
    use xnu_blist::{Identifiers, OwnedBlist};
    let mut l = OwnedBlist::try_new(33).unwrap();
    l.free(4, 29).unwrap();
    l.try_resize(100, true).unwrap();
    assert_eq!(l.free_blocks(), 96);
    assert_eq!(l.allocate(32), Ok(Some(32)));
    l.try_resize(31, false).unwrap();
    assert_eq!(l.free_blocks(), 27);
    let before = l.metadata().to_vec();
    assert_eq!(l.try_resize(0, true), Err(Error::InvalidBlocks));
    assert_eq!(l.metadata(), before);
    let mut ids = Identifiers::try_new(10000, 1).unwrap();
    assert_eq!(ids.blocks(), 128);
    for i in 1..1024 {
        assert_eq!(ids.allocate(1), Ok(i));
    }
    assert_eq!(ids.blocks(), 1024);
    ids.free(500, 25).unwrap();
    assert_eq!(ids.allocate(10), Ok(500));
    assert_eq!(ids.free(0, 1), Err(Error::InvalidIdentifierBase));
    assert!(matches!(
        Identifiers::try_new(10, 11),
        Err(Error::InvalidIdentifierBase)
    ));
    assert!(matches!(
        Identifiers::try_new(128, 33),
        Err(Error::InvalidIdentifierBase)
    ));
    let mut small = Identifiers::try_new(1, 0).unwrap();
    assert_eq!(small.allocate(32), Err(Error::Exhausted));
    assert_eq!(small.blocks(), 2);
}
