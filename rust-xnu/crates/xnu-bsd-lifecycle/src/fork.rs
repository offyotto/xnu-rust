//! Fork and spawn orchestration. All native objects remain opaque.
use core::ffi::{c_int, c_void};
type Handle = *mut c_void;

/// Immutable trusted native services. The C bridge supplies actual XNU calls,
/// including MAC, audit, tracing and configuration-dependent behavior.
#[repr(C)]
pub struct ForkOps {
    pub ruid: unsafe extern "C" fn() -> u32,
    pub list_lock: unsafe extern "C" fn() -> (),
    pub list_unlock: unsafe extern "C" fn() -> (),
    pub counts: unsafe extern "C" fn(*mut c_int, *mut c_int) -> (),
    pub global_limit: unsafe extern "C" fn(Handle) -> (),
    pub tablefull: unsafe extern "C" fn() -> (),
    pub chgproccnt: unsafe extern "C" fn(u32, c_int) -> usize,
    pub nproc_limit: unsafe extern "C" fn(Handle) -> u64,
    pub user_limit: unsafe extern "C" fn(Handle, u32) -> (),
    pub mac_check: unsafe extern "C" fn(Handle) -> c_int,
    pub clone: unsafe extern "C" fn(Handle, Handle, c_int) -> Handle,
    pub fork1_proc: unsafe extern "C" fn(Handle) -> Handle,
    pub thread_dup: unsafe extern "C" fn(Handle) -> (),
    pub associate: unsafe extern "C" fn(Handle) -> (),
    pub security_token: unsafe extern "C" fn(Handle) -> (),
    pub audit_pid: unsafe extern "C" fn(Handle) -> (),
    pub set_child: unsafe extern "C" fn(Handle, Handle) -> (),
    pub set_forked: unsafe extern "C" fn(Handle) -> (),
    pub trace_fork: unsafe extern "C" fn(Handle, Handle, c_int) -> (),
    pub bank_init: unsafe extern "C" fn(Handle) -> (),
    pub bad_kind: unsafe extern "C" fn(c_int) -> !,
    pub create: unsafe extern "C" fn(Handle, *mut Handle) -> c_int,
    pub fork_proc: unsafe extern "C" fn(Handle) -> Handle,
    pub pid: unsafe extern "C" fn(Handle) -> i32,
    pub thread_task: unsafe extern "C" fn(Handle) -> Handle,
    pub assert_task: unsafe extern "C" fn(Handle) -> (),
    pub copyout_port: unsafe extern "C" fn(Handle) -> (),
    pub map_setup: unsafe extern "C" fn(Handle) -> (),
    pub ipc_enable: unsafe extern "C" fn(Handle) -> (),
    pub signal_end: unsafe extern "C" fn(Handle) -> (),
    pub trans_end: unsafe extern "C" fn(Handle) -> (),
    pub knote: unsafe extern "C" fn(Handle, Handle) -> (),
    pub trace_create: unsafe extern "C" fn(Handle) -> (),
    pub dtrace_wait: unsafe extern "C" fn(Handle) -> (),
    pub parent_dead: unsafe extern "C" fn(Handle) -> c_int,
    pub terminate: unsafe extern "C" fn(Handle) -> (),
    pub mark_dead: unsafe extern "C" fn(Handle) -> (),
    pub clear_wait: unsafe extern "C" fn(Handle) -> (),
    pub task_dealloc: unsafe extern "C" fn(Handle) -> (),
    pub thread_dealloc: unsafe extern "C" fn(Handle) -> (),
    pub fork_kind: c_int,
    pub spawn_kind: c_int,
    pub again: c_int,
}

/// Create a fork/spawn child and initialize security and inherited state.
///
/// # Safety
/// Parent/coalitions must satisfy native `fork1` lifetime and locking contracts.
/// `child_threadp` is a valid writable output; it remains untouched on error.
/// `ops` is the immutable native service table. Callbacks must preserve the
/// original cloneproc signal/transition locks and reference ownership. No Rust
/// reference into a process/task/thread is created or held across native calls.
#[no_mangle]
pub unsafe extern "C" fn xnu_rust_fork1(
    parent: Handle,
    child_threadp: *mut Handle,
    kind: c_int,
    coalitions: Handle,
    ops: *const ForkOps,
) -> c_int {
    // SAFETY: the native caller guarantees live parent/context, immutable
    // ABI-compatible non-unwinding service callbacks and writable result
    // storage; the state machine delegates object ownership and locks to those
    // callbacks and retains no Rust borrow of a process across them.
    unsafe {
        let o = &*ops;
        let uid = (o.ruid)();
        (o.list_lock)();
        let (mut nprocs, mut maxproc) = (0, 0);
        (o.counts)(&mut nprocs, &mut maxproc);
        if (nprocs >= maxproc.wrapping_sub(1) && uid != 0) || nprocs >= maxproc {
            // The native callback preserves development-kernel panic policy.
            (o.global_limit)(parent);
            (o.list_unlock)();
            (o.tablefull)();
            return o.again;
        }
        (o.list_unlock)();
        let count = (o.chgproccnt)(uid, 1);
        let limit = (o.nproc_limit)(parent);
        if uid != 0 && count as u64 > limit {
            (o.user_limit)(parent, uid);
            (o.chgproccnt)(uid, -1);
            return o.again;
        }
        let error = (o.mac_check)(parent);
        if error != 0 {
            (o.chgproccnt)(uid, -1);
            return error;
        }
        let spawn = if kind == o.spawn_kind {
            1
        } else if kind == o.fork_kind {
            0
        } else {
            (o.bad_kind)(kind)
        };
        let child = (o.clone)(parent, coalitions, spawn);
        if child.is_null() {
            (o.chgproccnt)(uid, -1);
            return o.again;
        }
        let child_proc = (o.fork1_proc)(child);
        if spawn == 0 {
            (o.thread_dup)(child);
        }
        (o.associate)(child_proc);
        (o.security_token)(child_proc);
        (o.audit_pid)(child_proc);
        (o.set_child)(child, child_proc);
        (o.set_forked)(child_proc);
        (o.trace_fork)(parent, child_proc, spawn);
        if spawn == 0 {
            (o.bank_init)(child);
        }
        child_threadp.write(child);
        0
    }
}

/// Complete the fork syscall, enabling IPC and VM before releasing creation
/// locks and making the child runnable, then dropping creation references.
///
/// # Safety
/// Same native lifetime/table requirements as `xnu_rust_fork1`; `retval` points
/// to two writable i32 slots. Successful `create` returns the extra native task
/// and thread references, consumed exactly once at the end of this path. The
/// returned child may run/exit after `clear_wait`, as in the original C syscall.
#[no_mangle]
pub unsafe extern "C" fn xnu_rust_fork(
    parent: Handle,
    retval: *mut i32,
    ops: *const ForkOps,
) -> c_int {
    // SAFETY: the native caller guarantees live parent/context, immutable
    // ABI-compatible non-unwinding service callbacks and writable result
    // storage; the state machine delegates object ownership and locks to those
    // callbacks and retains no Rust borrow of a process across them.
    unsafe {
        let o = &*ops;
        retval.add(1).write(0);
        let mut child = core::ptr::null_mut();
        let error = (o.create)(parent, &mut child);
        if error == 0 {
            let child_proc = (o.fork_proc)(child);
            retval.write((o.pid)(child_proc));
            let child_task = (o.thread_task)(child);
            (o.assert_task)(child_task);
            (o.copyout_port)(child_task);
            (o.map_setup)(child_task);
            (o.ipc_enable)(child_task);
            (o.signal_end)(child_proc);
            (o.trans_end)(child_proc);
            (o.knote)(parent, child_proc);
            (o.trace_create)(child_proc);
            (o.dtrace_wait)(child_proc);
            if (o.parent_dead)(parent) != 0 {
                (o.terminate)(child_task);
                (o.mark_dead)(child_proc);
            }
            (o.clear_wait)(child);
            (o.task_dealloc)(child_task);
            (o.thread_dealloc)(child);
        }
        error
    }
}

#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]
compile_error!("Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads");
