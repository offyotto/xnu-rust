use xnu_arm64_platform::{
    aperture::{self, Entry, InvalidAddress, LinearMap},
    fault, geometry,
};

#[test]
fn faults_keep_cache_maintenance_and_erratum_policy() {
    for status in 0..64 {
        let read = fault::inspect(status | (1 << 8) | (1 << 6), false);
        assert_eq!(
            read.protection,
            if (0x0d..=0x0f).contains(&status) {
                3
            } else {
                1
            }
        );
        assert_eq!(fault::inspect(status, true).protection, 5);
        assert_eq!(fault::inspect(status | (1 << 6), false).protection, 3);
    }
    assert_eq!(fault::classify(0x18, false), fault::PARITY);
    assert_eq!(fault::classify(0x18, true), fault::SYNC_EXTERNAL);
    assert_eq!(fault::classify(0x19, true), 0);
    assert_eq!(fault::classify(0x1d, true), fault::TABLE_WALK);
    assert_eq!(fault::classify(0x44, false), 0); // not silently truncated to L0
}

#[test]
fn geometry_preserves_leaf_vs_block_and_va_mask() {
    assert_eq!(geometry::descriptor_flags(0), geometry::TTE_BLOCK);
    assert_eq!(
        geometry::descriptor_flags(1),
        geometry::TTE_BLOCK | geometry::TTE_VALID_BLOCK
    );
    assert_eq!(geometry::descriptor_flags(2), geometry::TTE_TABLE);
    assert_eq!(
        geometry::descriptor_flags(3),
        geometry::TTE_TABLE | geometry::TTE_VALID_TABLE | geometry::PTE_VALID
    );
    assert_eq!(
        geometry::index(u64::MAX, 0x0000_ffff_ffff_ffff, 0x001f_f000, 12),
        511
    );
    assert_eq!(
        geometry::index(u64::MAX, 0x0000_ffff_ffff_ffff, 0x03ff_c000, 14),
        4095
    );
}

fn linear() -> LinearMap {
    LinearMap {
        physical_base: 0x1000,
        virtual_base: 0xffff_0000_0000_1000,
        size: 0x8000,
    }
}

#[test]
fn aperture_order_zero_terminator_and_bounds() {
    let entries = [
        Entry {
            pa: 0x1000,
            va: 0x10000,
            len: 0x1000,
        },
        Entry {
            pa: 0x1000,
            va: 0x20000,
            len: 0x1000,
        },
        Entry::default(),
        Entry {
            pa: 0x8000,
            va: 0x80000,
            len: 0x1000,
        },
    ];
    assert_eq!(
        aperture::physical_to_virtual(&entries, linear(), 0x1500),
        Ok(0x10500)
    );
    assert_eq!(
        aperture::physical_to_virtual(&entries, linear(), 0x8000),
        Ok(linear().virtual_base + 0x7000)
    );
    assert_eq!(
        aperture::physical_to_virtual(&entries, linear(), 0x9000),
        Err(InvalidAddress)
    );
    assert_eq!(
        aperture::physical_to_virtual(&entries, linear(), 0xfff),
        Err(InvalidAddress)
    );
    assert_eq!(
        aperture::virtual_to_physical(&entries, linear(), 0x10500),
        Ok(0x1500)
    );
}

#[test]
fn aperture_range_updates_before_failure() {
    let entries = [Entry {
        pa: 0x10000,
        va: 0x20000,
        len: 0x8000,
    }];
    let mut max = u64::MAX;
    assert_eq!(
        aperture::physical_to_virtual_range(&entries, linear(), 0x12345, 4096, &mut max),
        Ok(0x22345)
    );
    assert_eq!(max, 0x5cbb); // table range, not a single page
    max = u64::MAX;
    assert_eq!(
        aperture::physical_to_virtual_range(&[], linear(), 0xfff, 16384, &mut max),
        Err(InvalidAddress)
    );
    assert_eq!(max, 0x3001);
    max = 0;
    assert!(aperture::physical_to_virtual_range(&[], linear(), 0x1000, 4096, &mut max).is_ok());
    assert_eq!(max, 0);
}

#[test]
fn wrapping_upper_bounds_are_not_reinterpreted() {
    let entries = [Entry {
        pa: u64::MAX - 2,
        va: 100,
        len: 5,
    }];
    assert_eq!(
        aperture::physical_to_virtual(&entries, linear(), u64::MAX - 1),
        Err(InvalidAddress)
    );
    let linear = LinearMap {
        physical_base: 100,
        virtual_base: u64::MAX - 2,
        size: 10,
    };
    assert_eq!(aperture::physical_to_virtual(&[], linear, 105), Ok(2));
}

#[test]
fn abi_layout_is_explicit() {
    use core::mem::{align_of, offset_of, size_of};
    assert_eq!((size_of::<Entry>(), align_of::<Entry>()), (24, 8));
    assert_eq!(
        (
            offset_of!(Entry, pa),
            offset_of!(Entry, va),
            offset_of!(Entry, len)
        ),
        (0, 8, 16)
    );
    assert_eq!((size_of::<LinearMap>(), align_of::<LinearMap>()), (24, 8));
    assert_eq!(
        (
            offset_of!(LinearMap, physical_base),
            offset_of!(LinearMap, virtual_base),
            offset_of!(LinearMap, size)
        ),
        (0, 8, 16)
    );
}
