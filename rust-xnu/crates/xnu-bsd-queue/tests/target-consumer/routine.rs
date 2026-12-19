//! Monomorphized, allocation-free consumer for real target-code generation.
use core::{mem::offset_of, ptr};
use xnu_bsd_queue::{circleq, legacy, list, slist, stailq, tailq, *};

#[repr(C)]
pub struct Work {
    s: SingleEntry<Work>,
    st: SingleEntry<Work>,
    l: ListEntry<Work>,
    t: TailEntry<Work>,
    c: CircleEntry<Work>,
}
impl Work {
    pub const fn new() -> Self {
        Self {
            s: SingleEntry::new(),
            st: SingleEntry::new(),
            l: ListEntry::new(),
            t: TailEntry::new(),
            c: CircleEntry::new(),
        }
    }
}
macro_rules! adapter {
    ($name:ident,$kind:ident,$field:ident) => {
        struct $name;
        // SAFETY: the offset names the required initialized embedded entry.
        unsafe impl $kind for $name {
            type Node = Work;
            const OFFSET: usize = offset_of!(Work, $field);
        }
    };
}
adapter!(S, SingleAdapter, s);
adapter!(St, SingleAdapter, st);
adapter!(L, ListAdapter, l);
adapter!(T, TailAdapter, t);
adapter!(C, CircleAdapter, c);

unsafe fn exercise(a: *mut Work, b: *mut Work) -> Result<(), LinkError> {
    unsafe {
        let mut s = slist::Head::new();
        let sh = &raw mut s;
        slist::insert_head::<S>(sh, a);
        slist::insert_after::<S>(a, b);
        slist::remove::<S>(sh, b)?;
        slist::remove::<S>(sh, a)?;
        let mut st0 = stailq::Head::uninitialized();
        let mut st1 = stailq::Head::uninitialized();
        let sth0 = &raw mut st0;
        let sth1 = &raw mut st1;
        stailq::init(sth0);
        stailq::init(sth1);
        stailq::insert_head::<St>(sth0, a);
        stailq::insert_tail::<St>(sth1, b);
        stailq::concat(sth0, sth1)?;
        stailq::swap(sth0, sth1);
        stailq::remove::<St>(sth1, a)?;
        stailq::remove::<St>(sth1, b)?;
        let mut l0 = list::Head::new();
        let mut l1 = list::Head::new();
        let lh0 = &raw mut l0;
        let lh1 = &raw mut l1;
        list::insert_head::<L>(lh0, a)?;
        list::insert_before::<L>(a, b)?;
        list::swap::<L>(lh0, lh1);
        list::remove::<L>(a)?;
        list::remove::<L>(b)?;
        let mut t0 = tailq::Head::uninitialized();
        let mut t1 = tailq::Head::uninitialized();
        let th0 = &raw mut t0;
        let th1 = &raw mut t1;
        tailq::init(th0);
        tailq::init(th1);
        tailq::insert_tail::<T>(th0, a);
        tailq::insert_before::<T>(a, b)?;
        tailq::concat::<T>(th1, th0)?;
        tailq::swap::<T>(th0, th1);
        let mut cursor = tailq::Cursor::<T>::new(th0, true);
        while let Some(node) = cursor.advance() {
            tailq::remove::<T>(th0, node)?;
        }
        let mut c = circleq::Head::uninitialized();
        let ch = &raw mut c;
        circleq::init(ch);
        circleq::insert_tail::<C>(ch, a);
        circleq::insert_before::<C>(ch, a, b)?;
        circleq::remove::<C>(ch, a)?;
        circleq::remove::<C>(ch, b)?;
        let mut old = legacy::QueHead::uninitialized();
        let mut node = legacy::QueHead::uninitialized();
        let oh = &raw mut old;
        let n = &raw mut node;
        legacy::init(oh);
        legacy::insert_after(oh, n)?;
        legacy::remove(n)?;
        // Detached release-mode fields may point to local heads that are about
        // to expire. Clearing them makes this fixture reusable and self-contained.
        ptr::write(a, Work::new());
        ptr::write(b, Work::new());
        Ok(())
    }
}
/// Exercise independent queue memberships without an allocator/runtime.
/// # Safety
/// A and b point to distinct, live, aligned initialized Work objects, exclusively
/// accessible for this call and detached from all queues. They remain stationary.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_bsd_queue_target_consumer(a: *mut Work, b: *mut Work) -> i32 {
    unsafe {
        match exercise(a, b) {
            Ok(()) => 0,
            Err(_) => -1,
        }
    }
}
