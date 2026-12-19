#![cfg(feature = "c-reference")]

use core::ffi::{c_char, c_int, c_void};
use std::ffi::CStr;
use xnu_libkern::{
    bytes,
    queue::{self, elements, linkage, QueueEntry},
    version,
};

unsafe extern "C" {
    fn reference_signed_char() -> c_int;
    fn reference_memchr(input: *const c_void, ch: c_int, len: usize) -> *mut c_void;
    fn reference_scanc(len: usize, input: *mut u8, table: *const u8, mask: u8) -> usize;
    fn reference_strsep(input: *mut *mut c_char, delimiters: *const c_char) -> *mut c_char;
    fn reference_url_decode(input: *mut c_char);
    static reference_bcd2bin_data: [u8; 154];
    static reference_bin2bcd_data: [u8; 100];
    static reference_hex2ascii_data: [u8; 37];
    fn reference_parse_version(input: *const c_char) -> i64;
    fn reference_format_version(version: i64, output: *mut c_char, len: u32) -> u8;
    fn reference_queue_size() -> usize;
    fn reference_object_size() -> usize;
    fn reference_link_offset() -> usize;
    fn reference_queue_init(head: *mut QueueEntry);
    fn reference_enqueue_head(head: *mut QueueEntry, entry: *mut QueueEntry);
    fn reference_enqueue_tail(head: *mut QueueEntry, entry: *mut QueueEntry);
    fn reference_dequeue_head(head: *mut QueueEntry) -> *mut QueueEntry;
    fn reference_dequeue_tail(head: *mut QueueEntry) -> *mut QueueEntry;
    fn reference_remqueue(entry: *mut QueueEntry);
    fn reference_insque(entry: *mut QueueEntry, predecessor: *mut QueueEntry);
    fn reference_requeue_head(head: *mut QueueEntry, entry: *mut QueueEntry);
    fn reference_requeue_tail(head: *mut QueueEntry, entry: *mut QueueEntry);
    fn reference_movqueue(old: *mut QueueEntry, new: *mut QueueEntry);
    fn reference_enter(head: *mut QueueEntry, object: *mut Object);
    fn reference_enter_first(head: *mut QueueEntry, object: *mut Object);
    fn reference_insert_before(head: *mut QueueEntry, object: *mut Object, current: *mut Object);
    fn reference_insert_after(head: *mut QueueEntry, object: *mut Object, current: *mut Object);
    fn reference_remove(head: *mut QueueEntry, object: *mut Object);
    fn reference_remove_first(head: *mut QueueEntry) -> *mut Object;
    fn reference_remove_last(head: *mut QueueEntry) -> *mut Object;
    fn reference_new_head(old: *mut QueueEntry, new: *mut QueueEntry);
    fn reference_assign(to: *mut QueueEntry, from: *mut QueueEntry);
}

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn below(&mut self, bound: usize) -> usize {
        self.next() as usize % bound
    }
}

#[test]
fn tables_and_all_memchr_integer_inputs_match_c() {
    unsafe {
        assert_eq!(bytes::BCD2BIN_DATA, reference_bcd2bin_data);
        assert_eq!(bytes::BIN2BCD_DATA, reference_bin2bcd_data);
        assert_eq!(*bytes::HEX2ASCII_DATA, reference_hex2ascii_data);
        let signed = reference_signed_char() != 0;
        for byte in 0..=255u8 {
            let input = [byte];
            for needle in -512..512 {
                let found = reference_memchr(input.as_ptr().cast(), needle, 1);
                assert_eq!(
                    bytes::memchr_c(&input, needle, signed).is_some(),
                    !found.is_null(),
                    "byte={byte}, needle={needle}"
                );
            }
        }
    }
}

#[test]
fn random_scanc_matches_c() {
    let mut rng = Rng(0x763291ac1);
    let mut table = [0u8; 256];
    let mut input = [0u8; 128];
    for _ in 0..20_000 {
        for byte in &mut table {
            *byte = rng.next() as u8;
        }
        for byte in &mut input {
            *byte = rng.next() as u8;
        }
        let len = rng.below(input.len() + 1);
        let mask = rng.next() as u8;
        assert_eq!(bytes::scanc(&input[..len], &table, mask), unsafe {
            reference_scanc(len, input.as_mut_ptr(), table.as_ptr(), mask)
        });
    }
}

#[test]
fn random_strsep_matches_c_and_mutations() {
    let mut rng = Rng(0xf32493491);
    for _ in 0..10_000 {
        let mut original = [0u8; 64];
        for byte in &mut original[..63] {
            *byte = b"abc,:;\0"[rng.below(7)];
        }
        let mut actual = original;
        let mut expected = original;
        let mut cursor = bytes::StrSep::new(&mut actual).unwrap();
        let mut c_cursor = expected.as_mut_ptr().cast::<c_char>();
        loop {
            let mut delimiters = [0u8; 6];
            for byte in &mut delimiters[..5] {
                *byte = b"ab,:;\0"[rng.below(6)];
            }
            let c_token = unsafe { reference_strsep(&mut c_cursor, delimiters.as_ptr().cast()) };
            let token = cursor.next(&delimiters);
            if c_token.is_null() {
                assert!(token.is_none());
                break;
            }
            assert_eq!(
                token.unwrap(),
                unsafe { CStr::from_ptr(c_token) }.to_bytes()
            );
        }
        assert_eq!(actual, expected);
    }
}

fn compare_url(input: &[u8]) {
    let mut expected = input.to_vec();
    expected.push(0);
    let mut actual = expected.clone();
    unsafe {
        reference_url_decode(expected.as_mut_ptr().cast());
    }
    let len = bytes::url_decode(&mut actual).unwrap();
    let expected = unsafe { CStr::from_ptr(expected.as_ptr().cast()) }.to_bytes();
    assert_eq!(&actual[..len], expected, "input={input:?}");
    assert_eq!(actual[len], 0);
}

#[test]
fn url_decoder_matches_c_for_every_escape_and_random_strings() {
    for first in 0..=255u8 {
        for second in 0..=255u8 {
            compare_url(&[b'a', b'%', first, second, b'%', b'2', b'0', b'z']);
        }
    }
    let mut rng = Rng(0x8956237a1);
    let alphabet = b"%0123456789aAbBcCdDeEfFgG +/\x80\xff\0";
    for _ in 0..50_000 {
        let length = rng.below(64);
        let input: Vec<_> = (0..length)
            .map(|_| alphabet[rng.below(alphabet.len())])
            .collect();
        compare_url(&input);
    }
}

fn compare_version(input: &[u8]) {
    let mut terminated = input.to_vec();
    terminated.push(0);
    let expected = unsafe { reference_parse_version(terminated.as_ptr().cast()) };
    assert_eq!(version::parse(input), expected, "input={input:?}");
}

#[test]
fn kext_version_parser_matches_c_for_component_and_boundary_grammar() {
    for major in ["0", "1", "0001", "9999", "10000"] {
        for minor in ["", ".", ".0", ".12", ".9999", ".10000"] {
            for revision in ["", ".", ".0", ".123", ".1234", ".1234.", ".10000"] {
                for stage in ["", "d", "a", "b", "f", "fc", "F"] {
                    for level in ["", "0", "1", "255", "256", "999", "000", "0000"] {
                        for suffix in ["", " ", " ignored", "x", "\x0b", "\0ignored"] {
                            compare_version(
                                format!("{major}{minor}{revision}{stage}{level}{suffix}")
                                    .as_bytes(),
                            );
                        }
                    }
                }
            }
        }
    }
}

#[test]
fn kext_version_parser_matches_c_for_generated_byte_strings() {
    let alphabet = b"0123456789.dabfcx \t\n\r\x0b\0\xff";
    let mut rng = Rng(0x815632a1);
    for _ in 0..100_000 {
        let length = rng.below(32);
        let input: Vec<_> = (0..length)
            .map(|_| alphabet[rng.below(alphabet.len())])
            .collect();
        compare_version(&input);
    }
}

#[test]
fn kext_version_formatter_matches_c_including_entire_output_buffer() {
    let mut rng = Rng(0x167abc83);
    let fixed = [
        -1,
        0,
        i64::MIN,
        i64::MAX,
        version::parse(b"9999.9999.9999f255"),
    ];
    for value in fixed
        .into_iter()
        .chain((0..50_000).map(|_| (rng.next() % 10_001_000_000_000_000) as i64))
    {
        for length in [0, 1, 19, 20, 32] {
            let mut expected = [0xa5; 32];
            let mut actual = expected;
            let success = unsafe {
                reference_format_version(value, expected.as_mut_ptr().cast(), length as u32)
            };
            assert_eq!(
                version::format_into(value, &mut actual[..length]),
                success != 0
            );
            assert_eq!(actual, expected, "version={value}, length={length}");
        }
    }
}

#[repr(C)]
struct Object {
    id: u64,
    link: QueueEntry,
    padding: u32,
    second: QueueEntry,
}
impl Object {
    fn new(id: u64) -> Self {
        Self {
            id,
            link: QueueEntry::detached(),
            padding: 0,
            second: QueueEntry::detached(),
        }
    }
}

unsafe fn collect_links(head: *mut QueueEntry, entries: *mut QueueEntry) -> Vec<usize> {
    let mut result = Vec::new();
    let mut cursor = unsafe { (*head).next };
    let mut previous = head;
    while cursor != head {
        assert!(result.len() < 32, "cycle not ending at head");
        assert_eq!(unsafe { (*cursor).prev }, previous);
        result.push(unsafe { cursor.offset_from(entries) } as usize);
        previous = cursor;
        cursor = unsafe { (*cursor).next };
    }
    assert_eq!(unsafe { (*head).prev }, previous);
    result
}

#[test]
fn linkage_queue_matches_c_over_100000_operations() {
    let mut rust_heads = core::array::from_fn::<_, 2, _>(|_| QueueEntry::detached());
    let mut c_heads = core::array::from_fn::<_, 2, _>(|_| QueueEntry::detached());
    let mut rust_entries = core::array::from_fn::<_, 32, _>(|_| QueueEntry::detached());
    let mut c_entries = core::array::from_fn::<_, 32, _>(|_| QueueEntry::detached());
    // Take raw addresses once. Avoid repeatedly creating exclusive references
    // to objects whose addresses are retained by other queue members.
    let rh = core::ptr::addr_of_mut!(rust_heads).cast::<QueueEntry>();
    let ch = core::ptr::addr_of_mut!(c_heads).cast::<QueueEntry>();
    let re = core::ptr::addr_of_mut!(rust_entries).cast::<QueueEntry>();
    let ce = core::ptr::addr_of_mut!(c_entries).cast::<QueueEntry>();
    let mut owner = [None; 32];
    let mut rng = Rng(0x92267a31);
    unsafe {
        assert_eq!(reference_queue_size(), core::mem::size_of::<QueueEntry>());
        for i in 0..2 {
            queue::initialize(rh.add(i));
            reference_queue_init(ch.add(i));
        }
        for _ in 0..100_000 {
            let index = rng.below(32);
            let h = rng.below(2);
            let rhead = rh.add(h);
            let chead = ch.add(h);
            let rent = re.add(index);
            let cent = ce.add(index);
            match rng.below(8) {
                0 | 1 if owner[index].is_none() => {
                    if rng.below(2) == 0 {
                        linkage::enqueue_head(rhead, rent).unwrap();
                        reference_enqueue_head(chead, cent);
                    } else {
                        linkage::enqueue_tail(rhead, rent).unwrap();
                        reference_enqueue_tail(chead, cent);
                    }
                    owner[index] = Some(h);
                }
                2 if owner[index].is_some() => {
                    linkage::remove(rent).unwrap();
                    reference_remqueue(cent);
                    owner[index] = None;
                }
                3 | 4 => {
                    let front = rng.below(2) == 0;
                    let r = if front {
                        linkage::dequeue_head(rhead)
                    } else {
                        linkage::dequeue_tail(rhead)
                    }
                    .unwrap();
                    let c = if front {
                        reference_dequeue_head(chead)
                    } else {
                        reference_dequeue_tail(chead)
                    };
                    assert_eq!(r.is_null(), c.is_null());
                    if !r.is_null() {
                        let i = r.offset_from(re) as usize;
                        assert_eq!(i, c.offset_from(ce) as usize);
                        owner[i] = None;
                    }
                }
                5 if owner[index].is_some() => {
                    if rng.below(2) == 0 {
                        linkage::requeue_head(rhead, rent).unwrap();
                        reference_requeue_head(chead, cent);
                    } else {
                        linkage::requeue_tail(rhead, rent).unwrap();
                        reference_requeue_tail(chead, cent);
                    }
                    owner[index] = Some(h);
                }
                6 if owner[index].is_none() => {
                    let members = collect_links(rhead, re);
                    let pred = members.get(rng.below(members.len() + 1)).copied();
                    let rp = pred.map_or(rhead, |i| re.add(i));
                    let cp = pred.map_or(chead, |i| ce.add(i));
                    linkage::insert_after(rent, rp).unwrap();
                    reference_insque(cent, cp);
                    owner[index] = Some(h);
                }
                7 if queue::is_empty(rhead) => {
                    let source = 1 - h;
                    linkage::move_queue(rh.add(source), rhead).unwrap();
                    reference_movqueue(ch.add(source), chead);
                    for member in &mut owner {
                        if *member == Some(source) {
                            *member = Some(h);
                        }
                    }
                }
                _ => {}
            }
            for head in 0..2 {
                let rust = collect_links(rh.add(head), re);
                let c = collect_links(ch.add(head), ce);
                assert_eq!(rust, c);
                for &entry in &rust {
                    assert_eq!(owner[entry], Some(head));
                }
            }
            for (i, entry_owner) in owner.iter().enumerate() {
                if entry_owner.is_none() {
                    assert!((*re.add(i)).next.is_null() && (*re.add(i)).prev.is_null());
                    assert!((*ce.add(i)).next.is_null() && (*ce.add(i)).prev.is_null());
                }
            }
        }
    }
}

unsafe fn collect_objects(head: *mut QueueEntry) -> Vec<usize> {
    let mut result = Vec::new();
    let mut cursor = unsafe { (*head).next };
    let mut previous = head;
    while cursor != head {
        assert!(result.len() < 32, "cycle not ending at head");
        let object = unsafe { &*cursor.cast::<Object>() };
        assert_eq!(object.link.prev, previous);
        result.push(object.id as usize);
        previous = cursor;
        cursor = object.link.next;
    }
    assert_eq!(unsafe { (*head).prev }, previous);
    result
}

#[test]
fn element_queue_matches_c_over_100000_operations() {
    let mut rust_heads = core::array::from_fn::<_, 2, _>(|_| QueueEntry::detached());
    let mut c_heads = core::array::from_fn::<_, 2, _>(|_| QueueEntry::detached());
    let mut rust_objects = core::array::from_fn::<_, 32, _>(|i| Object::new(i as u64));
    let mut c_objects = core::array::from_fn::<_, 32, _>(|i| Object::new(i as u64));
    let rh = core::ptr::addr_of_mut!(rust_heads).cast::<QueueEntry>();
    let ch = core::ptr::addr_of_mut!(c_heads).cast::<QueueEntry>();
    let ro = core::ptr::addr_of_mut!(rust_objects).cast::<Object>();
    let co = core::ptr::addr_of_mut!(c_objects).cast::<Object>();
    let mut owner = [None; 32];
    let offset = core::mem::offset_of!(Object, link);
    let mut rng = Rng(0x73165429);
    unsafe {
        assert_eq!(reference_object_size(), core::mem::size_of::<Object>());
        assert_eq!(reference_link_offset(), offset);
        for i in 0..2 {
            queue::initialize(rh.add(i));
            reference_queue_init(ch.add(i));
        }
        for _ in 0..100_000 {
            let index = rng.below(32);
            let h = rng.below(2);
            let rhead = rh.add(h);
            let chead = ch.add(h);
            let object = ro.add(index).cast();
            let cobject = co.add(index);
            match rng.below(9) {
                0 | 1 if owner[index].is_none() => {
                    if rng.below(2) == 0 {
                        elements::enter(rhead, object, offset).unwrap();
                        reference_enter(chead, cobject);
                    } else {
                        elements::enter_first(rhead, object, offset).unwrap();
                        reference_enter_first(chead, cobject);
                    }
                    owner[index] = Some(h);
                }
                2 if owner[index].is_some() => {
                    let old = owner[index].unwrap();
                    elements::remove(rh.add(old), object, offset).unwrap();
                    reference_remove(ch.add(old), cobject);
                    owner[index] = None;
                }
                3 | 4 => {
                    let front = rng.below(2) == 0;
                    let r = if front {
                        elements::remove_first(rhead, offset)
                    } else {
                        elements::remove_last(rhead, offset)
                    }
                    .unwrap();
                    let c = if front {
                        reference_remove_first(chead)
                    } else {
                        reference_remove_last(chead)
                    };
                    assert_eq!(r == rhead, c.cast() == chead);
                    if r != rhead {
                        let i = (*r.cast::<Object>()).id as usize;
                        assert_eq!(i, (*c).id as usize);
                        owner[i] = None;
                    }
                }
                5 | 6 if owner[index].is_none() => {
                    let members = collect_objects(rhead);
                    let pred = members.get(rng.below(members.len() + 1)).copied();
                    let rp = pred.map_or(rhead, |i| ro.add(i).cast());
                    let cp = pred.map_or(chead.cast(), |i| co.add(i));
                    if rng.below(2) == 0 {
                        elements::insert_before(rhead, object, rp, offset).unwrap();
                        reference_insert_before(chead, cobject, cp);
                    } else {
                        elements::insert_after(rhead, object, rp, offset).unwrap();
                        reference_insert_after(chead, cobject, cp);
                    }
                    owner[index] = Some(h);
                }
                op @ (7 | 8) if queue::is_empty(rhead) => {
                    let source = 1 - h;
                    if op == 7 || queue::is_empty(rh.add(source)) {
                        elements::new_head(rh.add(source), rhead, offset).unwrap();
                        reference_new_head(ch.add(source), chead);
                    } else {
                        elements::assign(rhead, rh.add(source), offset).unwrap();
                        reference_assign(chead, ch.add(source));
                    }
                    queue::initialize(rh.add(source));
                    reference_queue_init(ch.add(source));
                    for member in &mut owner {
                        if *member == Some(source) {
                            *member = Some(h);
                        }
                    }
                }
                _ => {}
            }
            for head in 0..2 {
                let rust = collect_objects(rh.add(head));
                let c = collect_objects(ch.add(head));
                assert_eq!(rust, c);
                for &entry in &rust {
                    assert_eq!(owner[entry], Some(head));
                }
            }
            for (i, entry_owner) in owner.iter().enumerate() {
                if entry_owner.is_none() {
                    assert!((*ro.add(i)).link.next.is_null() && (*ro.add(i)).link.prev.is_null());
                    assert!((*co.add(i)).link.next.is_null() && (*co.add(i)).link.prev.is_null());
                }
            }
        }
    }
}
