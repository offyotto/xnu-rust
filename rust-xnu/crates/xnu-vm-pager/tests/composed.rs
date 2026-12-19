//! Lifecycle model, not a replacement kernel allocator/storage implementation.
//! Actual Rust codecs sit behind the same pager operations as the C ABI bridge.
use xnu_vm_compressor::{
    Codec, CompressionOutcome, Compressor, DispatchError, Mode, Profile, Scratch,
};
use xnu_vm_pager::*;

#[derive(Clone, Debug, Eq, PartialEq)]
enum Storage {
    Uniform(u32),
    Encoded(Codec, Vec<u8>),
    Raw(Vec<u32>),
    Unmodified(Vec<u32>),
}
struct Page {
    compressor: Compressor,
    source: Vec<u32>,
    destination: Vec<u32>,
    slots: Vec<Option<Storage>>,
    swapped: bool,
    fail_put: bool,
    read_flags: u32,
    events: Vec<Triage>,
}
impl Page {
    fn new(profile: Profile, mode: Mode) -> Self {
        let mut compressor = Compressor::new(profile, mode, true);
        if profile == Profile::Arm64_16K {
            compressor.tunables.lz4_threshold = 12288;
        }
        Self {
            compressor,
            source: vec![0; profile.words()],
            destination: vec![u32::MAX; profile.words()],
            slots: vec![None; 3],
            swapped: false,
            fail_put: false,
            read_flags: 0,
            events: Vec::new(),
        }
    }
    fn storage(&mut self) -> Storage {
        let profile = self.compressor.profile();
        let mut data = vec![0; profile.max_encoded_bytes()];
        let mut temporary = vec![0; profile.page_bytes()];
        let mut table = xnu_lz4::HashTable::default();
        let budget = profile.page_bytes() as u32 - 4;
        // The separate Default route intentionally does not call metacompressor.
        if self.compressor.mode() == Mode::Default {
            return match xnu_wkdm::compress(
                &self.source,
                &mut data,
                &mut temporary,
                budget,
                profile,
            ) {
                Ok(xnu_wkdm::Compression::Uniform(word)) => Storage::Uniform(word),
                Ok(xnu_wkdm::Compression::Encoded { bytes, .. }) => {
                    Storage::Encoded(Codec::Wkdm, data[..bytes].to_vec())
                }
                Err(_) => Storage::Raw(self.source.clone()),
            };
        }
        match self.compressor.compress(
            &self.source,
            &mut data,
            &mut Scratch {
                temporary: &mut temporary,
                lz4: &mut table,
            },
            budget,
        ) {
            Ok(c) => match c.outcome {
                CompressionOutcome::Uniform(word) => Storage::Uniform(word),
                CompressionOutcome::Encoded(n) => {
                    Storage::Encoded(c.codec, data[..n as usize].to_vec())
                }
                CompressionOutcome::Incompressible => unreachable!(),
            },
            Err(error) => {
                assert_eq!(error.error, DispatchError::Incompressible);
                Storage::Raw(self.source.clone())
            }
        }
    }
}
impl Pager for Page {
    type Slot = usize;
    fn lookup(&mut self, _: bool, offset: u64) -> Option<usize> {
        let index = (offset / self.compressor.page_bytes() as u64) as usize;
        (index < self.slots.len()).then_some(index)
    }
    fn slot_count(&mut self) -> u32 {
        self.slots.len() as u32
    }
    fn occupied(&mut self, slot: usize) -> bool {
        self.slots[slot].is_some()
    }
    fn compressed(&mut self, slot: usize) -> bool {
        !matches!(self.slots[slot], Some(Storage::Unmodified(_)))
    }
    fn read(&mut self, _: u32, slot: usize, flags: u32) -> i32 {
        self.read_flags = flags;
        if self.swapped && flags & C_DONT_BLOCK != 0 {
            return DECOMPRESS_NEED_BLOCK;
        }
        match self.slots[slot].as_ref().unwrap() {
            Storage::Uniform(word) => self.destination.fill(*word),
            Storage::Raw(data) | Storage::Unmodified(data) => {
                self.destination.copy_from_slice(data)
            }
            Storage::Encoded(codec, data) => {
                self.compressor
                    .decompress(
                        *codec,
                        data,
                        &mut self.destination,
                        &mut vec![0; self.compressor.page_bytes()],
                    )
                    .unwrap();
            }
        }
        if flags & C_KEEP == 0 {
            self.slots[slot] = None;
        }
        let result = if self.swapped {
            DECOMPRESS_SUCCESS_SWAPPEDIN
        } else {
            KERN_SUCCESS
        };
        self.swapped = false;
        result
    }
    fn write(&mut self, _: u32, slot: usize, flags: u32) -> i32 {
        if self.fail_put {
            return 6;
        }
        self.slots[slot] = Some(if flags & C_PAGE_UNMODIFIED != 0 {
            Storage::Unmodified(self.source.clone())
        } else {
            self.storage()
        });
        KERN_SUCCESS
    }
    fn free(&mut self, slot: usize, _: u32) -> i32 {
        self.slots[slot] = None;
        KERN_SUCCESS
    }
    fn triage(&mut self, event: Triage, _: i32) {
        self.events.push(event);
    }
    fn assert_dont_block(&mut self, flags: u32) {
        assert_ne!(flags & C_DONT_BLOCK, 0);
    }
}
fn address(page: &Page, n: u64) -> Address {
    Address::new(
        n * page.compressor.page_bytes() as u64,
        page.compressor.page_bytes() as u32,
    )
    .unwrap()
}
fn random(state: &mut u64) -> u32 {
    *state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
    (*state >> 27) as u32
}
#[test]
fn actual_compressor_pageout_query_cow_swapin_and_consuming_fault_1440_pages() {
    for profile in [Profile::X86_64_4K, Profile::Arm64_4K, Profile::Arm64_16K] {
        for mode in [Mode::Default, Mode::Wkdm, Mode::Lz4, Mode::Hybrid] {
            let mut model = Page::new(profile, mode);
            let mut rng = 512;
            for run in 0..120 {
                for (n, word) in model.source.iter_mut().enumerate() {
                    let value = random(&mut rng);
                    *word = match run % 6 {
                        0 => 0,
                        1 => 0x1357_9bdf,
                        2 => (n % 17) as u32,
                        3 => {
                            if n % 197 == 0 {
                                value
                            } else {
                                0
                            }
                        }
                        4 => value,
                        _ => (n / 32) as u32,
                    };
                }
                let a = address(&model, 1);
                let mut delta = 999;
                let mut fault = -1;
                assert_eq!(query(&mut model, a), KERN_FAILURE);
                assert_eq!(put(&mut model, a, 77, 0, &mut delta), Ok(KERN_SUCCESS));
                assert_eq!(delta, 1);
                assert_eq!(query(&mut model, a), KERN_SUCCESS);
                let saved = model.slots[1].clone();
                assert_eq!(
                    get(&mut model, a, 88, C_KEEP, &mut fault, &mut delta),
                    KERN_SUCCESS
                );
                assert_eq!(delta, 0);
                assert_eq!(fault, DBG_COMPRESSOR_FAULT);
                assert_eq!(model.destination, model.source);
                assert_eq!(saved, model.slots[1]);
                model.swapped = true;
                model.destination.fill(0xabc);
                assert_eq!(
                    get(&mut model, a, 88, C_DONT_BLOCK, &mut fault, &mut delta),
                    KERN_FAILURE
                );
                assert!(model.destination.iter().all(|v| *v == 0xabc));
                assert_eq!(model.slots[1], saved);
                assert_eq!(delta, 0);
                assert!(model.events.is_empty());
                assert_eq!(
                    get(&mut model, a, 88, 0, &mut fault, &mut delta),
                    KERN_SUCCESS
                );
                assert_eq!(delta, -1);
                assert_eq!(fault, DBG_COMPRESSOR_SWAPIN_FAULT);
                assert_eq!(model.destination, model.source);
                assert_eq!(query(&mut model, a), KERN_FAILURE);
            }
        }
    }
}
#[test]
fn replacement_failure_and_success_account_for_evicted_page() {
    let mut model = Page::new(Profile::Arm64_16K, Mode::Hybrid);
    let a = address(&model, 0);
    let mut delta = 0;
    assert_eq!(put(&mut model, a, 0, 0, &mut delta), Ok(KERN_SUCCESS));
    assert_eq!(delta, 1);
    model.source.fill(17);
    assert_eq!(put(&mut model, a, 0, 0, &mut delta), Ok(KERN_SUCCESS));
    assert_eq!(delta, 0);
    model.fail_put = true;
    assert_eq!(put(&mut model, a, 0, 0, &mut delta), Ok(6));
    assert_eq!(delta, -1);
    assert_eq!(query(&mut model, a), KERN_FAILURE);
    assert_eq!(put(&mut model, a, 0, 0, &mut delta), Ok(6));
    assert_eq!(delta, 0);
}
#[test]
fn unmodified_page_flag_preserved_and_derived_from_slot() {
    let mut model = Page::new(Profile::Arm64_4K, Mode::Hybrid);
    let a = address(&model, 0);
    let mut delta = 0;
    let mut fault = 0;
    model.source.fill(42);
    put(&mut model, a, 0, C_PAGE_UNMODIFIED, &mut delta).unwrap();
    assert_eq!(
        get(
            &mut model,
            a,
            0,
            C_KEEP | 0x8000_0000,
            &mut fault,
            &mut delta
        ),
        KERN_SUCCESS
    );
    assert_eq!(model.read_flags, C_KEEP | C_PAGE_UNMODIFIED | 0x8000_0000);
    assert_eq!(delta, 0);
    assert_eq!(model.destination, model.source);
}
#[test]
fn address_conversion_and_range_failures_have_original_distinctions() {
    for size in [4096, 16384] {
        assert!(Address::new(0, 0).is_none());
        assert_eq!(
            Address::new(u64::from(u32::MAX) * u64::from(size), size)
                .unwrap()
                .page_index(),
            u32::MAX
        );
        assert!(Address::new((u64::from(u32::MAX) + 1) * u64::from(size), size).is_none());
        assert_eq!(
            Address::new(u64::from(size) - 1, size)
                .unwrap()
                .page_index(),
            0
        );
    }
    let mut model = Page::new(Profile::X86_64_4K, Mode::Wkdm);
    let empty = address(&model, 0);
    let outside = address(&model, 3);
    let mut fault = 0;
    let mut delta = 0;
    assert_eq!(
        get(&mut model, empty, 0, 0, &mut fault, &mut delta),
        KERN_MEMORY_ERROR
    );
    assert_eq!(model.events.pop(), Some(Triage::NoPage));
    assert_eq!(
        get(&mut model, outside, 0, 0, &mut fault, &mut delta),
        KERN_MEMORY_FAILURE
    );
    assert_eq!(model.events.pop(), Some(Triage::OutOfRange));
    assert_eq!(
        put(&mut model, outside, 0, 0, &mut delta),
        Err(PutOutOfRange)
    );
}
