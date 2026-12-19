//! Process transition lock state machine from bsd/kern/kern_proc.c.
use core::ffi::{c_int, c_void};

type Proc = *mut c_void;

/// Immutable, trusted kernel service table. Each callback has the same locking
/// and lifetime preconditions as the C operation it wraps.
#[repr(C)]
pub struct TransitionOps {
    pub lock: unsafe extern "C" fn(Proc),
    pub unlock: unsafe extern "C" fn(Proc),
    pub flags: unsafe extern "C" fn(Proc) -> u32,
    pub update_flags: unsafe extern "C" fn(Proc, u32, u32),
    pub set_holder: unsafe extern "C" fn(Proc, *mut c_void),
    pub current_thread: unsafe extern "C" fn() -> *mut c_void,
    pub is_current_proc: unsafe extern "C" fn(Proc) -> c_int,
    pub assert_holder: unsafe extern "C" fn(Proc),
    pub sleep: unsafe extern "C" fn(Proc),
    pub wake: unsafe extern "C" fn(Proc),
    pub in_transit: u32,
    pub committed: u32,
    pub waiter: u32,
    pub deadlock: c_int,
}

/// Start a transition, preserving the caller's process-lock ownership.
///
/// # Safety
/// `p` must be a live process throughout the call, including sleeps. `ops` must
/// point to the immutable native service table. If `locked != 0`, the caller
/// owns the process lock. Native sleep must drop/reacquire that same lock and
/// may mutate flags; no field borrow or cached flag is retained across sleep.
#[no_mangle]
pub unsafe extern "C" fn xnu_rust_proc_transstart(
    p: Proc,
    locked: c_int,
    non_blocking: c_int,
    ops: *const TransitionOps,
) -> c_int {
    // SAFETY: all accesses are through the caller's trusted native operations;
    // the sole Rust reference is the immutable table, not the process storage.
    unsafe {
        let o = &*ops;
        if locked == 0 {
            (o.lock)(p);
        }
        while (o.flags)(p) & o.in_transit == o.in_transit {
            if (o.flags)(p) & o.committed == o.committed || non_blocking != 0 {
                if locked == 0 {
                    (o.unlock)(p);
                }
                return o.deadlock;
            }
            (o.update_flags)(p, 0, o.waiter);
            (o.sleep)(p);
        }
        (o.update_flags)(p, 0, o.in_transit);
        (o.set_holder)(p, (o.current_thread)());
        if locked == 0 {
            (o.unlock)(p);
        }
        0
    }
}

/// Commit a transition and wake contenders, which must then see EDEADLK.
///
/// # Safety
/// Same requirements as `xnu_rust_proc_transstart`. The process must already
/// be in transition with the current native thread as holder. The C assertion
/// callback retains DEVELOPMENT/DEBUG assertion policy; Rust does not replace it.
#[no_mangle]
pub unsafe extern "C" fn xnu_rust_proc_transcommit(
    p: Proc,
    locked: c_int,
    ops: *const TransitionOps,
) {
    // SAFETY: the unsafe boundary caller keeps the process and immutable ops
    // table live; native process-lock ownership is established by locked or
    // the lock callback. Callbacks preserve that lock across sleep/wake and
    // cannot invalidate the table; no Rust process borrow crosses a sleep.
    unsafe {
        let o = &*ops;
        if locked == 0 {
            (o.lock)(p);
        }
        (o.assert_holder)(p);
        (o.update_flags)(p, 0, o.committed);
        wake_waiters(p, o);
        if locked == 0 {
            (o.unlock)(p);
        }
    }
}

/// End a transition, clear its holder, and wake contenders after flag updates.
///
/// # Safety
/// Same process/table/lock requirements as `xnu_rust_proc_transstart`.
#[no_mangle]
pub unsafe extern "C" fn xnu_rust_proc_transend(p: Proc, locked: c_int, ops: *const TransitionOps) {
    // SAFETY: the unsafe boundary caller keeps the process and immutable ops
    // table live; native process-lock ownership is established by locked or
    // the lock callback. Callbacks preserve that lock across sleep/wake and
    // cannot invalidate the table; no Rust process borrow crosses a sleep.
    unsafe {
        let o = &*ops;
        if locked == 0 {
            (o.lock)(p);
        }
        (o.update_flags)(p, o.in_transit | o.committed, 0);
        (o.set_holder)(p, core::ptr::null_mut());
        wake_waiters(p, o);
        if locked == 0 {
            (o.unlock)(p);
        }
    }
}

unsafe fn wake_waiters(p: Proc, o: &TransitionOps) {
    // SAFETY: the unsafe boundary caller keeps the process and immutable ops
    // table live; native process-lock ownership is established by locked or
    // the lock callback. Callbacks preserve that lock across sleep/wake and
    // cannot invalidate the table; no Rust process borrow crosses a sleep.
    unsafe {
        if (o.flags)(p) & o.waiter == o.waiter {
            (o.update_flags)(p, o.waiter, 0);
            (o.wake)(p);
        }
    }
}

/// Wait for a transition, rejecting a committed transition on current_proc.
///
/// # Safety
/// Same process/table/lock/sleep requirements as `xnu_rust_proc_transstart`.
#[no_mangle]
pub unsafe extern "C" fn xnu_rust_proc_transwait(
    p: Proc,
    locked: c_int,
    ops: *const TransitionOps,
) -> c_int {
    // SAFETY: the unsafe boundary caller keeps the process and immutable ops
    // table live; native process-lock ownership is established by locked or
    // the lock callback. Callbacks preserve that lock across sleep/wake and
    // cannot invalidate the table; no Rust process borrow crosses a sleep.
    unsafe {
        let o = &*ops;
        if locked == 0 {
            (o.lock)(p);
        }
        while (o.flags)(p) & o.in_transit == o.in_transit {
            if (o.flags)(p) & o.committed == o.committed && (o.is_current_proc)(p) != 0 {
                if locked == 0 {
                    (o.unlock)(p);
                }
                return o.deadlock;
            }
            (o.update_flags)(p, 0, o.waiter);
            (o.sleep)(p);
        }
        if locked == 0 {
            (o.unlock)(p);
        }
        0
    }
}

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
