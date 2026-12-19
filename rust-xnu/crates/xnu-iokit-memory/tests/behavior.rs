use core::ffi::c_void;
use xnu_iokit_memory::*;

#[derive(Default)]
struct Context {
    events: Vec<(u32, u32, u64)>,
    n: u32,
    error: u32,
    active: u32,
    memory: usize,
    walk: i32,
    unmap: i32,
    mapped: bool,
}
unsafe fn ctx<'a>(p: *mut c_void) -> &'a mut Context {
    unsafe { &mut *p.cast() }
}
unsafe extern "C" fn prepare(p: *mut c_void, i: u32, d: u32) -> i32 {
    let c = unsafe { ctx(p) };
    c.events.push((1, i, d as u64));
    if i == c.error {
        -7
    } else {
        0
    }
}
unsafe extern "C" fn complete(p: *mut c_void, i: u32, d: u32) -> i32 {
    let c = unsafe { ctx(p) };
    c.events.push((2, i, d as u64));
    if i == c.error {
        -8
    } else {
        0
    }
}
unsafe extern "C" fn length(p: *mut c_void, i: u32) -> u64 {
    unsafe { ctx(p) }.events.push((3, i, 0));
    [0, 7, 9][i as usize]
}
unsafe extern "C" fn segment(p: *mut c_void, i: u32, off: u64, len: *mut u64, opts: u32) -> u64 {
    let c = unsafe { ctx(p) };
    c.events.push((4, i, off));
    if !len.is_null() {
        unsafe { len.write(100) }
    };
    opts as u64
}
unsafe extern "C" fn purge(p: *mut c_void, i: u32, new: u32, old: *mut u32) -> i32 {
    unsafe { ctx(p) }.events.push((5, i, new as u64));
    unsafe { old.write([3, 4, 2][i as usize]) };
    0
}
unsafe extern "C" fn owner(p: *mut c_void, i: u32, _owner: *mut c_void, tag: i32, opt: u32) -> i32 {
    unsafe { ctx(p) }
        .events
        .push((6, i, ((tag as u32 as u64) << 32) | opt as u64));
    if i == 1 {
        -9
    } else {
        0
    }
}
unsafe extern "C" fn pages(p: *mut c_void, i: u32, r: *mut u64, d: *mut u64, s: *mut u64) -> i32 {
    unsafe { ctx(p) }.events.push((7, i, 0));
    unsafe {
        r.write(u64::MAX);
        d.write(10);
        s.write(20)
    };
    0
}
unsafe extern "C" fn preparation(p: *mut c_void, i: u32) -> u64 {
    unsafe { ctx(p) }.events.push((8, i, 0));
    [42, 0, 1][i as usize]
}
const MULTI: MultiOps = MultiOps {
    prepare,
    complete,
    length,
    segment,
    purgeable: purge,
    ownership: owner,
    page_counts: pages,
    preparation_id: preparation,
};
#[test]
fn prepare_rollback_and_last_completion_error() {
    let mut c = Context {
        error: 2,
        ..Default::default()
    };
    let p = (&mut c as *mut Context).cast();
    unsafe { assert_eq!(xnu_iokit_multi_prepare(p, 4, 3, &MULTI), -7) };
    assert_eq!(
        c.events,
        [(1, 0, 3), (1, 1, 3), (1, 2, 3), (2, 0, 3), (2, 1, 3)]
    );
    c.events.clear();
    unsafe { assert_eq!(xnu_iokit_multi_complete(p, 4, 1, &MULTI), -8) };
    assert_eq!(c.events, [(2, 0, 1), (2, 1, 1), (2, 2, 1), (2, 3, 1)]);
    c.events.clear();
    unsafe {
        assert_eq!(
            xnu_iokit_multi_prepare(p, 0, 0, &MULTI),
            0xe00002c9u32 as i32
        )
    };
    assert!(c.events.is_empty());
}
#[test]
fn segment_boundaries_and_zero_child_lengths() {
    let mut c = Context::default();
    let p = (&mut c as *mut Context).cast();
    let mut len = 99;
    unsafe {
        assert_eq!(
            xnu_iokit_multi_segment(p, 3, 7, &mut len, 0x1234, &MULTI),
            0x1234
        )
    };
    assert_eq!(len, 100);
    assert_eq!(
        c.events,
        [
            (3, 0, 0),
            (3, 0, 0),
            (3, 1, 0),
            (3, 1, 0),
            (3, 2, 0),
            (4, 2, 0)
        ]
    );
    c.events.clear();
    unsafe { assert_eq!(xnu_iokit_multi_segment(p, 3, 16, &mut len, 1, &MULTI), 0) };
    assert_eq!(len, 0);
}
unsafe extern "C" fn sub_segment(p: *mut c_void, off: u64, len: *mut u64, opts: u32) -> u64 {
    unsafe { segment(p, 0, off, len, opts) }
}
#[test]
fn subrange_optional_output_clipping_and_native_wrap() {
    let mut c = Context::default();
    let p = (&mut c as *mut Context).cast();
    let mut len = 77;
    unsafe {
        assert_eq!(
            xnu_iokit_sub_segment(p, u64::MAX - 1, 9, 3, &mut len, 12, sub_segment),
            12
        )
    };
    assert_eq!(len, 6);
    assert_eq!(c.events, [(4, 0, 1)]);
    unsafe {
        assert_eq!(
            xnu_iokit_sub_segment(p, 0, 9, 4, &mut len, 0, sub_segment),
            0
        )
    };
    assert_eq!(len, 0);
    c.events.clear();
    unsafe {
        assert_eq!(
            xnu_iokit_sub_segment(p, 0, 9, 9, &mut len, 12, sub_segment),
            0
        )
    };
    assert_eq!(len, 0);
    assert!(c.events.is_empty());
}
#[test]
fn aggregate_errors_dominance_output_aliases_and_preparation_order() {
    let mut c = Context::default();
    let p = (&mut c as *mut Context).cast();
    let mut old = 99;
    unsafe { assert_eq!(xnu_iokit_multi_purgeable(p, 3, 2, &mut old, &MULTI), 0) };
    assert_eq!(old, 4);
    unsafe {
        assert_eq!(
            xnu_iokit_multi_ownership(p, 3, core::ptr::null_mut(), -1, 2, &MULTI),
            -9
        )
    };
    let mut out = 99u64;
    let q = &mut out as *mut u64;
    unsafe { assert_eq!(xnu_iokit_multi_page_counts(p, 2, q, q, q, &MULTI), 0) };
    assert_eq!(out, 40);
    c.events.clear();
    unsafe { assert_eq!(xnu_iokit_multi_preparation(p, 3, &MULTI), 0) };
    assert_eq!(c.events, [(8, 0, 0), (8, 1, 0)]);
}
unsafe extern "C" fn active(p: *mut c_void) -> u32 {
    unsafe { ctx(p) }.active
}
unsafe extern "C" fn decrement(p: *mut c_void) -> u32 {
    let c = unsafe { ctx(p) };
    c.active -= 1;
    c.events.push((9, c.active, 0));
    c.active
}
unsafe extern "C" fn capture(p: *mut c_void) {
    unsafe { ctx(p) }.events.push((10, 0, 0));
}
unsafe extern "C" fn yes(_: *mut c_void) -> u32 {
    1
}
unsafe extern "C" fn no(_: *mut c_void) -> u32 {
    0
}
unsafe extern "C" fn flush(p: *mut c_void) {
    unsafe { ctx(p) }.events.push((11, 0, 0));
}
unsafe extern "C" fn walk(p: *mut c_void, op: u32) -> i32 {
    let c = unsafe { ctx(p) };
    c.events.push((12, op, 0));
    c.walk
}
unsafe extern "C" fn mapped(p: *mut c_void) -> u32 {
    unsafe { ctx(p) }.mapped as u32
}
unsafe extern "C" fn unmap(p: *mut c_void) -> i32 {
    let c = unsafe { ctx(p) };
    c.events.push((13, 0, 0));
    c.mapped = false;
    c.unmap
}
unsafe extern "C" fn finish(p: *mut c_void) {
    unsafe { ctx(p) }.events.push((14, 0, 0));
}
const DMA_COMPLETE: DmaCompleteOps = DmaCompleteOps {
    active,
    decrement,
    capture_copy: capture,
    noncoherent: yes,
    flush,
    cursor: no,
    walk,
    mapped,
    unmap,
    finish,
};
#[test]
fn nested_completion_and_unmap_error_precedence() {
    let mut c = Context {
        active: 2,
        walk: -7,
        unmap: -8,
        mapped: true,
        ..Default::default()
    };
    let p = (&mut c as *mut Context).cast();
    unsafe { assert_eq!(xnu_iokit_dma_complete(p, 1, 1, &DMA_COMPLETE), 0) };
    assert_eq!(c.events, [(9, 1, 0)]);
    c.events.clear();
    unsafe { assert_eq!(xnu_iokit_dma_complete(p, 1, 1, &DMA_COMPLETE), -8) };
    assert_eq!(
        c.events,
        [
            (9, 0, 0),
            (10, 0, 0),
            (11, 0, 0),
            (12, 0x41, 0),
            (13, 0, 0),
            (14, 0, 0)
        ]
    );
    c.events.clear();
    unsafe {
        assert_eq!(
            xnu_iokit_dma_complete(p, 1, 1, &DMA_COMPLETE),
            0xe00002d8u32 as i32
        )
    };
    assert!(c.events.is_empty());
}
unsafe extern "C" fn memory(p: *mut c_void) -> *const c_void {
    unsafe { ctx(p) }.memory as *const c_void
}
unsafe extern "C" fn complete_dma(p: *mut c_void) -> i32 {
    unsafe { xnu_iokit_dma_complete(p, 1, 1, &DMA_COMPLETE) }
}
unsafe extern "C" fn has_memory(p: *mut c_void) -> u32 {
    u32::from(unsafe { ctx(p) }.memory != 0)
}
unsafe extern "C" fn release(p: *mut c_void) {
    let c = unsafe { ctx(p) };
    c.events.push((15, 0, c.memory as u64));
    c.memory = 0;
}
const DMA_CLEAR: DmaClearOps = DmaClearOps {
    active,
    has_memory,
    complete: complete_dma,
    release_memory: release,
};
unsafe extern "C" fn clear(p: *mut c_void) -> i32 {
    unsafe { xnu_iokit_dma_clear(p, 1, &DMA_CLEAR) }
}
unsafe extern "C" fn install(p: *mut c_void, m: *const c_void) -> i32 {
    let c = unsafe { ctx(p) };
    c.memory = m as usize;
    c.events.push((16, 0, c.memory as u64));
    0
}
unsafe extern "C" fn prepare_dma(p: *mut c_void) -> i32 {
    let c = unsafe { ctx(p) };
    c.active += 1;
    c.n += 1;
    -9
}
const DMA_SET: DmaSetOps = DmaSetOps {
    memory,
    active,
    complete: complete_dma,
    clear,
    install,
    prepare: prepare_dma,
};
#[test]
fn failed_prepare_unwinds_and_busy_retarget_is_unchanged() {
    let mut c = Context {
        memory: 8,
        active: 1,
        ..Default::default()
    };
    let p = (&mut c as *mut Context).cast();
    unsafe {
        assert_eq!(
            xnu_iokit_dma_set(p, 16usize as *const c_void, 1, &DMA_SET),
            0xe00002d5u32 as i32
        )
    };
    assert!(c.events.is_empty());
    assert_eq!(c.memory, 8);
    unsafe { assert_eq!(xnu_iokit_dma_clear(p, 0, &DMA_CLEAR), 0xe00002d8u32 as i32) };
    c.active = 0;
    unsafe {
        assert_eq!(
            xnu_iokit_dma_set(p, 16usize as *const c_void, 1, &DMA_SET),
            -9
        )
    };
    assert_eq!((c.memory, c.active, c.n), (0, 0, 1));
    assert_eq!(
        c.events,
        [
            (15, 0, 8),
            (16, 0, 16),
            (9, 0, 0),
            (10, 0, 0),
            (11, 0, 0),
            (12, 0x41, 0),
            (14, 0, 0),
            (15, 0, 16)
        ]
    );
}
