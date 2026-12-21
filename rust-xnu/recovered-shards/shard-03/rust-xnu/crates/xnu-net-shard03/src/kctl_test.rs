// Generated from bsd/net/kctl_test.c. Native integration is disabled.
#[repr(C)]
pub struct mbuf { _private: [u8; 0] }
#[repr(C)]
pub struct os_log_s { _private: [u8; 0] }
extern "C" {
    fn scalable_counter_static_boot_mangle(counter: *mut scalable_counter_t);
    fn scalable_counter_static_init(counter: *mut scalable_counter_t);
    fn lck_init_pv();
    fn mbuf_freem(mbuf: mbuf_t);
    fn mbuf_freem_list(mbuf: mbuf_t) -> core::ffi::c_int;
    fn mbuf_next(mbuf: mbuf_t) -> mbuf_t;
    fn ctl_register(userkctl: *mut kern_ctl_reg, kctlref: *mut kern_ctl_ref) -> errno_t;
    fn ctl_enqueuembuf(
        kctlref: kern_ctl_ref,
        unit: u_int32_t,
        m: mbuf_t,
        flags: u_int32_t,
    ) -> errno_t;
    fn ctl_getenqueuespace(
        kctlref: kern_ctl_ref,
        unit: u_int32_t,
        space: *mut size_t,
    ) -> errno_t;
    fn ctl_enqueuembuf_list(
        kctlref: kern_ctl_ref,
        unit: u_int32_t,
        m_list: mbuf_t,
        flags: u_int32_t,
        m_remain: *mut mbuf_t,
    ) -> errno_t;
    static mut __dso_handle: *mut core::ffi::c_void;
    static mut _os_log_default: os_log_s;
    fn _os_log_internal(
        dso: *mut core::ffi::c_void,
        log: os_log_t,
        type_0: os_log_type_t,
        message: *const core::ffi::c_char,
        ...
    );
}
pub type u_int16_t = core::ffi::c_ushort;
pub type u_int32_t = core::ffi::c_uint;
pub type uint8_t = u8;
pub type uint32_t = u32;
pub type uint64_t = u64;
pub type size_t = usize;
pub type u_char = core::ffi::c_uchar;
pub type errno_t = core::ffi::c_int;
pub type mbuf_t = *mut mbuf;
pub type mbuf_ref_t = *mut mbuf;
pub type scalable_counter_t = *mut uint64_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_ctl {
    pub sc_len: u_char,
    pub sc_family: u_char,
    pub ss_sysaddr: u_int16_t,
    pub sc_id: u_int32_t,
    pub sc_unit: u_int32_t,
    pub sc_reserved: [u_int32_t; 5],
}
pub type kern_ctl_ref = *mut core::ffi::c_void;
pub type ctl_connect_func = Option<
    unsafe extern "C" fn(
        kern_ctl_ref,
        *mut sockaddr_ctl,
        *mut *mut core::ffi::c_void,
    ) -> errno_t,
>;
pub type ctl_disconnect_func = Option<
    unsafe extern "C" fn(kern_ctl_ref, u_int32_t, *mut core::ffi::c_void) -> errno_t,
>;
pub type ctl_send_func = Option<
    unsafe extern "C" fn(
        kern_ctl_ref,
        u_int32_t,
        *mut core::ffi::c_void,
        mbuf_t,
        core::ffi::c_int,
    ) -> errno_t,
>;
pub type ctl_setopt_func = Option<
    unsafe extern "C" fn(
        kern_ctl_ref,
        u_int32_t,
        *mut core::ffi::c_void,
        core::ffi::c_int,
        *mut core::ffi::c_void,
        size_t,
    ) -> errno_t,
>;
pub type ctl_getopt_func = Option<
    unsafe extern "C" fn(
        kern_ctl_ref,
        u_int32_t,
        *mut core::ffi::c_void,
        core::ffi::c_int,
        *mut core::ffi::c_void,
        *mut size_t,
    ) -> errno_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kern_ctl_reg {
    pub ctl_name: [core::ffi::c_char; 96],
    pub ctl_id: u_int32_t,
    pub ctl_unit: u_int32_t,
    pub ctl_flags: u_int32_t,
    pub ctl_sendsize: u_int32_t,
    pub ctl_recvsize: u_int32_t,
    pub ctl_connect: ctl_connect_func,
    pub ctl_disconnect: ctl_disconnect_func,
    pub ctl_send: ctl_send_func,
    pub ctl_setopt: ctl_setopt_func,
    pub ctl_getopt: ctl_getopt_func,
    pub ctl_rcvd: ctl_rcvd_func,
    pub ctl_send_list: ctl_send_list_func,
    pub ctl_bind: ctl_bind_func,
    pub ctl_setup: ctl_setup_func,
}
pub type ctl_setup_func = Option<
    unsafe extern "C" fn(*mut u_int32_t, *mut *mut core::ffi::c_void) -> errno_t,
>;
pub type ctl_bind_func = Option<
    unsafe extern "C" fn(
        kern_ctl_ref,
        *mut sockaddr_ctl,
        *mut *mut core::ffi::c_void,
    ) -> errno_t,
>;
pub type ctl_send_list_func = Option<
    unsafe extern "C" fn(
        kern_ctl_ref,
        u_int32_t,
        *mut core::ffi::c_void,
        mbuf_t,
        core::ffi::c_int,
    ) -> errno_t,
>;
pub type ctl_rcvd_func = Option<
    unsafe extern "C" fn(
        kern_ctl_ref,
        u_int32_t,
        *mut core::ffi::c_void,
        core::ffi::c_int,
    ) -> (),
>;
pub type os_log_t = *mut os_log_s;
pub type os_log_type_t = uint8_t;
pub const OS_LOG_TYPE_FAULT: os_log_type_t = 17;
pub const OS_LOG_TYPE_ERROR: os_log_type_t = 16;
pub const OS_LOG_TYPE_DEBUG: os_log_type_t = 2;
pub const OS_LOG_TYPE_INFO: os_log_type_t = 1;
pub const OS_LOG_TYPE_DEFAULT: os_log_type_t = 0;
static mut kctl_test_reg: kern_ctl_reg = unsafe {
    {
        let mut init = kern_ctl_reg {
            ctl_name: ::core::mem::transmute::<
                [u8; 96],
                [core::ffi::c_char; 96],
            >(
                *b"com.apple.net.kctl_test\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0\0",
            ),
            ctl_id: 0 as u_int32_t,
            ctl_unit: 0 as u_int32_t,
            ctl_flags: (0x1 as core::ffi::c_int | 0x8 as core::ffi::c_int) as u_int32_t,
            ctl_sendsize: (256 as core::ffi::c_int * 1024 as core::ffi::c_int)
                as u_int32_t,
            ctl_recvsize: (2 as core::ffi::c_int * 1024 as core::ffi::c_int
                * 1024 as core::ffi::c_int) as u_int32_t,
            ctl_connect: Some(
                kctl_test_connect
                    as unsafe extern "C" fn(
                        kern_ctl_ref,
                        *mut sockaddr_ctl,
                        *mut *mut core::ffi::c_void,
                    ) -> errno_t,
            ),
            ctl_disconnect: Some(
                kctl_test_disconnect
                    as unsafe extern "C" fn(
                        kern_ctl_ref,
                        u_int32_t,
                        *mut core::ffi::c_void,
                    ) -> errno_t,
            ),
            ctl_send: Some(
                kctl_test_send
                    as unsafe extern "C" fn(
                        kern_ctl_ref,
                        u_int32_t,
                        *mut core::ffi::c_void,
                        mbuf_t,
                        core::ffi::c_int,
                    ) -> errno_t,
            ),
            ctl_setopt: Some(
                kctl_test_setopt
                    as unsafe extern "C" fn(
                        kern_ctl_ref,
                        u_int32_t,
                        *mut core::ffi::c_void,
                        core::ffi::c_int,
                        *mut core::ffi::c_void,
                        size_t,
                    ) -> errno_t,
            ),
            ctl_getopt: Some(
                kctl_test_getopt
                    as unsafe extern "C" fn(
                        kern_ctl_ref,
                        u_int32_t,
                        *mut core::ffi::c_void,
                        core::ffi::c_int,
                        *mut core::ffi::c_void,
                        *mut size_t,
                    ) -> errno_t,
            ),
            ctl_rcvd: None,
            ctl_send_list: Some(
                kctl_test_send_list
                    as unsafe extern "C" fn(
                        kern_ctl_ref,
                        u_int32_t,
                        *mut core::ffi::c_void,
                        mbuf_t,
                        core::ffi::c_int,
                    ) -> errno_t,
            ),
            ctl_bind: None,
            ctl_setup: None,
        };
        init
    }
};
static mut kctl_test_ref: kern_ctl_ref = 0 as *const core::ffi::c_void
    as *mut core::ffi::c_void;
static mut kctl_test_id: u_int32_t = 0;
unsafe extern "C" fn kctl_test_connect(
    mut kctlref: kern_ctl_ref,
    mut sac: *mut sockaddr_ctl,
    mut unitinfo: *mut *mut core::ffi::c_void,
) -> errno_t {
    let mut error: errno_t = 0 as errno_t;
    let mut space: size_t = 0;
    #[link_section = "__TEXT,__os_log"]
    static mut _os_log_fmt: [core::ffi::c_char; 40] = unsafe {
        ::core::mem::transmute::<
            [u8; 40],
            [core::ffi::c_char; 40],
        >(*b"kctl_test_connect: ref %p id %u port %u\0")
    };
    _os_log_internal(
        &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
        &mut _os_log_default as *mut os_log_s as os_log_t,
        OS_LOG_TYPE_DEFAULT,
        _os_log_fmt.as_ptr(),
        kctlref,
        (*sac).sc_id,
        (*sac).sc_unit,
    );
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    error = ctl_getenqueuespace(kctlref, (*sac).sc_unit, &mut space);
    if error != 0 as core::ffi::c_int {
        #[link_section = "__TEXT,__os_log"]
        static mut _os_log_fmt_0: [core::ffi::c_char; 49] = unsafe {
            ::core::mem::transmute::<
                [u8; 49],
                [core::ffi::c_char; 49],
            >(*b"kctl_test_connect; ctl_getenqueuespace failed %d\0")
        };
        _os_log_internal(
            &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
            &mut _os_log_default as *mut os_log_s as os_log_t,
            OS_LOG_TYPE_DEFAULT,
            _os_log_fmt_0.as_ptr(),
            error,
        );
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    } else {
        #[link_section = "__TEXT,__os_log"]
        static mut _os_log_fmt_1: [core::ffi::c_char; 43] = unsafe {
            ::core::mem::transmute::<
                [u8; 43],
                [core::ffi::c_char; 43],
            >(*b"kctl_test_connect: ctl_getenqueuespace %ld\0")
        };
        _os_log_internal(
            &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
            &mut _os_log_default as *mut os_log_s as os_log_t,
            OS_LOG_TYPE_DEFAULT,
            _os_log_fmt_1.as_ptr(),
            space,
        );
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
    return error;
}
unsafe extern "C" fn kctl_test_disconnect(
    mut kctlref: kern_ctl_ref,
    mut unit: u_int32_t,
    mut unitinfo: *mut core::ffi::c_void,
) -> errno_t {
    let mut error: errno_t = 0 as errno_t;
    let mut space: size_t = 0;
    #[link_section = "__TEXT,__os_log"]
    static mut _os_log_fmt: [core::ffi::c_char; 29] = unsafe {
        ::core::mem::transmute::<
            [u8; 29],
            [core::ffi::c_char; 29],
        >(*b"kctl_test_disconnect: ref %p\0")
    };
    _os_log_internal(
        &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
        &mut _os_log_default as *mut os_log_s as os_log_t,
        OS_LOG_TYPE_DEFAULT,
        _os_log_fmt.as_ptr(),
        kctlref,
    );
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    error = ctl_getenqueuespace(kctlref, unit, &mut space);
    if error != 0 as core::ffi::c_int {
        #[link_section = "__TEXT,__os_log"]
        static mut _os_log_fmt_0: [core::ffi::c_char; 52] = unsafe {
            ::core::mem::transmute::<
                [u8; 52],
                [core::ffi::c_char; 52],
            >(*b"kctl_test_disconnect; ctl_getenqueuespace failed %d\0")
        };
        _os_log_internal(
            &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
            &mut _os_log_default as *mut os_log_s as os_log_t,
            OS_LOG_TYPE_DEFAULT,
            _os_log_fmt_0.as_ptr(),
            error,
        );
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    } else {
        #[link_section = "__TEXT,__os_log"]
        static mut _os_log_fmt_1: [core::ffi::c_char; 46] = unsafe {
            ::core::mem::transmute::<
                [u8; 46],
                [core::ffi::c_char; 46],
            >(*b"kctl_test_disconnect: ctl_getenqueuespace %ld\0")
        };
        _os_log_internal(
            &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
            &mut _os_log_default as *mut os_log_s as os_log_t,
            OS_LOG_TYPE_DEFAULT,
            _os_log_fmt_1.as_ptr(),
            space,
        );
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
    return error;
}
unsafe extern "C" fn kctl_test_send(
    mut kctlref: kern_ctl_ref,
    mut unit: u_int32_t,
    mut unitinfo: *mut core::ffi::c_void,
    mut m: mbuf_t,
    mut flags: core::ffi::c_int,
) -> errno_t {
    let mut error: errno_t = 0 as errno_t;
    error = ctl_enqueuembuf(kctlref, unit, m, 0x2 as u_int32_t);
    if error != 0 as core::ffi::c_int {
        #[link_section = "__TEXT,__os_log"]
        static mut _os_log_fmt: [core::ffi::c_char; 44] = unsafe {
            ::core::mem::transmute::<
                [u8; 44],
                [core::ffi::c_char; 44],
            >(*b"kctl_test_send: ctl_enqueuembuf() failed %d\0")
        };
        _os_log_internal(
            &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
            &mut _os_log_default as *mut os_log_s as os_log_t,
            OS_LOG_TYPE_DEFAULT,
            _os_log_fmt.as_ptr(),
            error,
        );
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
        mbuf_freem(m);
    }
    return error;
}
static mut optval: core::ffi::c_int = 0 as core::ffi::c_int;
unsafe extern "C" fn kctl_test_setopt(
    mut kctlref: kern_ctl_ref,
    mut unit: u_int32_t,
    mut unitinfo: *mut core::ffi::c_void,
    mut opt: core::ffi::c_int,
    mut data: *mut core::ffi::c_void,
    mut len: size_t,
) -> errno_t {
    let mut error: errno_t = 0 as errno_t;
    #[link_section = "__TEXT,__os_log"]
    static mut _os_log_fmt: [core::ffi::c_char; 25] = unsafe {
        ::core::mem::transmute::<
            [u8; 25],
            [core::ffi::c_char; 25],
        >(*b"kctl_test_setopt: ref %p\0")
    };
    _os_log_internal(
        &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
        &mut _os_log_default as *mut os_log_s as os_log_t,
        OS_LOG_TYPE_DEFAULT,
        _os_log_fmt.as_ptr(),
        kctlref,
    );
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    match opt {
        0 => {
            if (len as usize) < ::core::mem::size_of::<core::ffi::c_int>() as usize {
                error = 22 as core::ffi::c_int as errno_t;
            } else {
                optval = *(data as *mut core::ffi::c_int);
            }
        }
        _ => {
            error = 42 as core::ffi::c_int as errno_t;
        }
    }
    return error;
}
unsafe extern "C" fn kctl_test_getopt(
    mut kctlref: kern_ctl_ref,
    mut unit: u_int32_t,
    mut unitinfo: *mut core::ffi::c_void,
    mut opt: core::ffi::c_int,
    mut data: *mut core::ffi::c_void,
    mut len: *mut size_t,
) -> errno_t {
    let mut error: errno_t = 0 as errno_t;
    #[link_section = "__TEXT,__os_log"]
    static mut _os_log_fmt: [core::ffi::c_char; 25] = unsafe {
        ::core::mem::transmute::<
            [u8; 25],
            [core::ffi::c_char; 25],
        >(*b"kctl_test_getopt: ref %p\0")
    };
    _os_log_internal(
        &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
        &mut _os_log_default as *mut os_log_s as os_log_t,
        OS_LOG_TYPE_DEFAULT,
        _os_log_fmt.as_ptr(),
        kctlref,
    );
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    match opt {
        0 => {
            if *len < ::core::mem::size_of::<core::ffi::c_int>() as usize {
                error = 22 as core::ffi::c_int as errno_t;
            } else {
                *(data as *mut core::ffi::c_int) = optval;
                *len = ::core::mem::size_of::<core::ffi::c_int>() as usize as size_t;
            }
        }
        _ => {
            error = 42 as core::ffi::c_int as errno_t;
        }
    }
    return error;
}
unsafe extern "C" fn kctl_test_send_list(
    mut kctlref: kern_ctl_ref,
    mut unit: u_int32_t,
    mut unitinfo: *mut core::ffi::c_void,
    mut m: mbuf_t,
    mut flags: core::ffi::c_int,
) -> errno_t {
    let mut error: errno_t = 0 as errno_t;
    let mut m_remain: mbuf_ref_t = 0 as mbuf_ref_t;
    let mut unsent_count: uint32_t = 0 as uint32_t;
    error = ctl_enqueuembuf_list(kctlref, unit, m, flags as u_int32_t, &mut m_remain);
    if !m_remain.is_null() {
        let mut tmp: mbuf_ref_t = m_remain;
        while !tmp.is_null() {
            unsent_count = unsent_count.wrapping_add(1 as uint32_t);
            tmp = mbuf_next(tmp as mbuf_t) as mbuf_ref_t;
        }
        mbuf_freem_list(m_remain as mbuf_t);
    }
    if error != 0 as core::ffi::c_int {
        #[link_section = "__TEXT,__os_log"]
        static mut _os_log_fmt: [core::ffi::c_char; 71] = unsafe {
            ::core::mem::transmute::<
                [u8; 71],
                [core::ffi::c_char; 71],
            >(
                *b"kctl_test_send_list: ctl_enqueuembuf_list() error %d unsent packets %u\0",
            )
        };
        _os_log_internal(
            &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
            &mut _os_log_default as *mut os_log_s as os_log_t,
            OS_LOG_TYPE_DEFAULT,
            _os_log_fmt.as_ptr(),
            error,
            unsent_count,
        );
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
    return error;
}
#[export_name = "xnu_rust_shard03_kctl_test_init"]
pub unsafe extern "C" fn kctl_test_init() -> core::ffi::c_int {
    let mut error: errno_t = 0 as errno_t;
    let mut kern_ctl_reg: kern_ctl_reg = kctl_test_reg;
    #[link_section = "__TEXT,__os_log"]
    static mut _os_log_fmt: [core::ffi::c_char; 47] = unsafe {
        ::core::mem::transmute::<
            [u8; 47],
            [core::ffi::c_char; 47],
        >(*b"kctl_test_init ctl_sendsize %u ctl_recvsize %u\0")
    };
    _os_log_internal(
        &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
        &mut _os_log_default as *mut os_log_s as os_log_t,
        OS_LOG_TYPE_DEFAULT,
        _os_log_fmt.as_ptr(),
        kctl_test_reg.ctl_sendsize,
        kctl_test_reg.ctl_recvsize,
    );
    core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    error = ctl_register(&mut kern_ctl_reg, &mut kctl_test_ref);
    if error == 0 as core::ffi::c_int {
        kctl_test_id = kern_ctl_reg.ctl_id;
        #[link_section = "__TEXT,__os_log"]
        static mut _os_log_fmt_0: [core::ffi::c_char; 76] = unsafe {
            ::core::mem::transmute::<
                [u8; 76],
                [core::ffi::c_char; 76],
            >(
                *b"kctl_test_register: OK kctlref %p kctlid %x ctl_sendsize %u ctl_recvsize %u\0",
            )
        };
        _os_log_internal(
            &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
            &mut _os_log_default as *mut os_log_s as os_log_t,
            OS_LOG_TYPE_DEFAULT,
            _os_log_fmt_0.as_ptr(),
            kctl_test_ref,
            kctl_test_id,
            kern_ctl_reg.ctl_sendsize,
            kern_ctl_reg.ctl_recvsize,
        );
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    } else {
        #[link_section = "__TEXT,__os_log"]
        static mut _os_log_fmt_1: [core::ffi::c_char; 29] = unsafe {
            ::core::mem::transmute::<
                [u8; 29],
                [core::ffi::c_char; 29],
            >(*b"kctl_test_register: error %d\0")
        };
        _os_log_internal(
            &mut __dso_handle as *mut *mut core::ffi::c_void as *mut core::ffi::c_void,
            &mut _os_log_default as *mut os_log_s as os_log_t,
            OS_LOG_TYPE_DEFAULT,
            _os_log_fmt_1.as_ptr(),
            error,
        );
        core::sync::atomic::compiler_fence(core::sync::atomic::Ordering::SeqCst);
    }
    return if error == 0 as core::ffi::c_int {
        0 as core::ffi::c_int
    } else {
        5 as core::ffi::c_int
    };
}
