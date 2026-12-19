// Copyright (c) 2000-2006 Apple Computer, Inc. All rights reserved.
// Copyright (c) 1991,1990,1989 Carnegie Mellon University. All rights reserved.
// Derived from osfmk/ipc/ipc_notify.c and .h. See LICENSES.
//! Notification eligibility, token ownership and delivery routing. Native port
//! layout, policy, locks, generated MIG sends and kobject callbacks stay native.
use core::{ffi::c_void, ptr};
type Port = *mut c_void;
unsafe extern "C" {
    fn xnu_ipc_notify_active(port: Port) -> bool;
    fn xnu_ipc_notify_release_sonce(port: Port);
    fn xnu_ipc_notify_mach_dead_name(port: Port, name: u32);
    fn xnu_ipc_notify_mach_send_possible(port: Port, name: u32);
    fn xnu_ipc_notify_mach_port_deleted(port: Port, name: u32);
    fn xnu_ipc_notify_mach_no_senders(port: Port, count: u32);
    fn xnu_ipc_notify_mach_port_destroyed(port: Port, right: Port);
    fn xnu_ipc_notify_type(port: Port) -> u32;
    fn xnu_ipc_notify_lock_held(port: Port);
    fn xnu_ipc_notify_is_kobject(kind: u32) -> bool;
    fn xnu_ipc_notify_policy(kind: u32) -> bool;
    fn xnu_ipc_notify_require_policy(kind: u32);
    fn xnu_ipc_notify_reference(port: Port);
    fn xnu_ipc_notify_get_request(port: Port) -> Port;
    fn xnu_ipc_notify_clear_request(port: Port);
    fn xnu_ipc_notify_count(port: Port) -> u32;
    fn xnu_ipc_notify_kobject_no_senders(port: Port, count: u32);
    fn xnu_ipc_notify_release(port: Port);
    fn xnu_ipc_notify_clear_reply(port: Port);
    fn xnu_ipc_notify_release_sonce_unlock(port: Port);
    fn xnu_ipc_notify_kernel_space(port: Port) -> bool;
    fn xnu_ipc_notify_kernel_full(port: Port) -> bool;
    fn xnu_ipc_notify_kobject_sonce_unlock(port: Port);
    fn xnu_ipc_notify_unlock(port: Port);
    fn xnu_ipc_notify_mach_send_once(port: Port);
}
unsafe fn should_send(port: Port) -> bool {
    // SAFETY: the unsafe native caller supplies live port handles and the
    // stated lock/reference ownership; callbacks use the declared C ABI and
    // consume exactly those rights. Output slots are caller-valid, and no Rust
    // port borrow survives a callback that can unlock or release a reference.
    unsafe { xnu_ipc_notify_active(port) }
}

/// # Safety
/// Live notification port carrying one send-once right/ref; no lock held.
/// kind is the native wrapper's fixed selector 0..3. Exactly one right consumed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_notify_message(port: Port, value: u32, kind: u32) {
    // SAFETY: the unsafe native caller supplies live port handles and the
    // stated lock/reference ownership; callbacks use the declared C ABI and
    // consume exactly those rights. Output slots are caller-valid, and no Rust
    // port borrow survives a callback that can unlock or release a reference.
    unsafe {
        if should_send(port) {
            match kind {
                0 => xnu_ipc_notify_mach_dead_name(port, value),
                1 => xnu_ipc_notify_mach_send_possible(port, value),
                2 => xnu_ipc_notify_mach_port_deleted(port, value),
                3 => xnu_ipc_notify_mach_no_senders(port, value),
                _ => panic!("invalid native notification selector"),
            }
        } else {
            xnu_ipc_notify_release_sonce(port);
        }
    }
}

/// # Safety
/// Original ipc_notify_port_destroyed ownership contracts: notify send-once
/// right/ref and right's receive-right ref are both transferred to native MIG.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_notify_port_destroyed(port: Port, right: Port) {
    // SAFETY: the unsafe native caller supplies live port handles and the
    // stated lock/reference ownership; callbacks use the declared C ABI and
    // consume exactly those rights. Output slots are caller-valid, and no Rust
    // port borrow survives a callback that can unlock or release a reference.
    unsafe { xnu_ipc_notify_mach_port_destroyed(port, right) }
}

/// # Safety
/// Live locked port and valid nonaliasing token output slots. Caller must
/// eventually emit the returned token, after dropping the original port lock.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_notify_prepare(
    port: Port,
    notify: *mut Port,
    count: *mut u32,
    is_kobject: *mut i32,
) {
    // SAFETY: the unsafe native caller supplies live port handles and the
    // stated lock/reference ownership; callbacks use the declared C ABI and
    // consume exactly those rights. Output slots are caller-valid, and no Rust
    // port borrow survives a callback that can unlock or release a reference.
    unsafe {
        let mut out_port = ptr::null_mut();
        let mut out_count = 0;
        let mut out_kind = 0;
        let kind = xnu_ipc_notify_type(port);
        xnu_ipc_notify_lock_held(port);
        if xnu_ipc_notify_is_kobject(kind) {
            if xnu_ipc_notify_active(port) && xnu_ipc_notify_policy(kind) {
                xnu_ipc_notify_reference(port);
                out_port = port;
                out_count = xnu_ipc_notify_count(port);
                out_kind = 1;
            }
        } else {
            let request = xnu_ipc_notify_get_request(port);
            if !request.is_null() {
                xnu_ipc_notify_require_policy(kind);
                out_port = request;
                out_count = xnu_ipc_notify_count(port);
                xnu_ipc_notify_clear_request(port);
            }
        }
        notify.write(out_port);
        count.write(out_count);
        is_kobject.write(out_kind);
    }
}

/// # Safety
/// A live kobject notification port owning the reference prepared above;
/// no lock held. The callback may consume state but caller's ref is released.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_notify_kobject(port: Port, count: u32) {
    // SAFETY: the unsafe native caller supplies live port handles and the
    // stated lock/reference ownership; callbacks use the declared C ABI and
    // consume exactly those rights. Output slots are caller-valid, and no Rust
    // port borrow survives a callback that can unlock or release a reference.
    unsafe {
        if should_send(port) {
            xnu_ipc_notify_kobject_no_senders(port, count);
        }
        xnu_ipc_notify_release(port);
    }
}

/// # Safety
/// Token originates from no_senders_prepare, has not yet been emitted, and
/// required locks are dropped. Consumes either token reference or send-once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_notify_emit(port: Port, count: u32, is_kobject: i32) {
    // SAFETY: the unsafe native caller supplies live port handles and the
    // stated lock/reference ownership; callbacks use the declared C ABI and
    // consume exactly those rights. Output slots are caller-valid, and no Rust
    // port borrow survives a callback that can unlock or release a reference.
    unsafe {
        if !port.is_null() {
            if is_kobject != 0 {
                xnu_rs_ipc_notify_kobject(port, count);
            } else {
                xnu_rs_ipc_notify_message(port, count, 3);
            }
        }
    }
}

/// # Safety
/// Live locked port with one send-once right/ref; this consumes both and
/// unlocks exactly once through the corresponding native service.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xnu_rs_ipc_notify_send_once_unlock(port: Port) {
    // SAFETY: the unsafe native caller supplies live port handles and the
    // stated lock/reference ownership; callbacks use the declared C ABI and
    // consume exactly those rights. Output slots are caller-valid, and no Rust
    // port borrow survives a callback that can unlock or release a reference.
    unsafe {
        xnu_ipc_notify_clear_reply(port);
        if !xnu_ipc_notify_active(port) {
            xnu_ipc_notify_release_sonce_unlock(port);
        } else if xnu_ipc_notify_kernel_space(port) {
            xnu_ipc_notify_kobject_sonce_unlock(port);
        } else if xnu_ipc_notify_kernel_full(port) {
            xnu_ipc_notify_release_sonce_unlock(port);
        } else {
            xnu_ipc_notify_unlock(port);
            xnu_ipc_notify_mach_send_once(port);
        }
    }
}
