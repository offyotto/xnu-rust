//! Opaque synchronous native ABI. No Rust reference into live vnode storage.
use crate::{State, Vnode};
use core::{ffi::c_void, mem::MaybeUninit};

#[repr(C)]
pub struct Hooks {
    pub read: unsafe extern "C" fn(*mut c_void, *mut State),
    pub owner: unsafe extern "C" fn(*mut c_void) -> i32,
    pub unmounting: unsafe extern "C" fn(*mut c_void) -> i32,
    pub istty: unsafe extern "C" fn(*mut c_void) -> i32,
    pub set_iocount: unsafe extern "C" fn(*mut c_void, i32),
    pub set_references: unsafe extern "C" fn(*mut c_void, u32),
    pub update_lflag: unsafe extern "C" fn(*mut c_void, u32, u32),
    pub lock_convert: unsafe extern "C" fn(*mut c_void),
    pub sleep: unsafe extern "C" fn(*mut c_void, u32, u32) -> i32,
    pub list_remove: unsafe extern "C" fn(*mut c_void),
    pub trace: unsafe extern "C" fn(*mut c_void, i32),
    pub wakeup: unsafe extern "C" fn(*mut c_void),
    pub inactive_unlock: unsafe extern "C" fn(*mut c_void),
    pub inactive: unsafe extern "C" fn(*mut c_void, *mut c_void),
    pub lock_spin: unsafe extern "C" fn(*mut c_void),
    pub reclaim: unsafe extern "C" fn(*mut c_void),
    pub async_add: unsafe extern "C" fn(*mut c_void),
    pub list_add: unsafe extern "C" fn(*mut c_void),
}
const _: () = {
    use core::mem::{offset_of, size_of};
    assert!(size_of::<State>() == 28);
    assert!(offset_of!(State, references) == 20);
    assert!(offset_of!(State, deadfs) == 24);
    assert!(size_of::<Hooks>() == 18 * size_of::<usize>());
    assert!(offset_of!(Hooks, list_add) == 17 * size_of::<usize>());
};

struct Kernel<'a> {
    hooks: &'a Hooks,
    vnode: *mut c_void,
    context: *mut c_void,
}

macro_rules! unary_void {
    ($($name:ident),* $(,)?) => {$(
        fn $name(&mut self) {
            // SAFETY: immutable native table and opaque live handle guaranteed
            // by the exported ABI. This forwards one original kernel service.
            unsafe { (self.hooks.$name)(self.vnode) }
        }
    )*};
}
macro_rules! predicate {
    ($($name:ident),* $(,)?) => {$(
        fn $name(&mut self) -> bool {
            // SAFETY: the unsafe export caller keeps the immutable Hooks table and
            // vnode/context live under the documented vnode-lock/iocount protocol;
            // C callbacks retain layout/locking authority and cannot unwind.
            unsafe { (self.hooks.$name)(self.vnode) != 0 }
        }
    )*};
}
impl Vnode for Kernel<'_> {
    fn read(&mut self) -> State {
        let mut state = MaybeUninit::uninit();
        // SAFETY: C initializes every scalar, cannot retain this local pointer,
        // and reads only under its original vnode lock. No shared C borrow.
        unsafe {
            (self.hooks.read)(self.vnode, state.as_mut_ptr());
            state.assume_init()
        }
    }
    predicate!(owner, unmounting, istty);
    unary_void!(
        lock_convert,
        list_remove,
        wakeup,
        inactive_unlock,
        lock_spin,
        reclaim,
        async_add,
        list_add
    );
    fn set_iocount(&mut self, count: i32) {
        // SAFETY: the unsafe export caller keeps the immutable Hooks table and
        // vnode/context live under the documented vnode-lock/iocount protocol;
        // C callbacks retain layout/locking authority and cannot unwind.
        unsafe { (self.hooks.set_iocount)(self.vnode, count) }
    }
    fn set_references(&mut self, references: u32) {
        // SAFETY: algorithm produces exactly the native uint8_t range.
        unsafe { (self.hooks.set_references)(self.vnode, references) }
    }
    fn update_lflag(&mut self, set: u32, clear: u32) {
        // SAFETY: only documented native local flags under the same vnode lock.
        unsafe { (self.hooks.update_lflag)(self.vnode, set, clear) }
    }
    fn sleep(&mut self, terminate: bool, interruptible: bool) -> i32 {
        // SAFETY: native msleep drops/reacquires the caller's same mutex and
        // channel. Rust retains no snapshot borrow across this call.
        unsafe { (self.hooks.sleep)(self.vnode, terminate.into(), interruptible.into()) }
    }
    fn trace(&mut self, delta: i32) {
        // SAFETY: native CONFIG_IOCOUNT_TRACE selection, delta is +/-1.
        unsafe { (self.hooks.trace)(self.vnode, delta) }
    }
    fn inactive(&mut self) {
        // SAFETY: C supplied the original hoisted VFS context. The existing
        // iocount and lifetime hold cover this call made without the vnode lock.
        unsafe { (self.hooks.inactive)(self.vnode, self.context) }
    }
}

/// # Safety
/// `hooks` points to an immutable valid Hooks table for the whole call; `vnode`
/// is a live vnode protected by the caller's original lifetime contract and
/// vnode mutex. Callbacks implement the documented native operations, may not
/// unwind into Rust or retain call-local pointers. Native sleep/inactive may
/// unlock only as in the original API. No guessed vnode layout is accepted.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vnode_get_locked(hooks: *const Hooks, vnode: *mut c_void) -> i32 {
    // SAFETY: the immutable table is guaranteed by the caller.
    crate::get_locked(&mut Kernel {
        // SAFETY: the unsafe export caller guarantees hooks points to a live
        // immutable aligned callback table with the declared C ABI for the call;
        // only that table is borrowed, not native object storage, and callbacks
        // cannot invalidate it or unwind into Rust.
        hooks: unsafe { &*hooks },
        vnode,
        context: core::ptr::null_mut(),
    })
}

/// # Safety
/// Same requirements as xnu_rust_vnode_get_locked. `vid` and flags have the
/// original vget/vnode_getiocount meaning; C retains unmount/owner identity.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vnode_getiocount(
    hooks: *const Hooks,
    vnode: *mut c_void,
    vid: u32,
    flags: u32,
) -> i32 {
    // SAFETY: the immutable table is guaranteed by the caller.
    crate::get_iocount(
        &mut Kernel {
            // SAFETY: the unsafe export caller guarantees hooks points to a live
            // immutable aligned callback table with the declared C ABI for the call;
            // only that table is borrowed, not native object storage, and callbacks
            // cannot invalidate it or unwind into Rust.
            hooks: unsafe { &*hooks },
            vnode,
            context: core::ptr::null_mut(),
        },
        vid,
        flags,
    )
}

/// # Safety
/// Same native lifetime, held mutex and callback requirements as get_locked.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vnode_dropiocount(
    hooks: *const Hooks,
    vnode: *mut c_void,
) -> i32 {
    // SAFETY: the immutable table is guaranteed by the caller.
    crate::drop_iocount(&mut Kernel {
        // SAFETY: the unsafe export caller guarantees hooks points to a live
        // immutable aligned callback table with the declared C ABI for the call;
        // only that table is borrowed, not native object storage, and callbacks
        // cannot invalidate it or unwind into Rust.
        hooks: unsafe { &*hooks },
        vnode,
        context: core::ptr::null_mut(),
    })
}

/// # Safety
/// Same requirements as get_locked. `context` is the original live VFS context
/// hoisted by C before this call; caller preserves the lifetime hold through
/// inactive/reclaim. Pager calls set from_pager to prevent self-deadlock.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rust_vnode_put_locked(
    hooks: *const Hooks,
    vnode: *mut c_void,
    from_pager: u32,
    context: *mut c_void,
) -> i32 {
    // SAFETY: the immutable table is guaranteed by the caller.
    crate::put_locked(
        &mut Kernel {
            // SAFETY: the unsafe export caller guarantees hooks points to a live
            // immutable aligned callback table with the declared C ABI for the call;
            // only that table is borrowed, not native object storage, and callbacks
            // cannot invalidate it or unwind into Rust.
            hooks: unsafe { &*hooks },
            vnode,
            context,
        },
        from_pager != 0,
    )
}

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
