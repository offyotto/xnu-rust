//! wait4 child selection, collision/restart, status and reap control flow.
use core::ffi::{c_int, c_void};
type Handle = *mut c_void;
/// Immutable native services. Callbacks preserve kernel layouts, native user
/// copies, list/process locking, atomics, MAC policy and continuation ownership.
#[repr(C)]
pub struct Wait4Ops {
    pub audit: unsafe extern "C" fn(Handle) -> (),
    pub pid: unsafe extern "C" fn(Handle) -> i32,
    pub set_pid: unsafe extern "C" fn(Handle, i32) -> (),
    pub pgrp: unsafe extern "C" fn(Handle) -> i32,
    pub list_lock: unsafe extern "C" fn() -> (),
    pub list_unlock: unsafe extern "C" fn() -> (),
    pub first: unsafe extern "C" fn(Handle) -> Handle,
    pub next: unsafe extern "C" fn(Handle) -> Handle,
    pub child_pid: unsafe extern "C" fn(Handle) -> i32,
    pub shadow: unsafe extern "C" fn(Handle) -> c_int,
    pub waiting: unsafe extern "C" fn(Handle) -> c_int,
    pub collision: unsafe extern "C" fn(Handle, Handle) -> (),
    pub set_waiting: unsafe extern "C" fn(Handle, c_int) -> (),
    pub state: unsafe extern "C" fn(Handle) -> c_int,
    pub deadparent: unsafe extern "C" fn(Handle) -> c_int,
    pub mac_wait: unsafe extern "C" fn(Handle, Handle) -> c_int,
    pub status_addr: unsafe extern "C" fn(Handle) -> u64,
    pub rusage_addr: unsafe extern "C" fn(Handle) -> u64,
    pub exit_status: unsafe extern "C" fn(Handle) -> u32,
    pub copy_status: unsafe extern "C" fn(i32, u64) -> c_int,
    pub copy_rusage: unsafe extern "C" fn(Handle, Handle, u64) -> c_int,
    pub clear_sigchld: unsafe extern "C" fn(Handle) -> (),
    pub reap: unsafe extern "C" fn(Handle, Handle, c_int) -> (),
    pub lflags: unsafe extern "C" fn(Handle) -> u32,
    pub options: unsafe extern "C" fn(Handle) -> c_int,
    pub mark_waited: unsafe extern "C" fn(Handle) -> (),
    pub stop_status: unsafe extern "C" fn(Handle) -> i32,
    pub continued: unsafe extern "C" fn(Handle) -> c_int,
    pub clear_continued: unsafe extern "C" fn(Handle) -> (),
    pub wake: unsafe extern "C" fn(Handle) -> (),
    pub sleep: unsafe extern "C" fn(Handle, Handle, *mut i32) -> c_int,
    pub zombie: c_int,
    pub stopped: c_int,
    pub wait_any: c_int,
    pub nohang: c_int,
    pub untraced: c_int,
    pub wcontinued: c_int,
    pub continued_status: c_int,
    pub invalid: c_int,
    pub nochild: c_int,
    pub waited: u32,
    pub traced: u32,
}

unsafe fn out(p: Handle, error: c_int, o: &Wait4Ops) -> c_int {
    // SAFETY: the native wait4 caller guarantees a live process, immutable
    // ABI-compatible ops and valid result/context pointers; native callbacks
    // own child locks/lifetimes and copyout, so no Rust child borrow crosses
    // sleep, callback reentry, or child reaping.
    unsafe {
        (o.list_lock)();
        (o.set_waiting)(p, 0);
        (o.wake)(p);
        (o.list_unlock)();
    }
    error
}

/// Execute the native wait4_nocancel state machine on opaque native arguments.
///
/// # Safety
/// `q` is a live current process. `args` is its persistent native syscall argument
/// block, and `retval` points to its writable return slots. `ops` is a trusted,
/// immutable native table. Child lifetimes and single-waiter ownership must be
/// protected by the native list lock/P_LIST_WAITING protocol. Native copyout
/// validates user addresses. Sleep/continuation callbacks may discard the stack;
/// no destructor, borrowed child memory, or owned Rust resource is retained.
#[no_mangle]
pub unsafe extern "C" fn xnu_rust_wait4(
    q: Handle,
    args: Handle,
    retval: *mut i32,
    ops: *const Wait4Ops,
) -> c_int {
    // SAFETY: the native wait4 caller guarantees a live process, immutable
    // ABI-compatible ops and valid result/context pointers; native callbacks
    // own child locks/lifetimes and copyout, so no Rust child borrow crosses
    // sleep, callback reentry, or child reaping.
    unsafe {
        let o = &*ops;
        (o.audit)(args);
        if (o.pid)(args) == 0 {
            (o.set_pid)(args, (o.pgrp)(q).wrapping_neg());
        }
        if (o.pid)(args) == i32::MIN {
            return o.invalid;
        }
        'restart: loop {
            (o.list_lock)();
            'collision: loop {
                let mut found = 0;
                let mut siblings = 0;
                let mut p = (o.first)(q);
                while !p.is_null() {
                    if !(o.next)(p).is_null() {
                        siblings += 1;
                    }
                    if (o.pid)(args) != o.wait_any
                        && (o.child_pid)(p) != (o.pid)(args)
                        && (o.pgrp)(p) != (o.pid)(args).wrapping_neg()
                    {
                        p = (o.next)(p);
                        continue;
                    }
                    if (o.shadow)(p) != 0 {
                        p = (o.next)(p);
                        continue;
                    }
                    found += 1;
                    if (o.waiting)(p) != 0 {
                        (o.collision)(p, args);
                        continue 'collision;
                    }
                    (o.set_waiting)(p, 1);
                    if (o.state)(p) == o.zombie {
                        let dead = (o.deadparent)(p);
                        (o.list_unlock)();
                        let error = (o.mac_wait)(q, p);
                        if error != 0 {
                            return out(p, error, o);
                        }
                        retval.write((o.child_pid)(p));
                        if (o.status_addr)(args) != 0 {
                            let status = (0xffff & (o.exit_status)(p)) as i32;
                            let error = (o.copy_status)(status, (o.status_addr)(args));
                            if error != 0 {
                                return out(p, error, o);
                            }
                        }
                        if (o.rusage_addr)(args) != 0 {
                            let error = (o.copy_rusage)(q, p, (o.rusage_addr)(args));
                            if error != 0 {
                                return out(p, error, o);
                            }
                        }
                        if siblings == 0 {
                            (o.clear_sigchld)(q);
                        }
                        (o.reap)(q, p, dead);
                        return 0;
                    }
                    if (o.state)(p) == o.stopped
                        && (o.lflags)(p) & o.waited == 0
                        && ((o.lflags)(p) & o.traced != 0 || (o.options)(args) & o.untraced != 0)
                    {
                        (o.list_unlock)();
                        let error = (o.mac_wait)(q, p);
                        if error != 0 {
                            return out(p, error, o);
                        }
                        (o.mark_waited)(p);
                        retval.write((o.child_pid)(p));
                        let error = if (o.status_addr)(args) != 0 {
                            (o.copy_status)((o.stop_status)(p), (o.status_addr)(args))
                        } else {
                            0
                        };
                        return out(p, error, o);
                    }
                    if (o.options)(args) & o.wcontinued != 0 && (o.continued)(p) != 0 {
                        (o.list_unlock)();
                        let error = (o.mac_wait)(q, p);
                        if error != 0 {
                            return out(p, error, o);
                        }
                        (o.clear_continued)(p);
                        retval.write((o.child_pid)(p));
                        let error = if (o.status_addr)(args) != 0 {
                            (o.copy_status)(o.continued_status, (o.status_addr)(args))
                        } else {
                            0
                        };
                        return out(p, error, o);
                    }
                    (o.set_waiting)(p, 0);
                    (o.wake)(p);
                    p = (o.next)(p);
                }
                if found == 0 {
                    (o.list_unlock)();
                    return o.nochild;
                }
                if (o.options)(args) & o.nohang != 0 {
                    retval.write(0);
                    (o.list_unlock)();
                    return 0;
                }
                let error = (o.sleep)(q, args, retval);
                if error != 0 {
                    return error;
                }
                continue 'restart;
            }
        }
    }
}

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
