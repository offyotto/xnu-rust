use xnu_logmem::{logmem_required_size, Error, Layout, LogMemory, Statistics};

#[test]
fn layout_rounding_and_validation() {
    for cap in 0..=20 {
        for min in 0..=cap {
            for page in [1, 16, 4096, 16384] {
                let layout = Layout::new(cap, min, cap, page).unwrap();
                let capacity = 1_usize << cap;
                let nodes = ((1_usize << (cap - min)) * 2) - 1;
                assert_eq!(layout.capacity(), capacity);
                assert_eq!(layout.minimum_size(), 1_usize << min);
                assert_eq!(layout.maximum_size(), capacity);
                assert_eq!(layout.bitmap_offset(), capacity.div_ceil(page) * page);
                assert_eq!(layout.bitmap_bytes(), nodes.div_ceil(8));
                assert_eq!(
                    layout.required_size(),
                    layout.bitmap_offset() + nodes.div_ceil(8).div_ceil(page) * page
                );
                assert_eq!(
                    logmem_required_size(cap, min, page).unwrap(),
                    layout.required_size()
                );
            }
        }
    }
    assert_eq!(Layout::new(3, 4, 3, 4096), Err(Error::InvalidOrders));
    assert_eq!(Layout::new(4, 0, 5, 4096), Err(Error::InvalidOrders));
    assert_eq!(Layout::new(32, 0, 31, 4096), Err(Error::InvalidOrders));
    assert_eq!(Layout::new(4, 0, 3, 0), Err(Error::InvalidPageSize));
    assert_eq!(Layout::new(4, 0, 3, 3), Err(Error::InvalidPageSize));
    assert_eq!(
        Layout::new(1, 0, 1, 1_usize << (usize::BITS - 1)),
        Err(Error::SizeOverflow)
    );
}

#[test]
fn initialization_disabled_and_failure_counters() {
    let mut disabled = LogMemory::disabled();
    assert!(!disabled.is_ready());
    assert!(!disabled.is_empty());
    assert_eq!(disabled.maximum_size(), 1);
    assert!(matches!(disabled.allocate(0), Err(Error::Disabled)));
    assert!(matches!(disabled.allocate(100), Err(Error::Disabled)));
    assert_eq!(
        disabled.statistics(),
        Statistics {
            allocations: 2,
            failed_disabled: 2,
            ..Statistics::default()
        }
    );
    let layout = Layout::new(8, 3, 6, 16).unwrap();
    let mut short = vec![0x55; layout.required_size() - 1];
    assert!(matches!(
        LogMemory::new(&mut short, layout),
        Err(Error::StorageTooSmall { .. })
    ));
    assert!(short.iter().all(|&b| b == 0x55));
    let mut storage = vec![0x55; layout.required_size() + 5];
    {
        let mut arena = LogMemory::new(&mut storage, layout).unwrap();
        assert!(arena.is_ready());
        assert_eq!(arena.backing_size(), layout.required_size() + 5);
        assert_eq!(arena.layout(), Some(layout));
        assert!(arena.is_empty());
        assert_eq!(arena.maximum_size(), 64);
        assert!(matches!(arena.allocate(0), Err(Error::InvalidSize)));
        assert!(matches!(arena.allocate(65), Err(Error::InvalidSize)));
        assert_eq!(
            arena.statistics(),
            Statistics {
                allocations: 2,
                failed_size: 2,
                free_bytes: 256,
                ..Statistics::default()
            }
        );
        assert!(arena.bitmap().iter().all(|&b| b == 0));
    }
    assert!(storage.iter().all(|&b| b == 0));
}

#[test]
fn first_fit_rounding_full_and_coalescing() {
    let layout = Layout::new(8, 3, 6, 16).unwrap();
    let mut storage = vec![0; layout.required_size()];
    let mut arena = LogMemory::new(&mut storage, layout).unwrap();
    let mut blocks = Vec::new();
    for n in 0..32 {
        let block = arena.allocate((n % 8) + 1).unwrap();
        assert_eq!(block.offset(), n * 8);
        assert_eq!(block.size(), 8);
        arena.get_mut(&block).unwrap().fill(n as u8);
        blocks.push(block);
    }
    assert!(matches!(arena.allocate(8), Err(Error::Full)));
    assert_eq!(arena.statistics().free_bytes, 0);
    assert_eq!(arena.statistics().failed_full, 1);
    for (i, block) in blocks.iter().enumerate() {
        assert!(arena.get(block).unwrap().iter().all(|&b| b == i as u8));
    }
    while let Some(block) = blocks.pop() {
        arena.free(block).unwrap();
    }
    assert!(arena.is_empty());
    assert!(arena.bitmap().iter().all(|&b| b == 0));
    let a = arena.allocate(33).unwrap();
    assert_eq!((a.offset(), a.size()), (0, 64));
    let b = arena.allocate(64).unwrap();
    assert_eq!((b.offset(), b.size()), (64, 64));
    arena.free(a).unwrap();
    let c = arena.allocate(1).unwrap();
    assert_eq!((c.offset(), c.size()), (0, 8));
    arena.free(c).unwrap();
    arena.free(b).unwrap();
    assert!(arena.is_empty());
}

#[test]
fn equal_order_root_arena_and_single_leaf_arena() {
    for (cap, min) in [(0, 0), (4, 4), (6, 0), (8, 3)] {
        let layout = Layout::new(cap, min, cap, 16).unwrap();
        let mut storage = vec![0; layout.required_size()];
        let mut arena = LogMemory::new(&mut storage, layout).unwrap();
        let block = arena.allocate(layout.capacity()).unwrap();
        assert_eq!(block.offset(), 0);
        assert_eq!(block.size(), layout.capacity());
        assert!(matches!(arena.allocate(1), Err(Error::Full)));
        arena.free(block).unwrap();
        assert!(arena.is_empty());
        assert!(arena.bitmap().iter().all(|&b| b == 0));
        let mut blocks = Vec::new();
        for _ in 0..(layout.capacity() / layout.minimum_size()) {
            blocks.push(arena.allocate(1).unwrap());
        }
        while let Some(block) = blocks.pop() {
            arena.free(block).unwrap();
        }
        assert!(arena.is_empty());
        assert!(arena.bitmap().iter().all(|&b| b == 0));
    }
}

#[test]
fn foreign_handles_are_returned_without_mutation() {
    let layout = Layout::new(6, 2, 5, 16).unwrap();
    let mut a_bytes = vec![0; layout.required_size()];
    let mut b_bytes = vec![0; layout.required_size()];
    let mut a = LogMemory::new(&mut a_bytes, layout).unwrap();
    let mut b = LogMemory::new(&mut b_bytes, layout).unwrap();
    let handle = a.allocate(6).unwrap();
    assert_eq!(b.get(&handle), Err(Error::WrongAllocator));
    assert_eq!(b.get_mut(&handle), Err(Error::WrongAllocator));
    let before = b.statistics();
    let (error, returned) = b.free(handle).unwrap_err();
    assert_eq!(error, Error::WrongAllocator);
    assert_eq!(b.statistics(), before);
    a.free(returned).unwrap();
    assert!(a.is_empty());
    assert!(b.is_empty());
}

#[test]
fn deterministic_allocation_sequence_matches_flat_memory_model() {
    let mut seed = 0x9912_c013_56c8_39d1_u64;
    for (cap, min, max) in [(6, 0, 4), (8, 2, 6), (10, 4, 9), (10, 4, 10)] {
        let layout = Layout::new(cap, min, max, 16).unwrap();
        let mut storage = vec![0; layout.required_size()];
        let mut arena = LogMemory::new(&mut storage, layout).unwrap();
        let mut occupied = vec![false; layout.capacity()];
        let mut active = Vec::new();
        for _ in 0..10000 {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            if !active.is_empty() && seed.is_multiple_of(3) {
                let index = (seed as usize >> 16) % active.len();
                let block: xnu_logmem::Allocation<'_> = active.swap_remove(index);
                occupied[block.offset()..block.offset() + block.size()].fill(false);
                arena.free(block).unwrap();
            } else {
                let requested = ((seed >> 24) as usize % layout.maximum_size()) + 1;
                let rounded = requested.next_power_of_two().max(layout.minimum_size());
                let expected = (0..layout.capacity())
                    .step_by(rounded)
                    .find(|&start| occupied[start..start + rounded].iter().all(|&b| !b));
                match (arena.allocate(requested), expected) {
                    (Ok(block), Some(offset)) => {
                        assert_eq!((block.offset(), block.size()), (offset, rounded));
                        occupied[offset..offset + rounded].fill(true);
                        active.push(block);
                    }
                    (Err(Error::Full), None) => (),
                    other => panic!("model disagreement: {other:?}"),
                }
            }
            assert_eq!(
                arena.statistics().free_bytes as usize,
                occupied.iter().filter(|&&used| !used).count()
            );
        }
        while let Some(block) = active.pop() {
            arena.free(block).unwrap();
        }
        assert!(arena.is_empty());
        assert!(arena.bitmap().iter().all(|&b| b == 0));
    }
}
