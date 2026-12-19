// Derived from Apple XNU vfs_subr.c; original notices retained in ../NOTICE.
#![no_std]

#[cfg(feature = "ffi")]
pub mod ffi;

pub const ENOENT: i32 = 2;
pub const ENODEV: i32 = 19;
pub const OVERFLOW: i32 = -1;
pub const PUT_UNDERFLOW: i32 = -2;
pub const DROP_UNDERFLOW: i32 = -3;

const VL_SUSPENDED: u32 = 0x0001;
const VL_DRAIN: u32 = 0x0002;
const VL_TERMINATE: u32 = 0x0004;
const VL_TERMWANT: u32 = 0x0008;
const VL_DEAD: u32 = 0x0010;
const VL_MARKTERM: u32 = 0x0020;
const VL_NEEDINACTIVE: u32 = 0x0080;
const VISDIRTY: u32 = 0x0400_0000;
const VNODE_WITHID: u32 = 0x08;
const VNODE_NODEAD: u32 = 0x20;
const VNODE_NOSUSPEND: u32 = 0x40;
const VNODE_ALWAYS: u32 = 0x400;
const VNODE_DRAINO: u32 = 0x800;
const VNODE_PAGER: u32 = 0x1000;
const VNODE_NOBLOCK: u32 = 0x2000;
const BLOCKING: u32 = VL_SUSPENDED | VL_DRAIN | VL_TERMINATE;

/// A scalar snapshot taken with the caller's vnode lock held. Never a vnode
/// layout or a borrowed view. Refresh after a sleep or unlocked operation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[repr(C)]
pub struct State {
    pub iocount: i32,
    pub usecount: i32,
    pub lflag: u32,
    pub flag: u32,
    pub vid: u32,
    pub references: u32,
    pub deadfs: u32,
}

/// Native services for one held vnode. Implementors retain the existing C
/// lifetime/lock contracts; Rust performs no allocator or locking substitution.
pub trait Vnode {
    fn read(&mut self) -> State;
    fn owner(&mut self) -> bool;
    fn unmounting(&mut self) -> bool;
    fn istty(&mut self) -> bool;
    fn set_iocount(&mut self, count: i32);
    fn set_references(&mut self, references: u32);
    fn update_lflag(&mut self, set: u32, clear: u32);
    fn lock_convert(&mut self);
    fn sleep(&mut self, terminate: bool, interruptible: bool) -> i32;
    fn list_remove(&mut self);
    fn trace(&mut self, delta: i32);
    fn wakeup(&mut self);
    fn inactive_unlock(&mut self);
    fn inactive(&mut self);
    fn lock_spin(&mut self);
    fn reclaim(&mut self);
    fn async_add(&mut self);
    fn list_add(&mut self);
}

/// vnode_get_locked, including the original checked-overflow update order.
pub fn get_locked(v: &mut impl Vnode) -> i32 {
    let state = v.read();
    if state.iocount == 0 && state.lflag & (VL_TERMINATE | VL_DEAD) != 0 {
        return ENOENT;
    }
    let (count, overflow) = state.iocount.overflowing_add(1);
    v.set_iocount(count);
    if overflow {
        return OVERFLOW;
    }
    v.trace(1);
    0
}

/// vnode_getiocount control flow, entered and returned with the vnode lock held.
/// The native sleep service releases/reacquires that same mutex. Only the
/// termination wait propagates a sleep error, matching the pinned C contract.
pub fn get_iocount(v: &mut impl Vnode, vid: u32, flags: u32) -> i32 {
    loop {
        let state = v.read();
        if flags & VNODE_NODEAD != 0 && state.lflag & VL_DEAD != 0 && state.deadfs != 0 {
            return ENOENT;
        }
        if state.lflag & BLOCKING == 0 {
            break;
        }
        if flags & VNODE_NOSUSPEND != 0 && state.lflag & VL_SUSPENDED != 0 {
            return ENOENT;
        }
        if v.owner() || flags & VNODE_ALWAYS != 0 {
            break;
        }
        if flags & VNODE_NOBLOCK != 0 {
            return ENOENT;
        }
        let mut interruptible = false;
        if state.lflag & VL_DRAIN != 0 {
            if flags & VNODE_DRAINO != 0 {
                break;
            }
            if flags & VNODE_WITHID != 0 && v.unmounting() {
                return ENODEV;
            }
            interruptible = v.istty();
        }
        v.lock_convert();
        // lock_convert does not release the mutex, but reread lflag as C does.
        if v.read().lflag & VL_TERMINATE != 0 {
            v.update_lflag(VL_TERMWANT, 0);
            let error = v.sleep(true, interruptible);
            if error != 0 {
                return error;
            }
        } else {
            let _ = v.sleep(false, false);
        }
        // No pre-sleep snapshot survives the next iteration.
    }
    let state = v.read();
    if flags & VNODE_WITHID != 0 && vid != state.vid {
        return ENOENT;
    }
    if flags & VNODE_PAGER == 0 {
        // v_references is uint8_t in the pinned native vnode. C's preincrement
        // wraps at 255 before threshold comparison; do not widen that behavior.
        let references = u32::from((state.references as u8).wrapping_add(1));
        v.set_references(references);
        if references >= 25 || state.flag & VISDIRTY != 0 && references >= 6 {
            v.set_references(0);
            v.list_remove();
        }
    }
    // The original getiocount has no overflow guard (unlike get_locked).
    // Defined C inputs are preserved; no new recoverable errno is invented.
    let count = v.read().iocount.wrapping_add(1);
    v.set_iocount(count);
    v.trace(1);
    0
}

/// Drop a held IO count and wake drain/suspend waiters on the original channel.
pub fn drop_iocount(v: &mut impl Vnode) -> i32 {
    let state = v.read();
    if state.iocount < 1 {
        return DROP_UNDERFLOW;
    }
    let count = state.iocount - 1;
    v.set_iocount(count);
    v.trace(-1);
    let state = v.read();
    if state.lflag & (VL_DRAIN | VL_SUSPENDED) != 0 && state.iocount <= 1 {
        v.wakeup();
    }
    0
}

/// Last-IO-count lifecycle. Caller hoists the original VFS context, validates
/// the mutex and owns the vnode lifetime hold. Inactive may permit concurrent
/// state changes, so reacquire and retry rather than reclaim a stale snapshot.
pub fn put_locked(v: &mut impl Vnode, from_pager: bool) -> i32 {
    loop {
        let state = v.read();
        if state.iocount < 1 {
            return PUT_UNDERFLOW;
        }
        if state.usecount > 0 || state.iocount > 1 {
            return drop_iocount(v);
        }
        if state.lflag & (VL_DEAD | VL_NEEDINACTIVE) == VL_NEEDINACTIVE {
            v.update_lflag(0, VL_NEEDINACTIVE);
            v.inactive_unlock();
            v.inactive();
            v.lock_spin();
            continue;
        }
        v.update_lflag(0, VL_NEEDINACTIVE);
        v.lock_convert();
        if v.read().lflag & (VL_MARKTERM | VL_TERMINATE | VL_DEAD) == VL_MARKTERM {
            if from_pager {
                v.async_add();
            } else {
                v.reclaim();
            }
        }
        let result = drop_iocount(v);
        if result != 0 {
            return result;
        }
        v.list_add();
        return 0;
    }
}
