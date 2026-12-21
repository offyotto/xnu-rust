use ::c2rust_bitfields;
extern "C" {
    pub type os_reason;
    pub type workq_aio_s;
    pub type workqueue;
    pub type thread;
    pub type thread_call;
    pub type ipc_pset;
    pub type ipc_port;
    pub type fileproc;
    pub type aio_workq_entry;
    pub type vnode;
    pub type dof_ioctl_data;
    pub type dtrace_helpers;
    pub type dtrace_ptss_page_entry;
    pub type dtrace_ptss_page;
    pub type tty;
    pub type plimit;
    pub type pstats;
    pub type kqwllist;
    pub type kqworkq;
    pub type persona;
    pub type uthread;
    pub type label;
    pub type ucred_rw;
    pub type task;
    pub type uio;
    pub type netem;
    pub type ns_token;
    pub type in6_ifextra;
    pub type in_ifextra;
    pub type udpstat_local;
    pub type tcpstat_local;
    pub type mld_ifinfo;
    pub type igmp_ifinfo;
    pub type if_llreach;
    pub type nstat_counts;
    pub type __kern_packet;
    pub type nexus_netif_adapter;
    pub type pfi_kif;
    pub type in_multi;
    pub type ifnet_filter;
    pub type pktsched_ops;
    pub type bpf_if;
    pub type cfil_info;
    pub type soflow_db;
    pub type flow_divert_pcb;
    pub type socket_filter_entry;
    pub type mem_acct;
    pub type socket_filter;
    pub type domain;
    fn scalable_counter_static_boot_mangle(counter: *mut scalable_counter_t);
    fn scalable_counter_static_init(counter: *mut scalable_counter_t);
    fn dlil_attach_filter(
        _: ifnet_t,
        _: *const iff_filter,
        _: *mut interface_filter_t,
        _: u_int32_t,
    ) -> core::ffi::c_int;
    fn dlil_detach_filter(_: interface_filter_t);
    fn net_add_proto(
        _: *mut protosw,
        _: *mut domain,
        _: core::ffi::c_int,
    ) -> core::ffi::c_int;
    fn net_del_proto(
        _: core::ffi::c_int,
        _: core::ffi::c_int,
        _: *mut domain,
    ) -> core::ffi::c_int;
    fn pffindproto(
        family: core::ffi::c_int,
        protocol: core::ffi::c_int,
        type_0: core::ffi::c_int,
    ) -> *mut protosw;
    fn lck_init_pv();
    fn m_freem(_: *mut mbuf);
    fn m_free(_: *mut mbuf) -> *mut mbuf;
}
pub type __uint8_t = core::ffi::c_uchar;
pub type __uint16_t = core::ffi::c_ushort;
pub type __int32_t = core::ffi::c_int;
pub type __uint32_t = core::ffi::c_uint;
pub type __int64_t = core::ffi::c_longlong;
pub type __darwin_size_t = core::ffi::c_ulong;
pub type __darwin_time_t = core::ffi::c_long;
pub type int8_t = core::ffi::c_schar;
pub type int32_t = core::ffi::c_int;
pub type int64_t = core::ffi::c_longlong;
pub type u_int8_t = core::ffi::c_uchar;
pub type u_int16_t = core::ffi::c_ushort;
pub type u_int32_t = core::ffi::c_uint;
pub type u_int64_t = core::ffi::c_ulonglong;
pub type uintptr_t = core::ffi::c_ulong;
pub type user_addr_t = u_int64_t;
pub type user_ssize_t = int64_t;
pub type __darwin_dev_t = __int32_t;
pub type __darwin_gid_t = __uint32_t;
pub type __darwin_off_t = __int64_t;
pub type __darwin_pid_t = __int32_t;
pub type __darwin_sigset_t = __uint32_t;
pub type __darwin_suseconds_t = __int32_t;
pub type __darwin_uid_t = __uint32_t;
pub type __darwin_uuid_t = [core::ffi::c_uchar; 16];
pub type u_char = core::ffi::c_uchar;
pub type u_short = core::ffi::c_ushort;
pub type u_int = core::ffi::c_uint;
pub type u_long = core::ffi::c_ulong;
pub type u_quad_t = u_int64_t;
pub type caddr_t = *mut core::ffi::c_char;
pub type dev_t = __darwin_dev_t;
pub type gid_t = __darwin_gid_t;
pub type in_port_t = __uint16_t;
pub type pid_t = __darwin_pid_t;
pub type off_t = __darwin_off_t;
pub type uid_t = __darwin_uid_t;
pub type size_t = __darwin_size_t;
pub type errno_t = core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct proc_0 {
    pub c2rust_unnamed: C2RustUnnamed_25,
    pub p_pptr: *mut proc_0,
    pub p_proc_ro: proc_ro_t,
    pub p_ppid: pid_t,
    pub p_pgrpid: pid_t,
    pub p_uid: uid_t,
    pub p_gid: gid_t,
    pub p_ruid: uid_t,
    pub p_rgid: gid_t,
    pub p_svuid: uid_t,
    pub p_svgid: gid_t,
    pub p_sessionid: pid_t,
    pub p_puniqueid: uint64_t,
    pub p_mlock: lck_mtx_t,
    pub p_pid: pid_t,
    pub p_stat: core::ffi::c_char,
    pub p_shutdownstate: core::ffi::c_char,
    pub p_kdebug: core::ffi::c_char,
    pub p_btrace: core::ffi::c_char,
    pub p_pglist: C2RustUnnamed_18,
    pub p_sibling: C2RustUnnamed_17,
    pub p_children: C2RustUnnamed_16,
    pub p_uthlist: C2RustUnnamed_15,
    pub p_hash: smrq_slink,
    pub p_persona: *mut persona,
    pub p_persona_list: C2RustUnnamed_14,
    pub p_ucred_mlock: lck_mtx_t,
    pub p_audit_mlock: lck_mtx_t,
    pub p_fd: filedesc,
    pub p_stats: *mut pstats,
    pub p_limit: C2RustUnnamed_13,
    pub p_pgrp: C2RustUnnamed_9,
    pub p_sigacts: sigacts,
    pub p_slock: lck_spin_t,
    pub p_siglist: core::ffi::c_int,
    pub p_flag: core::ffi::c_uint,
    pub p_lflag: core::ffi::c_uint,
    pub p_listflag: core::ffi::c_uint,
    pub p_ladvflag: core::ffi::c_uint,
    pub p_refcount: os_ref_atomic_t,
    pub p_waitref: os_ref_atomic_t,
    pub p_childrencnt: core::ffi::c_int,
    pub p_parentref: core::ffi::c_int,
    pub p_oppid: pid_t,
    pub p_xstat: u_int,
    pub p_aio_total_count: core::ffi::c_int,
    pub p_realtimer: itimerval,
    pub p_rtime: timeval,
    pub p_vtimer_user: itimerval,
    pub p_vtimer_prof: itimerval,
    pub p_rlim_cpu: timeval,
    pub p_debugger: core::ffi::c_int,
    pub sigwait: boolean_t,
    pub sigwait_thread: *mut core::ffi::c_void,
    pub exit_thread: *mut core::ffi::c_void,
    pub si_pid: pid_t,
    pub si_status: u_int,
    pub si_code: u_int,
    pub si_uid: uid_t,
    pub vm_shm: *mut core::ffi::c_void,
    pub p_ractive: core::ffi::c_int,
    pub p_responsible_pid: pid_t,
    pub p_dtrace_probes: core::ffi::c_int,
    pub p_dtrace_count: u_int,
    pub p_dtrace_stop: uint8_t,
    pub p_dtrace_argv: user_addr_t,
    pub p_dtrace_envp: user_addr_t,
    pub p_dtrace_sprlock: lck_mtx_t,
    pub p_dtrace_ptss_pages: *mut dtrace_ptss_page,
    pub p_dtrace_ptss_free_list: *mut dtrace_ptss_page_entry,
    pub p_dtrace_helpers: *mut dtrace_helpers,
    pub p_dtrace_lazy_dofs: *mut dof_ioctl_data,
    pub c2rust_unnamed_0: C2RustUnnamed_7,
    pub p_aio_activeq: C2RustUnnamed_6,
    pub p_aio_doneq: C2RustUnnamed_5,
    pub p_klist: klist,
    pub p_ru: *mut rusage_superset,
    pub p_signalholder: thread_t,
    pub p_transholder: thread_t,
    pub p_sigwaitcnt: core::ffi::c_int,
    pub p_acflag: u_short,
    pub p_vfs_iopolicy: u_short,
    pub p_threadstart: user_addr_t,
    pub p_wqthread: user_addr_t,
    pub p_pthsize: core::ffi::c_int,
    pub p_pth_tsd_offset: uint32_t,
    pub p_stack_addr_hint: user_addr_t,
    pub p_wqptr: *mut workqueue,
    pub p_aio_wqptr: *mut workq_aio_s,
    pub p_start: timeval,
    pub p_rcall: *mut core::ffi::c_void,
    pub p_pthhash: *mut core::ffi::c_void,
    pub was_throttled: uint64_t,
    pub did_throttle: uint64_t,
    pub p_dispatchqueue_offset: uint64_t,
    pub p_dispatchqueue_serialno_offset: uint64_t,
    pub p_dispatchqueue_label_offset: uint64_t,
    pub p_return_to_kernel_offset: uint64_t,
    pub p_mach_thread_self_offset: uint64_t,
    pub p_pthread_wq_quantum_offset: uint64_t,
    pub vm_pressure_last_notify_tstamp: timeval,
    pub p_crash_behavior: uint8_t,
    pub p_posix_spawn_failed: bool,
    pub p_disallow_map_with_linking: bool,
    pub p_memstat_state: uint32_t,
    pub p_memstat_effectivepriority: int32_t,
    pub p_memstat_requestedpriority: int32_t,
    pub p_memstat_assertionpriority: int32_t,
    pub p_memstat_dirty: uint32_t,
    pub p_memstat_list: C2RustUnnamed,
    pub p_memstat_userdata: uint64_t,
    pub p_memstat_idledeadline: uint64_t,
    pub p_memstat_prio_start: uint64_t,
    pub p_memstat_idle_delta: uint64_t,
    pub p_memstat_memlimit: int32_t,
    pub p_memstat_memlimit_active: int32_t,
    pub p_memstat_memlimit_inactive: int32_t,
    pub p_memstat_relaunch_flags: int32_t,
    pub p_user_faults: uint32_t,
    pub p_memlimit_increase: uint32_t,
    pub p_crash_behavior_deadline: uint64_t,
    pub p_crash_count: uint32_t,
    pub p_throttle_timeout: uint32_t,
    pub p_exit_reason: *mut os_reason,
    pub p_user_data: uint64_t,
    pub p_subsystem_root_path: *mut core::ffi::c_char,
}
pub type uint64_t = u_int64_t;
pub type uint32_t = u_int32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed {
    pub tqe_next: *mut proc_0,
    pub tqe_prev: *mut *mut proc_0,
}
pub type uint8_t = u_int8_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timeval {
    pub tv_sec: __darwin_time_t,
    pub tv_usec: __darwin_suseconds_t,
}
pub type thread_t = *mut thread;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rusage_superset {
    pub ru: rusage,
    pub ri: rusage_info_current,
}
pub type rusage_info_current = rusage_info_v6;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rusage_info_v6 {
    pub ri_uuid: [uint8_t; 16],
    pub ri_user_time: uint64_t,
    pub ri_system_time: uint64_t,
    pub ri_pkg_idle_wkups: uint64_t,
    pub ri_interrupt_wkups: uint64_t,
    pub ri_pageins: uint64_t,
    pub ri_wired_size: uint64_t,
    pub ri_resident_size: uint64_t,
    pub ri_phys_footprint: uint64_t,
    pub ri_proc_start_abstime: uint64_t,
    pub ri_proc_exit_abstime: uint64_t,
    pub ri_child_user_time: uint64_t,
    pub ri_child_system_time: uint64_t,
    pub ri_child_pkg_idle_wkups: uint64_t,
    pub ri_child_interrupt_wkups: uint64_t,
    pub ri_child_pageins: uint64_t,
    pub ri_child_elapsed_abstime: uint64_t,
    pub ri_diskio_bytesread: uint64_t,
    pub ri_diskio_byteswritten: uint64_t,
    pub ri_cpu_time_qos_default: uint64_t,
    pub ri_cpu_time_qos_maintenance: uint64_t,
    pub ri_cpu_time_qos_background: uint64_t,
    pub ri_cpu_time_qos_utility: uint64_t,
    pub ri_cpu_time_qos_legacy: uint64_t,
    pub ri_cpu_time_qos_user_initiated: uint64_t,
    pub ri_cpu_time_qos_user_interactive: uint64_t,
    pub ri_billed_system_time: uint64_t,
    pub ri_serviced_system_time: uint64_t,
    pub ri_logical_writes: uint64_t,
    pub ri_lifetime_max_phys_footprint: uint64_t,
    pub ri_instructions: uint64_t,
    pub ri_cycles: uint64_t,
    pub ri_billed_energy: uint64_t,
    pub ri_serviced_energy: uint64_t,
    pub ri_interval_max_phys_footprint: uint64_t,
    pub ri_runnable_time: uint64_t,
    pub ri_flags: uint64_t,
    pub ri_user_ptime: uint64_t,
    pub ri_system_ptime: uint64_t,
    pub ri_pinstructions: uint64_t,
    pub ri_pcycles: uint64_t,
    pub ri_energy_nj: uint64_t,
    pub ri_penergy_nj: uint64_t,
    pub ri_secure_time_in_system: uint64_t,
    pub ri_secure_ptime_in_system: uint64_t,
    pub ri_neural_footprint: uint64_t,
    pub ri_lifetime_max_neural_footprint: uint64_t,
    pub ri_interval_max_neural_footprint: uint64_t,
    pub ri_reserved: [uint64_t; 9],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rusage {
    pub ru_utime: timeval,
    pub ru_stime: timeval,
    pub ru_maxrss: core::ffi::c_long,
    pub ru_ixrss: core::ffi::c_long,
    pub ru_idrss: core::ffi::c_long,
    pub ru_isrss: core::ffi::c_long,
    pub ru_minflt: core::ffi::c_long,
    pub ru_majflt: core::ffi::c_long,
    pub ru_nswap: core::ffi::c_long,
    pub ru_inblock: core::ffi::c_long,
    pub ru_oublock: core::ffi::c_long,
    pub ru_msgsnd: core::ffi::c_long,
    pub ru_msgrcv: core::ffi::c_long,
    pub ru_nsignals: core::ffi::c_long,
    pub ru_nvcsw: core::ffi::c_long,
    pub ru_nivcsw: core::ffi::c_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct klist {
    pub slh_first: *mut knote,
}
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct knote {
    pub kn_tqe: C2RustUnnamed_4,
    pub kn_link: C2RustUnnamed_3,
    pub kn_selnext: C2RustUnnamed_2,
    #[bitfield(name = "kn_status", ty = "kn_status_t", bits = "0..=11")]
    #[bitfield(name = "kn_qos_index", ty = "uintptr_t", bits = "12..=15")]
    #[bitfield(name = "kn_qos_override", ty = "uintptr_t", bits = "16..=18")]
    #[bitfield(name = "kn_is_fd", ty = "uintptr_t", bits = "19..=19")]
    #[bitfield(name = "kn_vnode_kqok", ty = "uintptr_t", bits = "20..=20")]
    #[bitfield(name = "kn_vnode_use_ofst", ty = "uintptr_t", bits = "21..=21")]
    #[bitfield(name = "kn_kq_packed", ty = "uintptr_t", bits = "22..=63")]
    pub kn_status_kn_qos_index_kn_qos_override_kn_is_fd_kn_vnode_kqok_kn_vnode_use_ofst_kn_kq_packed: [u8; 8],
    pub c2rust_unnamed: C2RustUnnamed_1,
    pub c2rust_unnamed_0: C2RustUnnamed_0,
    pub kn_kevent: kevent_internal_s,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kevent_internal_s {
    pub kei_ident: uint64_t,
    pub kei_filter: int8_t,
    pub kei_filtid: uint8_t,
    pub kei_flags: uint16_t,
    pub kei_qos: int32_t,
    pub kei_udata: uint64_t,
    pub kei_fflags: uint32_t,
    pub kei_sfflags: uint32_t,
    pub kei_sdata: int64_t,
    pub kei_ext: [uint64_t; 4],
}
pub type uint16_t = u_int16_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_0 {
    pub kn_fp: *mut fileproc,
    pub kn_proc: *mut proc_0,
    pub kn_ipc_port: *mut ipc_port,
    pub kn_ipc_pset: *mut ipc_pset,
    pub kn_thcall: *mut thread_call,
    pub kn_thread: *mut thread,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_1 {
    pub kn_hook: uintptr_t,
    pub kn_hook32: uint32_t,
}
pub type kn_status_t = uint16_t;
pub const KN_SUPPRESSED: kn_status_t = 2048;
pub const KN_VANISHED: kn_status_t = 1024;
pub const KN_REQVANISH: kn_status_t = 512;
pub const KN_MERGE_QOS: kn_status_t = 256;
pub const KN_DEFERDELETE: kn_status_t = 128;
pub const KN_POSTING: kn_status_t = 32;
pub const KN_LOCKED: kn_status_t = 16;
pub const KN_DROPPING: kn_status_t = 8;
pub const KN_DISABLED: kn_status_t = 4;
pub const KN_QUEUED: kn_status_t = 2;
pub const KN_ACTIVE: kn_status_t = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_2 {
    pub sle_next: *mut knote,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_3 {
    pub sle_next: *mut knote,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_4 {
    pub tqe_next: *mut knote,
    pub tqe_prev: *mut *mut knote,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_5 {
    pub tqh_first: *mut aio_workq_entry,
    pub tqh_last: *mut *mut aio_workq_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_6 {
    pub tqh_first: *mut aio_workq_entry,
    pub tqh_last: *mut *mut aio_workq_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_7 {
    pub c2rust_unnamed: C2RustUnnamed_8,
    pub p_forkcopy: proc_forkcopy_data,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct proc_forkcopy_data {
    pub p_argslen: u_int,
    pub p_argc: core::ffi::c_int,
    pub user_stack: user_addr_t,
    pub p_textvp: *mut vnode,
    pub p_textoff: off_t,
    pub p_sigmask: sigset_t,
    pub p_sigignore: sigset_t,
    pub p_sigcatch: sigset_t,
    pub p_workq_allow_sigmask: sigset_t,
    pub p_priority: u_char,
    pub p_resv0: u_char,
    pub p_nice: core::ffi::c_char,
    pub p_resv1: u_char,
    pub p_comm: command_t,
    pub p_name: proc_name_t,
    pub p_xhighbits: uint8_t,
    pub p_contproc: pid_t,
    pub p_pcaction: uint32_t,
    pub p_uuid: [uint8_t; 16],
    pub p_responsible_uuid: [uint8_t; 16],
    pub p_cputype: cpu_type_t,
    pub p_cpusubtype: cpu_subtype_t,
}
pub type cpu_subtype_t = integer_t;
pub type integer_t = core::ffi::c_int;
pub type cpu_type_t = integer_t;
pub type proc_name_t = [core::ffi::c_char; 33];
pub type command_t = [core::ffi::c_char; 17];
pub type sigset_t = __darwin_sigset_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_8 {
    pub p_argslen: u_int,
    pub p_argc: core::ffi::c_int,
    pub user_stack: user_addr_t,
    pub p_textvp: *mut vnode,
    pub p_textoff: off_t,
    pub p_sigmask: sigset_t,
    pub p_sigignore: sigset_t,
    pub p_sigcatch: sigset_t,
    pub p_workq_allow_sigmask: sigset_t,
    pub p_priority: u_char,
    pub p_resv0: u_char,
    pub p_nice: core::ffi::c_char,
    pub p_resv1: u_char,
    pub p_comm: command_t,
    pub p_name: proc_name_t,
    pub p_xhighbits: uint8_t,
    pub p_contproc: pid_t,
    pub p_pcaction: uint32_t,
    pub p_uuid: [uint8_t; 16],
    pub p_responsible_uuid: [uint8_t; 16],
    pub p_cputype: cpu_type_t,
    pub p_cpusubtype: cpu_subtype_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lck_mtx_t {
    pub opaque: [core::ffi::c_ulong; 2],
}
pub type boolean_t = core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct itimerval {
    pub it_interval: timeval,
    pub it_value: timeval,
}
pub type os_ref_atomic_t = os_ref_count_t;
pub type os_ref_count_t = uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lck_spin_t {
    pub opaque: [core::ffi::c_ulong; 10],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sigacts {
    pub ps_sigact: [user_addr_t; 32],
    pub ps_trampact: [user_addr_t; 32],
    pub ps_catchmask: [sigset_t; 32],
    pub ps_sigonstack: sigset_t,
    pub ps_sigintr: sigset_t,
    pub ps_sigreset: sigset_t,
    pub ps_signodefer: sigset_t,
    pub ps_siginfo: sigset_t,
    pub ps_oldmask: sigset_t,
    pub ps_sigreturn_validation: uint32_t,
    pub ps_flags: core::ffi::c_int,
    pub ps_sig: core::ffi::c_int,
    pub ps_code: core::ffi::c_int,
    pub ps_addr: core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_9 {
    pub __smr_ptr: *mut pgrp,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pgrp {
    pub c2rust_unnamed: C2RustUnnamed_12,
    pub pg_hash: smrq_slink,
    pub pg_members: C2RustUnnamed_11,
    pub pg_session: *mut session,
    pub pg_id: pid_t,
    pub pg_jobc: core::ffi::c_int,
    pub pg_refcount: os_ref_atomic_t,
    pub pg_hashref: os_ref_atomic_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct session {
    pub s_mlock: lck_mtx_t,
    pub s_hash: C2RustUnnamed_10,
    pub s_leader: *mut proc_0,
    pub s_ttyvp: *mut vnode,
    pub s_ttyp: *mut tty,
    pub s_ttyvid: uint32_t,
    pub s_ttypgrpid: pid_t,
    pub s_ttydev: dev_t,
    pub s_sid: pid_t,
    pub s_refcount: os_ref_atomic_t,
    pub s_login: [core::ffi::c_char; 255],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_10 {
    pub le_next: *mut session,
    pub le_prev: *mut *mut session,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_11 {
    pub lh_first: *mut proc_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smrq_slink {
    pub next: __smrq_slink_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct __smrq_slink_t {
    pub __smr_ptr: *mut smrq_slink,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_12 {
    pub pg_mlock: lck_mtx_t,
    pub pg_smr_node: smr_node,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct smr_node {
    pub smrn_next: *mut smr_node,
    pub smrn_cb: smr_cb_t,
}
pub type smr_cb_t = Option<unsafe extern "C" fn(smr_node_t) -> ()>;
pub type smr_node_t = *mut smr_node;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_13 {
    pub __smr_ptr: *mut plimit,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct filedesc {
    pub fd_lock: lck_mtx_t,
    pub fd_fpdrainwait: uint8_t,
    pub fd_flags: filedesc_flags_t,
    pub fd_cmask: u_short,
    pub fd_nfiles: core::ffi::c_int,
    pub fd_afterlast: core::ffi::c_int,
    pub fd_freefile: core::ffi::c_int,
    pub fd_nfiles_open: core::ffi::c_int,
    pub fd_nfiles_soft_limit: core::ffi::c_int,
    pub fd_nfiles_hard_limit: core::ffi::c_int,
    pub num_kqwls: core::ffi::c_int,
    pub kqwl_dyn_soft_limit: core::ffi::c_int,
    pub kqwl_dyn_hard_limit: core::ffi::c_int,
    pub fd_knlistsize: core::ffi::c_int,
    pub unused_padding: core::ffi::c_int,
    pub fd_ofiles: *mut *mut fileproc,
    pub fd_ofileflags: *mut core::ffi::c_char,
    pub fd_knlist: *mut klist,
    pub fd_wqkqueue: *mut kqworkq,
    pub fd_cdir: *mut vnode,
    pub fd_rdir: *mut vnode,
    pub fd_dirs_lock: lck_rw_t,
    pub fd_kqhashlock: lck_mtx_t,
    pub fd_kqhashmask: u_long,
    pub fd_kqhash: *mut kqwllist,
    pub fd_knhashlock: lck_mtx_t,
    pub fd_knhashmask: u_long,
    pub fd_knhash: *mut klist,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct lck_rw_t {
    pub opaque: [uintptr_t; 2],
}
pub type filedesc_flags_t = uint8_t;
pub const KQWL_ABOVE_HARD_LIMIT: filedesc_flags_t = 32;
pub const KQWL_ABOVE_SOFT_LIMIT: filedesc_flags_t = 16;
pub const FD_ABOVE_HARD_LIMIT: filedesc_flags_t = 8;
pub const FD_ABOVE_SOFT_LIMIT: filedesc_flags_t = 4;
pub const FD_WORKLOOP: filedesc_flags_t = 2;
pub const FD_CHROOT: filedesc_flags_t = 1;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_14 {
    pub le_next: *mut proc_0,
    pub le_prev: *mut *mut proc_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_15 {
    pub tqh_first: *mut uthread,
    pub tqh_last: *mut *mut uthread,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_16 {
    pub lh_first: *mut proc_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_17 {
    pub le_next: *mut proc_0,
    pub le_prev: *mut *mut proc_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_18 {
    pub le_next: *mut proc_0,
    pub le_prev: *mut *mut proc_0,
}
pub type proc_ro_t = *mut proc_ro;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct proc_ro {
    pub pr_proc: *mut proc_0,
    pub pr_task: *mut task,
    pub c2rust_unnamed: C2RustUnnamed_21,
    pub c2rust_unnamed_0: C2RustUnnamed_19,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_19 {
    pub c2rust_unnamed: C2RustUnnamed_20,
    pub task_data: task_ro_data,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct task_ro_data {
    pub task_tokens: task_token_ro_data,
    pub task_filters: task_filter_ro_data,
    pub t_flags_ro: uint32_t,
    pub task_control_port_options: task_control_port_options_t,
}
pub type task_control_port_options_t = uint32_t;
pub const TASK_CONTROL_PORT_IMMOVABLE_MASK: task_control_port_options_t = 3;
pub const TASK_CONTROL_PORT_IMMOVABLE_HARD: task_control_port_options_t = 2;
pub const TASK_CONTROL_PORT_IMMOVABLE_SOFT: task_control_port_options_t = 1;
pub const TASK_CONTROL_PORT_OPTIONS_NONE: task_control_port_options_t = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct task_filter_ro_data {
    pub mach_trap_filter_mask: *mut uint8_t,
    pub mach_kobj_filter_mask: *mut uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct task_token_ro_data {
    pub sec_token: security_token_t,
    pub audit_token: audit_token_t,
}
#[derive(Copy, Clone)]
#[repr(C, packed(4))]
pub struct audit_token_t {
    pub val: [core::ffi::c_uint; 8],
}
#[derive(Copy, Clone)]
#[repr(C, packed(4))]
pub struct security_token_t {
    pub val: [core::ffi::c_uint; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_20 {
    pub task_tokens: task_token_ro_data,
    pub task_filters: task_filter_ro_data,
    pub t_flags_ro: uint32_t,
    pub task_control_port_options: task_control_port_options_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_21 {
    pub c2rust_unnamed: C2RustUnnamed_23,
    pub proc_data: proc_ro_data,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct proc_ro_data {
    pub p_uniqueid: uint64_t,
    pub p_idversion: core::ffi::c_int,
    pub p_orig_ppid: pid_t,
    pub p_orig_ppidversion: core::ffi::c_int,
    pub p_csflags: uint32_t,
    pub p_ucred: C2RustUnnamed_22,
    pub syscall_filter_mask: *mut uint8_t,
    pub p_platform_data: proc_platform_ro_data,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct proc_platform_ro_data {
    pub p_platform: uint32_t,
    pub p_min_sdk: uint32_t,
    pub p_sdk: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_22 {
    pub __smr_ptr: *mut ucred,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ucred {
    pub cr_rw: *mut ucred_rw,
    pub cr_unused: *mut core::ffi::c_void,
    pub cr_ref: u_long,
    pub cr_posix: posix_cred,
    pub cr_label: *mut label,
    pub cr_audit: au_session,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct au_session {
    pub as_aia_p: *mut auditinfo_addr_t,
    pub as_mask: au_mask_t,
}
pub type au_mask_t = au_mask;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct au_mask {
    pub am_success: core::ffi::c_uint,
    pub am_failure: core::ffi::c_uint,
}
pub type auditinfo_addr_t = auditinfo_addr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct auditinfo_addr {
    pub ai_auid: au_id_t,
    pub ai_mask: au_mask_t,
    pub ai_termid: au_tid_addr_t,
    pub ai_asid: au_asid_t,
    pub ai_flags: au_asflgs_t,
}
pub type au_asflgs_t = u_int64_t;
pub type au_asid_t = pid_t;
pub type au_tid_addr_t = au_tid_addr;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct au_tid_addr {
    pub at_port: dev_t,
    pub at_type: u_int32_t,
    pub at_addr: [u_int32_t; 4],
}
pub type au_id_t = uid_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct posix_cred {
    pub cr_uid: uid_t,
    pub cr_ruid: uid_t,
    pub cr_svuid: uid_t,
    pub cr_ngroups: u_short,
    pub __cr_padding: u_short,
    pub cr_groups: [gid_t; 16],
    pub cr_rgid: gid_t,
    pub cr_svgid: gid_t,
    pub cr_gmuid: uid_t,
    pub cr_flags: core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_23 {
    pub p_uniqueid: uint64_t,
    pub p_idversion: core::ffi::c_int,
    pub p_orig_ppid: pid_t,
    pub p_orig_ppidversion: core::ffi::c_int,
    pub p_csflags: uint32_t,
    pub p_ucred: C2RustUnnamed_24,
    pub syscall_filter_mask: *mut uint8_t,
    pub p_platform_data: proc_platform_ro_data,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_24 {
    pub __smr_ptr: *mut ucred,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_25 {
    pub p_list: C2RustUnnamed_26,
    pub p_smr_node: smr_node,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_26 {
    pub le_next: *mut proc_0,
    pub le_prev: *mut *mut proc_0,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifnet {
    pub if_lock: lck_rw_t,
    pub if_softc: *mut core::ffi::c_void,
    pub if_name: *const core::ffi::c_char,
    pub if_xname: *const core::ffi::c_char,
    pub if_desc: if_description,
    pub if_link: C2RustUnnamed_72,
    pub if_detaching_link: C2RustUnnamed_71,
    pub if_ordered_link: C2RustUnnamed_70,
    pub if_ref_lock: lck_mtx_t,
    pub if_refflags: u_int32_t,
    pub if_refio: os_refcnt_t,
    pub if_threads_pending: u_int32_t,
    pub if_datamov: os_ref_atomic_t,
    pub if_suspend: u_int32_t,
    pub if_addrhead: ifaddrhead,
    pub if_lladdr: *mut ifaddr,
    pub if_qosmarking_mode: u_int32_t,
    pub if_pcount: core::ffi::c_int,
    pub if_bpf: *mut bpf_if,
    pub if_index: u_short,
    pub if_unit: core::ffi::c_short,
    pub if_timer: core::ffi::c_short,
    pub if_flags: core::ffi::c_short,
    pub if_eflags: u_int32_t,
    pub if_xflags: u_int32_t,
    pub if_capabilities: core::ffi::c_int,
    pub if_capenable: core::ffi::c_int,
    pub if_linkmib: *mut core::ffi::c_void,
    pub if_linkmiblen: uint32_t,
    pub if_data: if_data_internal,
    pub if_family: ifnet_family_t,
    pub if_subfamily: ifnet_subfamily_t,
    pub peer_egress_functional_type: u_int32_t,
    pub if_family_cookie: uintptr_t,
    pub if_input_dlil: dlil_input_func,
    pub if_output_dlil: dlil_output_func,
    pub if_start: ifnet_start_func,
    pub if_output: ifnet_output_func,
    pub if_pre_enqueue: ifnet_pre_enqueue_func,
    pub if_output_ctl: ifnet_ctl_func,
    pub if_input_poll: ifnet_input_poll_func,
    pub if_input_ctl: ifnet_ctl_func,
    pub if_ioctl: ifnet_ioctl_func,
    pub if_set_bpf_tap: ifnet_set_bpf_tap,
    pub if_free: ifnet_detached_func,
    pub if_demux: ifnet_demux_func,
    pub if_event: ifnet_event_func,
    pub if_framer_legacy: ifnet_framer_func,
    pub if_framer: ifnet_framer_extended_func,
    pub if_add_proto: ifnet_add_proto_func,
    pub if_del_proto: ifnet_del_proto_func,
    pub if_check_multi: ifnet_check_multi,
    pub if_proto_hash_count: size_t,
    pub if_proto_hash: *mut proto_hash_entry,
    pub if_detach: ifnet_detached_func,
    pub if_flowhash: u_int32_t,
    pub if_start_lock: lck_mtx_t,
    pub if_start_flags: u_int32_t,
    pub if_start_req: u_int32_t,
    pub if_start_embryonic: u_int8_t,
    pub if_start_active: u_int8_t,
    pub if_start_delayed: u_int16_t,
    pub if_start_delay_qlen: u_int16_t,
    pub if_start_delay_idle: u_int16_t,
    pub if_start_delay_swin: u_int64_t,
    pub if_start_delay_cnt: u_int32_t,
    pub if_start_delay_timeout: u_int32_t,
    pub if_start_cycle: timespec,
    pub if_start_thread: *mut thread,
    pub if_snd: *mut ifclassq,
    pub if_output_sched_model: u_int32_t,
    pub if_output_bw: if_bandwidths,
    pub if_input_bw: if_bandwidths,
    pub if_output_lt: if_latencies,
    pub if_input_lt: if_latencies,
    pub if_flt_lock: lck_mtx_t,
    pub if_flt_busy: u_int32_t,
    pub if_flt_waiters: u_int32_t,
    pub if_flt_head: ifnet_filter_head,
    pub if_flt_non_os_count: uint32_t,
    pub if_flt_no_tso_count: uint32_t,
    pub if_multiaddrs: ifmultihead,
    pub if_updatemcasts: u_int32_t,
    pub if_amcount: core::ffi::c_int,
    pub if_addrconfig_lock: lck_mtx_t,
    pub if_allhostsinm: *mut in_multi,
    pub if_poll_lock: lck_mtx_t,
    pub rxpoll_params: if_poll_params,
    pub if_inp: *mut dlil_threading_info,
    pub if_dt_tcall: thread_call_t,
    pub if_broadcast: C2RustUnnamed_62,
    pub if_pf_kif: *mut pfi_kif,
    pub if_na_ops: *mut nexus_ifnet_ops,
    pub if_na: *mut nexus_netif_adapter,
    pub if_nx_netif: if_nexus_netif,
    pub if_nx_flowswitch: if_nexus_flowswitch,
    pub if_tx_headroom: uint16_t,
    pub if_tx_trailer: uint16_t,
    pub if_rx_mit_ival: uint32_t,
    pub if_start_waiters: uint32_t,
    pub if_save_start: ifnet_start_func,
    pub if_save_output: ifnet_output_func,
    pub if_fsw_rx_cb: ifnet_fsw_rx_cb_t,
    pub if_fsw_rx_cb_arg: *mut core::ffi::c_void,
    pub if_fsw_rx_cb_ref: uint32_t,
    pub if_delegate_parent_ref: uint32_t,
    pub if_delegate_parent: *mut ifnet,
    pub if_delegate_lock: lck_mtx_t,
    pub if_detach_notify: ifnet_detach_notify_cb_t,
    pub if_detach_notify_arg: *mut core::ffi::c_void,
    pub if_cached_route_lock: lck_mtx_t,
    pub if_fwd_cacheok: u_int32_t,
    pub if_fwd_route: route,
    pub if_src_route: route,
    pub if_src_route6: route_in6,
    pub if_llreach_lock: lck_rw_t,
    pub if_ll_srcs: ll_reach_tree,
    pub if_bridge: *mut core::ffi::c_void,
    pub if_idle_flags: u_int32_t,
    pub if_idle_new_flags: u_int32_t,
    pub if_idle_new_flags_mask: u_int32_t,
    pub if_route_refcnt: u_int32_t,
    pub if_rt_sendts: u_int32_t,
    pub if_tc: if_traffic_class,
    pub if_igi: *mut igmp_ifinfo,
    pub if_mli: *mut mld_ifinfo,
    pub if_tcp_stat: *mut tcpstat_local,
    pub if_udp_stat: *mut udpstat_local,
    pub if_log: C2RustUnnamed_32,
    pub if_delegated: C2RustUnnamed_31,
    pub if_agentids: *mut uuid_t,
    pub if_agentcount: u_int32_t,
    pub if_low_power_gencnt: uint32_t,
    pub if_generation: u_int32_t,
    pub if_fg_sendts: u_int32_t,
    pub if_data_threshold: u_int64_t,
    pub if_sndbyte_total: int64_t,
    pub if_sndbyte_unsent: int64_t,
    pub if_unsent_data_cnt: uint32_t,
    pub if_inet6_ioctl_busy: boolean_t,
    pub if_inet6_ioctl_lock: lck_mtx_t,
    pub if_inetdata_lock: lck_rw_t,
    pub if_inetdata: *mut in_ifextra,
    pub if_inet6data_lock: lck_rw_t,
    pub if_inet6data: *mut in6_ifextra,
    pub if_link_status_lock: lck_rw_t,
    pub if_link_status: *mut if_link_status,
    pub if_interface_state: if_interface_state,
    pub if_link_heuristics_start_time: uint64_t,
    pub if_congested_link_start_time: uint64_t,
    pub if_lqmstate_start_time: uint64_t,
    pub if_link_heuristics_tcall: thread_call_t,
    pub if_ipv4_stat: *mut if_tcp_ecn_stat,
    pub if_ipv6_stat: *mut if_tcp_ecn_stat,
    pub if_netns_tokens: C2RustUnnamed_27,
    pub if_lim_stat: if_lim_perf_stat,
    pub if_tcp_kao_max: uint32_t,
    pub if_tcp_kao_cnt: uint32_t,
    pub if_input_netem: *mut netem,
    pub if_output_netem: *mut netem,
    pub if_ipv6_router_mode: ipv6_router_mode_t,
    pub if_estimated_up_bucket: u_int8_t,
    pub if_estimated_down_bucket: u_int8_t,
    pub if_radio_type: u_int8_t,
    pub if_radio_channel: u_int8_t,
    pub network_id: [uint8_t; 32],
    pub network_id_len: uint8_t,
    pub if_l4s_mode: uint8_t,
    pub if_mcast_add_signaled: atomic_bool,
    pub if_mcast_del_signaled: atomic_bool,
    pub if_inet_traffic_rule_count: uint32_t,
    pub if_eth_traffic_rule_count: uint32_t,
    pub if_traffic_rule_genid: uint32_t,
    pub if_creation_generation_id: uint64_t,
}
pub type atomic_bool = bool;
pub type ipv6_router_mode_t = u_int8_t;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct if_lim_perf_stat {
    pub lim_dl_max_bandwidth: u_int64_t,
    pub lim_ul_max_bandwidth: u_int64_t,
    pub lim_total_txpkts: u_int64_t,
    pub lim_total_rxpkts: u_int64_t,
    pub lim_total_retxpkts: u_int64_t,
    pub lim_packet_loss_percent: u_int64_t,
    pub lim_total_oopkts: u_int64_t,
    pub lim_packet_ooo_percent: u_int64_t,
    pub lim_rtt_variance: u_int64_t,
    pub lim_rtt_average: u_int64_t,
    pub lim_rtt_min: u_int64_t,
    pub lim_conn_timeouts: u_int64_t,
    pub lim_conn_attempts: u_int64_t,
    pub lim_conn_timeout_percent: u_int64_t,
    pub lim_bk_txpkts: u_int64_t,
    #[bitfield(name = "lim_dl_detected", ty = "u_int64_t", bits = "0..=0")]
    #[bitfield(name = "lim_ul_detected", ty = "u_int64_t", bits = "1..=1")]
    pub lim_dl_detected_lim_ul_detected: [u8; 1],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 7],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_27 {
    pub lh_first: *mut ns_token,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_tcp_ecn_stat {
    pub timestamp: u_int64_t,
    pub ecn_client_setup: u_int64_t,
    pub ecn_server_setup: u_int64_t,
    pub ecn_client_success: u_int64_t,
    pub ecn_server_success: u_int64_t,
    pub ecn_peer_nosupport: u_int64_t,
    pub ecn_syn_lost: u_int64_t,
    pub ecn_synack_lost: u_int64_t,
    pub ecn_recv_ce: u_int64_t,
    pub ecn_recv_ece: u_int64_t,
    pub ecn_conn_recv_ce: u_int64_t,
    pub ecn_conn_recv_ece: u_int64_t,
    pub ecn_conn_plnoce: u_int64_t,
    pub ecn_conn_plce: u_int64_t,
    pub ecn_conn_noplce: u_int64_t,
    pub ecn_fallback_synloss: u_int64_t,
    pub ecn_fallback_reorder: u_int64_t,
    pub ecn_fallback_ce: u_int64_t,
    pub ecn_off_conn: u_int64_t,
    pub ecn_total_conn: u_int64_t,
    pub ecn_fallback_droprst: u_int64_t,
    pub ecn_fallback_droprxmt: u_int64_t,
    pub ecn_fallback_synrst: u_int64_t,
    pub ecn_on: if_tcp_ecn_perf_stat,
    pub ecn_off: if_tcp_ecn_perf_stat,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_tcp_ecn_perf_stat {
    pub total_txpkts: u_int64_t,
    pub total_rxmitpkts: u_int64_t,
    pub total_rxpkts: u_int64_t,
    pub total_oopkts: u_int64_t,
    pub total_reorderpkts: u_int64_t,
    pub rtt_avg: u_int64_t,
    pub rtt_var: u_int64_t,
    pub sack_episodes: u_int64_t,
    pub rxmit_drop: u_int64_t,
    pub rst_drop: u_int64_t,
    pub oo_percent: u_int64_t,
    pub reorder_percent: u_int64_t,
    pub rxmit_percent: u_int64_t,
}
pub type thread_call_t = *mut thread_call;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_interface_state {
    pub valid_bitmask: u_int8_t,
    pub rrc_state: u_int8_t,
    pub lqm_state: int8_t,
    pub interface_availability: u_int8_t,
}
#[derive(Copy, Clone)]
#[repr(C, packed(4))]
pub struct if_link_status {
    pub ifsr_version: u_int32_t,
    pub ifsr_len: u_int32_t,
    pub ifsr_u: C2RustUnnamed_28,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_28 {
    pub ifsr_cell: if_cellular_status,
    pub ifsr_wifi: if_wifi_status,
}
#[derive(Copy, Clone)]
#[repr(C, packed(4))]
pub struct if_wifi_status {
    pub if_wifi_u: C2RustUnnamed_29,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_29 {
    pub if_status_v1: if_wifi_status_v1,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct if_wifi_status_v1 {
    pub valid_bitmask: u_int32_t,
    pub link_quality_metric: u_int32_t,
    pub ul_effective_bandwidth: u_int32_t,
    pub ul_max_bandwidth: u_int32_t,
    pub ul_min_latency: u_int32_t,
    pub ul_effective_latency: u_int32_t,
    pub ul_max_latency: u_int32_t,
    pub ul_retxt_level: u_int32_t,
    pub ul_bytes_lost: u_int32_t,
    pub ul_error_rate: u_int32_t,
    pub dl_effective_bandwidth: u_int32_t,
    pub dl_max_bandwidth: u_int32_t,
    pub dl_min_latency: u_int32_t,
    pub dl_effective_latency: u_int32_t,
    pub dl_max_latency: u_int32_t,
    pub dl_error_rate: u_int32_t,
    pub config_frequency: u_int32_t,
    pub config_multicast_rate: u_int32_t,
    pub scan_count: u_int32_t,
    pub scan_duration: u_int32_t,
    pub reserved_1: u_int64_t,
    pub reserved_2: u_int64_t,
    pub reserved_3: u_int64_t,
    pub reserved_4: u_int64_t,
}
#[derive(Copy, Clone)]
#[repr(C, packed(4))]
pub struct if_cellular_status {
    pub if_cell_u: C2RustUnnamed_30,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_30 {
    pub if_status_v1: if_cellular_status_v1,
}
#[derive(Copy, Clone)]
#[repr(C, packed)]
pub struct if_cellular_status_v1 {
    pub valid_bitmask: u_int32_t,
    pub link_quality_metric: u_int32_t,
    pub ul_effective_bandwidth: u_int32_t,
    pub ul_max_bandwidth: u_int32_t,
    pub ul_min_latency: u_int32_t,
    pub ul_effective_latency: u_int32_t,
    pub ul_max_latency: u_int32_t,
    pub ul_retxt_level: u_int32_t,
    pub ul_bytes_lost: u_int32_t,
    pub ul_min_queue_size: u_int32_t,
    pub ul_avg_queue_size: u_int32_t,
    pub ul_max_queue_size: u_int32_t,
    pub dl_effective_bandwidth: u_int32_t,
    pub dl_max_bandwidth: u_int32_t,
    pub config_inactivity_time: u_int32_t,
    pub config_backoff_time: u_int32_t,
    pub mss_recommended: u_int16_t,
    pub reserved_1: u_int16_t,
    pub reserved_2: u_int32_t,
    pub reserved_3: u_int64_t,
    pub reserved_4: u_int64_t,
    pub reserved_5: u_int64_t,
    pub reserved_6: u_int64_t,
}
pub type uuid_t = __darwin_uuid_t;
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct C2RustUnnamed_31 {
    pub ifp: *mut ifnet,
    pub type_0: u_int32_t,
    pub family: u_int32_t,
    pub subfamily: u_int32_t,
    #[bitfield(name = "expensive", ty = "uint32_t", bits = "0..=0")]
    #[bitfield(name = "constrained", ty = "uint32_t", bits = "1..=1")]
    #[bitfield(name = "ultra_constrained", ty = "uint32_t", bits = "2..=2")]
    pub expensive_constrained_ultra_constrained: [u8; 1],
    #[bitfield(padding)]
    pub c2rust_padding: [u8; 3],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_32 {
    pub level: int32_t,
    pub flags: u_int32_t,
    pub category: int32_t,
    pub subcategory: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_traffic_class {
    pub ifi_ibepackets: u_int64_t,
    pub ifi_ibebytes: u_int64_t,
    pub ifi_obepackets: u_int64_t,
    pub ifi_obebytes: u_int64_t,
    pub ifi_ibkpackets: u_int64_t,
    pub ifi_ibkbytes: u_int64_t,
    pub ifi_obkpackets: u_int64_t,
    pub ifi_obkbytes: u_int64_t,
    pub ifi_ivipackets: u_int64_t,
    pub ifi_ivibytes: u_int64_t,
    pub ifi_ovipackets: u_int64_t,
    pub ifi_ovibytes: u_int64_t,
    pub ifi_ivopackets: u_int64_t,
    pub ifi_ivobytes: u_int64_t,
    pub ifi_ovopackets: u_int64_t,
    pub ifi_ovobytes: u_int64_t,
    pub ifi_ipvpackets: u_int64_t,
    pub ifi_ipvbytes: u_int64_t,
    pub ifi_opvpackets: u_int64_t,
    pub ifi_opvbytes: u_int64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ll_reach_tree {
    pub rbh_root: *mut if_llreach,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct route_in6 {
    pub ro_rt: *mut rtentry,
    pub ro_srcia: *mut ifaddr,
    pub ro_flags: uint32_t,
    pub ro_dst: sockaddr_in6,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_in6 {
    pub sin6_len: __uint8_t,
    pub sin6_family: sa_family_t,
    pub sin6_port: in_port_t,
    pub sin6_flowinfo: __uint32_t,
    pub sin6_addr: in6_addr,
    pub sin6_scope_id: __uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct in6_addr {
    pub __u6_addr: C2RustUnnamed_33,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_33 {
    pub __u6_addr8: [__uint8_t; 16],
    pub __u6_addr16: [__uint16_t; 8],
    pub __u6_addr32: [__uint32_t; 4],
}
pub type sa_family_t = __uint8_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifaddr {
    pub ifa_lock: lck_mtx_t,
    pub ifa_refcnt: os_refcnt_t,
    pub ifa_debug: uint32_t,
    pub ifa_addr: *mut sockaddr,
    pub ifa_dstaddr: *mut sockaddr,
    pub ifa_netmask: *mut sockaddr,
    pub ifa_ifp: *mut ifnet,
    pub ifa_link: C2RustUnnamed_42,
    pub ifa_rtrequest: Option<
        unsafe extern "C" fn(core::ffi::c_int, *mut rtentry, *mut sockaddr) -> (),
    >,
    pub ifa_flags: uint32_t,
    pub ifa_metric: int32_t,
    pub ifa_free: Option<unsafe extern "C" fn(*mut ifaddr) -> ()>,
    pub ifa_del_wc: *mut core::ffi::c_void,
    pub ifa_del_waiters: core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr {
    pub sa_len: __uint8_t,
    pub sa_family: sa_family_t,
    pub sa_data: [core::ffi::c_char; 14],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rtentry {
    pub rt_nodes: [radix_node; 2],
    pub rt_lock: lck_mtx_t,
    pub rt_refcnt: uint32_t,
    pub rt_flags: uint32_t,
    pub rt_genid: uint32_t,
    pub rt_gateway: *mut sockaddr,
    pub rt_ifp: *mut ifnet,
    pub rt_ifa: *mut ifaddr,
    pub rt_genmask: *mut sockaddr,
    pub rt_llinfo: *mut core::ffi::c_void,
    pub rt_llinfo_get_ri: Option<
        unsafe extern "C" fn(*mut rtentry, *mut rt_reach_info) -> (),
    >,
    pub rt_llinfo_get_iflri: Option<
        unsafe extern "C" fn(*mut rtentry, *mut ifnet_llreach_info) -> (),
    >,
    pub rt_llinfo_purge: Option<unsafe extern "C" fn(*mut rtentry) -> ()>,
    pub rt_llinfo_free: Option<unsafe extern "C" fn(*mut core::ffi::c_void) -> ()>,
    pub rt_llinfo_refresh: Option<unsafe extern "C" fn(*mut rtentry) -> ()>,
    pub rt_rmx: rt_metrics,
    pub rt_gwroute: *mut rtentry,
    pub rt_parent: *mut rtentry,
    pub rt_stats: *mut nstat_counts,
    pub rt_if_ref_fn: Option<unsafe extern "C" fn(*mut ifnet, core::ffi::c_int) -> ()>,
    pub rt_tree_genid: *mut uint32_t,
    pub rt_expire: uint64_t,
    pub base_calendartime: uint64_t,
    pub base_uptime: uint64_t,
    pub rtt_hist: [u_int32_t; 10],
    pub rtt_min: u_int32_t,
    pub rtt_expire_ts: u_int32_t,
    pub rtt_index: u_int8_t,
    pub rt_qset_id: uint64_t,
    pub rt_tr_genid: uint32_t,
    pub rt_evhdlr_ctxt: eventhandler_lists_ctxt,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct eventhandler_lists_ctxt {
    pub eventhandler_lists: C2RustUnnamed_34,
    pub eventhandler_lists_initted: core::ffi::c_int,
    pub eventhandler_mutex: lck_mtx_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_34 {
    pub tqh_first: *mut eventhandler_list,
    pub tqh_last: *mut *mut eventhandler_list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct eventhandler_list {
    pub el_name: [core::ffi::c_char; 32],
    pub el_flags: core::ffi::c_int,
    pub el_runcount: u_int,
    pub el_lock: lck_mtx_t,
    pub el_link: C2RustUnnamed_37,
    pub el_entries: C2RustUnnamed_35,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_35 {
    pub tqh_first: *mut eventhandler_entry,
    pub tqh_last: *mut *mut eventhandler_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct eventhandler_entry {
    pub ee_link: C2RustUnnamed_36,
    pub ee_priority: core::ffi::c_int,
    pub ee_arg: eventhandler_entry_arg,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct eventhandler_entry_arg {
    pub ee_fm_uuid: uuid_t,
    pub ee_fr_uuid: uuid_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_36 {
    pub tqe_next: *mut eventhandler_entry,
    pub tqe_prev: *mut *mut eventhandler_entry,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_37 {
    pub tqe_next: *mut eventhandler_list,
    pub tqe_prev: *mut *mut eventhandler_list,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rt_metrics {
    pub rmx_locks: u_int32_t,
    pub rmx_mtu: u_int32_t,
    pub rmx_hopcount: u_int32_t,
    pub rmx_expire: int32_t,
    pub rmx_recvpipe: u_int32_t,
    pub rmx_sendpipe: u_int32_t,
    pub rmx_ssthresh: u_int32_t,
    pub rmx_rtt: u_int32_t,
    pub rmx_rttvar: u_int32_t,
    pub rmx_pksent: u_int32_t,
    pub rmx_filler: [u_int32_t; 4],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifnet_llreach_info {
    pub iflri_refcnt: u_int32_t,
    pub iflri_probes: u_int32_t,
    pub iflri_snd_expire: u_int64_t,
    pub iflri_rcv_expire: u_int64_t,
    pub iflri_curtime: u_int64_t,
    pub iflri_netproto: u_int32_t,
    pub iflri_addr: [u_int8_t; 64],
    pub iflri_rssi: int32_t,
    pub iflri_lqm: int32_t,
    pub iflri_npm: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rt_reach_info {
    pub ri_refcnt: u_int32_t,
    pub ri_probes: u_int32_t,
    pub ri_snd_expire: u_int64_t,
    pub ri_rcv_expire: u_int64_t,
    pub ri_rssi: int32_t,
    pub ri_lqm: int32_t,
    pub ri_npm: int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct radix_node {
    pub rn_mklist: *mut radix_mask,
    pub rn_parent: *mut radix_node,
    pub rn_bit: core::ffi::c_short,
    pub rn_bmask: core::ffi::c_char,
    pub rn_flags: u_char,
    pub __rn_keylen: u_char,
    pub __rn_masklen: u_char,
    pub pad2: core::ffi::c_short,
    pub rn_u: C2RustUnnamed_38,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_38 {
    pub rn_leaf: C2RustUnnamed_40,
    pub rn_node: C2RustUnnamed_39,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_39 {
    pub rn_Off: core::ffi::c_int,
    pub rn_L: *mut radix_node,
    pub rn_R: *mut radix_node,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_40 {
    pub rn_Key: caddr_t,
    pub rn_Mask: caddr_t,
    pub rn_Dupedkey: *mut radix_node,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct radix_mask {
    pub rm_bit: core::ffi::c_short,
    pub rm_unused: core::ffi::c_char,
    pub rm_flags: u_char,
    pub __rm_masklen: u_char,
    pub pad: [u_char; 3],
    pub rm_mklist: *mut radix_mask,
    pub c2rust_unnamed: C2RustUnnamed_41,
    pub rm_refs: core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_41 {
    pub __rm_mask: caddr_t,
    pub rm_leaf: *mut radix_node,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_42 {
    pub tqe_next: *mut ifaddr,
    pub tqe_prev: *mut *mut ifaddr,
}
pub type os_refcnt_t = os_refcnt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct os_refcnt {
    pub ref_count: os_ref_atomic_t,
    pub ref_group: *mut os_refgrp,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct os_refgrp {
    pub grp_name: *const core::ffi::c_char,
    pub grp_children: os_ref_atomic_t,
    pub grp_count: os_ref_atomic_t,
    pub grp_retain_total: uint64_t,
    pub grp_release_total: uint64_t,
    pub grp_parent: *mut os_refgrp,
    pub grp_log: *mut core::ffi::c_void,
    pub grp_flags: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct route {
    pub ro_rt: *mut rtentry,
    pub ro_srcia: *mut ifaddr,
    pub ro_flags: uint32_t,
    pub ro_dst: sockaddr,
}
pub type ifnet_detach_notify_cb_t = Option<
    unsafe extern "C" fn(*mut core::ffi::c_void) -> (),
>;
pub type ifnet_fsw_rx_cb_t = Option<
    unsafe extern "C" fn(*mut core::ffi::c_void, *mut pktq) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pktq {
    pub kq_first: *mut __kern_packet,
    pub kq_last: *mut *mut __kern_packet,
    pub kq_len: uint32_t,
}
pub type ifnet_output_func = Option<unsafe extern "C" fn(ifnet_t, mbuf_t) -> errno_t>;
pub type mbuf_t = *mut mbuf;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mbuf {
    pub M_hdr_common: m_hdr_common,
    pub M_dat: C2RustUnnamed_43,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_43 {
    pub MH_databuf: [core::ffi::c_char; 288],
    pub M_databuf: [core::ffi::c_char; 288],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct m_hdr_common {
    pub M_hdr: m_hdr,
    pub M_ext: m_ext,
    pub M_pkthdr: pkthdr,
}
#[derive(Copy, Clone, BitfieldStruct)]
#[repr(C)]
pub struct pkthdr {
    pub rcvif: *mut ifnet,
    pub pkt_hdr: *mut core::ffi::c_void,
    pub len: int32_t,
    pub csum_flags: u_int32_t,
    pub c2rust_unnamed: C2RustUnnamed_58,
    pub vlan_tag: u_int16_t,
    pub pkt_proto: u_int8_t,
    pub pkt_flowsrc: u_int8_t,
    pub pkt_flowid: u_int32_t,
    pub pkt_flags: u_int32_t,
    pub pkt_svc: u_int32_t,
    pub pkt_compl_context: u_int32_t,
    pub c2rust_unnamed_0: C2RustUnnamed_55,
    pub pkt_timestamp: u_int64_t,
    pub tags: packet_tags,
    pub builtin_mtag: builtin_mtag,
    pub comp_gencnt: uint32_t,
    #[bitfield(name = "pkt_crumbs", ty = "uint32_t", bits = "0..=15")]
    #[bitfield(name = "pkt_compl_callbacks", ty = "uint32_t", bits = "16..=23")]
    #[bitfield(name = "pkt_ext_flags", ty = "uint32_t", bits = "24..=29")]
    #[bitfield(name = "pkt_unused", ty = "uint32_t", bits = "30..=31")]
    pub pkt_crumbs_pkt_compl_callbacks_pkt_ext_flags_pkt_unused: [u8; 4],
    pub pkt_mpriv: C2RustUnnamed_44,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_44 {
    pub __mpriv_u: C2RustUnnamed_45,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_45 {
    pub __mpriv8: [u_int8_t; 16],
    pub __mpriv16: [u_int16_t; 8],
    pub __mpriv32: [C2RustUnnamed_46; 4],
    pub __mpriv64: [u_int64_t; 2],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_46 {
    pub __mpriv32_u: C2RustUnnamed_47,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_47 {
    pub __val8: [u_int8_t; 4],
    pub __val16: [u_int16_t; 2],
    pub __val32: u_int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union builtin_mtag {
    pub _net_mtag: C2RustUnnamed_48,
    pub _drv_mtag: driver_mtag_,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct driver_mtag_ {
    pub _drv_tx_compl_arg: uintptr_t,
    pub _drv_tx_compl_data: uintptr_t,
    pub _drv_tx_status: kern_return_t,
    pub _drv_flowid: uint16_t,
}
pub type kern_return_t = core::ffi::c_int;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_48 {
    pub _proto_mtag: proto_mtag_,
    pub _pf_mtag: pf_mtag,
    pub _necp_mtag: necp_mtag_,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct necp_mtag_ {
    pub necp_policy_id: u_int32_t,
    pub necp_skip_policy_id: u_int32_t,
    pub necp_route_rule_id: u_int32_t,
    pub necp_last_interface_index: u_int16_t,
    pub necp_app_id: u_int16_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pf_mtag {
    pub pftag_flags: u_int16_t,
    pub pftag_rtableid: u_int16_t,
    pub pftag_tag: u_int16_t,
    pub pftag_routed: u_int16_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct proto_mtag_ {
    pub __pr_u: C2RustUnnamed_49,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_49 {
    pub tcp: tcp_mtag,
    pub udp: udp_mtag,
    pub rawip: rawip_mtag,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct rawip_mtag {
    pub _pid: pid_t,
    pub _e_pid: pid_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct udp_mtag {
    pub _pid: pid_t,
    pub _e_pid: pid_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tcp_mtag {
    pub c2rust_unnamed: C2RustUnnamed_50,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_50 {
    pub tm_tcp: tcp_pktinfo,
    pub tm_mptcp: mptcp_pktinfo,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mptcp_pktinfo {
    pub mtpi_dsn: uint64_t,
    pub mtpi_rel_seq: uint32_t,
    pub mtpi_length: uint16_t,
    pub mtpi_csum: uint16_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tcp_pktinfo {
    pub __offload: C2RustUnnamed_51,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_51 {
    pub __tx: C2RustUnnamed_53,
    pub __rx: C2RustUnnamed_52,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_52 {
    pub seg_cnt: uint8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_53 {
    pub seg_size: uint16_t,
    pub hdr_len: uint16_t,
    pub start_seq: uint32_t,
    pub pid: pid_t,
    pub e_pid: pid_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct packet_tags {
    pub slh_first: *mut m_tag,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct m_tag {
    pub m_tag_cookie: uint64_t,
    pub m_tag_link: C2RustUnnamed_54,
    pub m_tag_data: *mut core::ffi::c_void,
    pub m_tag_type: uint16_t,
    pub m_tag_len: uint16_t,
    pub m_tag_id: uint32_t,
    pub m_tag_mb_cl: *mut core::ffi::c_void,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_54 {
    pub sle_next: *mut m_tag,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_55 {
    pub _pkt_iaif: C2RustUnnamed_57,
    pub pkt_ifainfo: u_int64_t,
    pub _pkt_bsr: C2RustUnnamed_56,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_56 {
    pub if_data: u_int32_t,
    pub sndbuf_data: u_int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_57 {
    pub src: u_int16_t,
    pub src_flags: u_int16_t,
    pub dst: u_int16_t,
    pub dst_flags: u_int16_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_58 {
    pub _csum_rx: C2RustUnnamed_60,
    pub _csum_tx: C2RustUnnamed_59,
    pub csum_data: u_int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_59 {
    pub start: u_int16_t,
    pub stuff: u_int16_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_60 {
    pub val: u_int16_t,
    pub start: u_int16_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct m_ext {
    pub ext_buf: caddr_t,
    pub ext_free: m_ext_free_func_t,
    pub ext_size: u_int,
    pub ext_arg: caddr_t,
    pub ext_refflags: *mut ext_ref,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ext_ref {
    pub paired: *mut mbuf,
    pub minref: u_int16_t,
    pub refcnt: u_int16_t,
    pub prefcnt: u_int16_t,
    pub flags: u_int16_t,
    pub priv_0: u_int32_t,
}
pub type m_ext_free_func_t = Option<unsafe extern "C" fn(caddr_t, u_int, caddr_t) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct m_hdr {
    pub mh_next: *mut mbuf,
    pub mh_nextpkt: *mut mbuf,
    pub mh_data: uintptr_t,
    pub mh_len: int32_t,
    pub mh_type: u_int16_t,
    pub mh_flags: u_int16_t,
}
pub type ifnet_t = *mut ifnet;
pub type ifnet_start_func = Option<unsafe extern "C" fn(ifnet_t) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_nexus_flowswitch {
    pub if_fsw_provider: uuid_t,
    pub if_fsw_instance: uuid_t,
    pub if_fsw_device: uuid_t,
    pub if_fsw_ipaddr_gencnt: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_nexus_netif {
    pub if_nif_provider: uuid_t,
    pub if_nif_instance: uuid_t,
    pub if_nif_attach: uuid_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct nexus_ifnet_ops {
    pub ni_finalize: Option<
        unsafe extern "C" fn(*mut nexus_netif_adapter, *mut ifnet) -> (),
    >,
    pub ni_reap: Option<
        unsafe extern "C" fn(
            *mut nexus_netif_adapter,
            *mut ifnet,
            uint32_t,
            boolean_t,
        ) -> (),
    >,
    pub ni_dequeue: Option<
        unsafe extern "C" fn(
            *mut nexus_netif_adapter,
            uint32_t,
            uint32_t,
            uint32_t,
            *mut classq_pkt_t,
            *mut classq_pkt_t,
            *mut uint32_t,
            *mut uint32_t,
            boolean_t,
            errno_t,
        ) -> errno_t,
    >,
    pub ni_get_len: Option<
        unsafe extern "C" fn(
            *mut nexus_netif_adapter,
            uint32_t,
            *mut uint32_t,
            *mut uint32_t,
            errno_t,
        ) -> errno_t,
    >,
}
pub type classq_pkt_t = classq_pkt;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct classq_pkt {
    pub c2rust_unnamed: C2RustUnnamed_61,
    pub cp_ptype: classq_pkt_type_t,
}
pub type classq_pkt_type_t = classq_pkt_type;
pub type classq_pkt_type = core::ffi::c_uint;
pub const QP_PACKET: classq_pkt_type = 2;
pub const QP_MBUF: classq_pkt_type = 1;
pub const QP_INVALID: classq_pkt_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_61 {
    pub cp_mbuf: *mut mbuf,
    pub cp_kpkt: *mut __kern_packet,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_62 {
    pub length: u_int32_t,
    pub ptr: *mut u_char,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct dlil_threading_info {
    pub dlth_lock: lck_mtx_t,
    pub dlth_pkts: class_queue_t,
    pub dlth_ifp: *mut ifnet,
    pub dlth_stats: ifnet_stat_increment_param,
    pub dlth_flags: uint32_t,
    pub dlth_wtot: uint32_t,
    pub dlth_strategy: Option<
        unsafe extern "C" fn(
            *mut dlil_threading_info,
            *mut ifnet,
            *mut mbuf,
            *mut mbuf,
            *const ifnet_stat_increment_param,
            boolean_t,
            *mut thread,
        ) -> errno_t,
    >,
    pub dlth_affinity: boolean_t,
    pub dlth_affinity_tag: uint32_t,
    pub dlth_thread: *mut thread,
    pub dlth_driver_thread: *mut thread,
    pub dlth_poller_thread: *mut thread,
    pub dlth_lock_grp: *mut lck_grp_t,
    pub dlth_name_storage: [core::ffi::c_char; 32],
    pub dlth_name: *const core::ffi::c_char,
    pub dlth_trim_cnt: uint32_t,
    pub dlth_trim_pkts_dropped: uint32_t,
    pub dlth_pkts_cnt: uint64_t,
}
pub type lck_grp_t = _lck_grp_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _lck_grp_ {
    pub lck_grp_refcnt: os_ref_atomic_t,
    pub lck_grp_attr_id: uint32_t,
    pub lck_grp_spincnt: uint32_t,
    pub lck_grp_ticketcnt: uint32_t,
    pub lck_grp_mtxcnt: uint32_t,
    pub lck_grp_rwcnt: uint32_t,
    pub lck_grp_name: [core::ffi::c_char; 64],
    pub lck_grp_stats: lck_grp_stats_t,
}
pub type lck_grp_stats_t = _lck_grp_stats_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _lck_grp_stats_ {
    pub lgss_spin_held: lck_grp_stat_t,
    pub lgss_spin_miss: lck_grp_stat_t,
    pub lgss_spin_spin: lck_grp_stat_t,
    pub lgss_ticket_held: lck_grp_stat_t,
    pub lgss_ticket_miss: lck_grp_stat_t,
    pub lgss_ticket_spin: lck_grp_stat_t,
    pub lgss_mtx_held: lck_grp_stat_t,
    pub lgss_mtx_direct_wait: lck_grp_stat_t,
    pub lgss_mtx_miss: lck_grp_stat_t,
    pub lgss_mtx_wait: lck_grp_stat_t,
}
pub type lck_grp_stat_t = _lck_grp_stat_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _lck_grp_stat_ {
    pub lgs_count: uint64_t,
    pub lgs_enablings: uint32_t,
    pub lgs_probeid: uint32_t,
    pub lgs_limit: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifnet_stat_increment_param {
    pub packets_in: u_int32_t,
    pub bytes_in: u_int32_t,
    pub errors_in: u_int32_t,
    pub packets_out: u_int32_t,
    pub bytes_out: u_int32_t,
    pub errors_out: u_int32_t,
    pub collisions: u_int32_t,
    pub dropped: u_int32_t,
}
pub type class_queue_t = _class_queue_;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct _class_queue_ {
    pub __pktq_u: C2RustUnnamed_63,
    pub qlen: u_int32_t,
    pub qlim: u_int32_t,
    pub qsize: u_int64_t,
    pub qtype: classq_type_t,
    pub qstate: classq_state_t,
    pub qptype: classq_pkt_type_t,
}
pub type classq_state_t = classq_state;
pub type classq_state = core::ffi::c_uint;
pub const QS_SUSPENDED: classq_state = 1;
pub const QS_RUNNING: classq_state = 0;
pub type classq_type_t = classq_type;
pub type classq_type = core::ffi::c_uint;
pub const Q_SFB: classq_type = 2;
pub const Q_DROPTAIL: classq_type = 1;
pub const Q_DROPHEAD: classq_type = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_63 {
    pub __mbufq: mq_head,
    pub __kpktq: kq_head,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kq_head {
    pub kq_first: *mut __kern_packet,
    pub kq_last: *mut *mut __kern_packet,
    pub kq_len: uint32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct mq_head {
    pub mq_first: *mut mbuf,
    pub mq_last: *mut *mut mbuf,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_poll_params {
    pub poll_req: u_int16_t,
    pub poll_update: u_int16_t,
    pub poll_flags: u_int32_t,
    pub poll_cycle: timespec,
    pub poll_thread: *mut thread,
    pub poll_mode: ifnet_model_t,
    pub poll_tstats: pktcntr,
    pub poll_pstats: if_rxpoll_stats,
    pub poll_sstats: pktcntr,
    pub poll_mode_holdtime: timespec,
    pub poll_mode_lasttime: timespec,
    pub poll_sample_holdtime: timespec,
    pub poll_sample_lasttime: timespec,
    pub poll_dbg_lasttime: timespec,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct timespec {
    pub tv_sec: __darwin_time_t,
    pub tv_nsec: core::ffi::c_long,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pktcntr {
    pub packets: u_int64_t,
    pub bytes: u_int64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_rxpoll_stats {
    pub ifi_poll_off_req: u_int32_t,
    pub ifi_poll_off_err: u_int32_t,
    pub ifi_poll_on_req: u_int32_t,
    pub ifi_poll_on_err: u_int32_t,
    pub ifi_poll_wakeups_avg: u_int32_t,
    pub ifi_poll_wakeups_lowat: u_int32_t,
    pub ifi_poll_wakeups_hiwat: u_int32_t,
    pub ifi_poll_packets: u_int64_t,
    pub ifi_poll_packets_avg: u_int32_t,
    pub ifi_poll_packets_min: u_int32_t,
    pub ifi_poll_packets_max: u_int32_t,
    pub ifi_poll_packets_lowat: u_int32_t,
    pub ifi_poll_packets_hiwat: u_int32_t,
    pub ifi_poll_bytes: u_int64_t,
    pub ifi_poll_bytes_avg: u_int32_t,
    pub ifi_poll_bytes_min: u_int32_t,
    pub ifi_poll_bytes_max: u_int32_t,
    pub ifi_poll_bytes_lowat: u_int32_t,
    pub ifi_poll_bytes_hiwat: u_int32_t,
    pub ifi_poll_packets_limit: u_int32_t,
    pub ifi_poll_interval_time: u_int64_t,
}
pub type ifnet_model_t = u_int32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifmultihead {
    pub lh_first: *mut ifmultiaddr,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifmultiaddr {
    pub ifma_lock: lck_mtx_t,
    pub ifma_refcount: u_int32_t,
    pub ifma_anoncnt: u_int32_t,
    pub ifma_reqcnt: u_int32_t,
    pub ifma_debug: u_int32_t,
    pub ifma_flags: u_int32_t,
    pub ifma_link: C2RustUnnamed_64,
    pub ifma_addr: *mut sockaddr,
    pub ifma_ll: *mut ifmultiaddr,
    pub ifma_ifp: *mut ifnet,
    pub ifma_protospec: *mut core::ffi::c_void,
    pub ifma_trace: Option<
        unsafe extern "C" fn(*mut ifmultiaddr, core::ffi::c_int) -> (),
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_64 {
    pub le_next: *mut ifmultiaddr,
    pub le_prev: *mut *mut ifmultiaddr,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifnet_filter_head {
    pub tqh_first: *mut ifnet_filter,
    pub tqh_last: *mut *mut ifnet_filter,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_latencies {
    pub eff_lt: u_int64_t,
    pub max_lt: u_int64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_bandwidths {
    pub eff_bw: uint64_t,
    pub max_bw: uint64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifclassq {
    pub ifcq_lock: lck_mtx_t,
    pub ifcq_refcnt: os_refcnt_t,
    pub ifcq_ifp: *mut ifnet,
    pub ifcq_len: u_int32_t,
    pub ifcq_maxlen: u_int32_t,
    pub ifcq_xmitcnt: pktcntr,
    pub ifcq_dropcnt: pktcntr,
    pub ifcq_type: u_int32_t,
    pub ifcq_flags: u_int32_t,
    pub ifcq_sflags: u_int32_t,
    pub ifcq_target_qdelay: u_int32_t,
    pub ifcq_bytes: u_int32_t,
    pub ifcq_pkt_drop_limit: u_int32_t,
    pub ifcq_disc: *mut core::ffi::c_void,
    pub ifcq_ops: *mut pktsched_ops,
    pub ifcq_disc_slots: [ifclassq_disc_slot; 10],
    pub ifcq_tbr: tb_regulator,
    pub ifcq_oid: ifcq_oid_t,
}
pub type ifcq_oid_t = ifcq_sysctl_oid;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifcq_sysctl_oid {
    pub ifcq_oid_list: sysctl_oid_list,
    pub ifcq_oid: sysctl_oid,
    pub ifcq_name: [core::ffi::c_char; 32],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sysctl_oid {
    pub oid_parent: *mut sysctl_oid_list,
    pub oid_link: C2RustUnnamed_65,
    pub oid_number: core::ffi::c_int,
    pub oid_kind: core::ffi::c_int,
    pub oid_arg1: *mut core::ffi::c_void,
    pub oid_arg2: core::ffi::c_int,
    pub oid_name: *const core::ffi::c_char,
    pub oid_handler: Option<
        unsafe extern "C" fn(
            *mut sysctl_oid,
            *mut core::ffi::c_void,
            core::ffi::c_int,
            *mut sysctl_req,
        ) -> core::ffi::c_int,
    >,
    pub oid_fmt: *const core::ffi::c_char,
    pub oid_descr: *const core::ffi::c_char,
    pub oid_version: core::ffi::c_int,
    pub oid_refcnt: core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sysctl_req {
    pub p: *mut proc_0,
    pub lock: core::ffi::c_int,
    pub oldptr: user_addr_t,
    pub oldlen: size_t,
    pub oldidx: size_t,
    pub oldfunc: Option<
        unsafe extern "C" fn(
            *mut sysctl_req,
            *const core::ffi::c_void,
            size_t,
        ) -> core::ffi::c_int,
    >,
    pub newptr: user_addr_t,
    pub newlen: size_t,
    pub newidx: size_t,
    pub newfunc: Option<
        unsafe extern "C" fn(
            *mut sysctl_req,
            *mut core::ffi::c_void,
            size_t,
        ) -> core::ffi::c_int,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_65 {
    pub sle_next: *mut sysctl_oid,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sysctl_oid_list {
    pub slh_first: *mut sysctl_oid,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct tb_regulator {
    pub tbr_rate_raw: u_int64_t,
    pub tbr_percent: u_int32_t,
    pub tbr_rate: int64_t,
    pub tbr_depth: int64_t,
    pub tbr_token: int64_t,
    pub tbr_filluptime: int64_t,
    pub tbr_last: u_int64_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifclassq_disc_slot {
    pub qid: u_int32_t,
    pub cl: *mut core::ffi::c_void,
}
pub type ifnet_detached_func = Option<unsafe extern "C" fn(ifnet_t) -> ()>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct proto_hash_entry {
    pub slh_first: *mut if_proto,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_proto {
    pub next_hash: C2RustUnnamed_69,
    pub refcount: u_int32_t,
    pub detached: u_int32_t,
    pub ifp: *mut ifnet,
    pub protocol_family: protocol_family_t,
    pub proto_kpi: core::ffi::c_int,
    pub kpi: C2RustUnnamed_66,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_66 {
    pub v1: C2RustUnnamed_68,
    pub v2: C2RustUnnamed_67,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_67 {
    pub input: proto_media_input_v2,
    pub pre_output: proto_media_preout,
    pub event: proto_media_event,
    pub ioctl: proto_media_ioctl,
    pub detached: proto_media_detached,
    pub resolve_multi: proto_media_resolve_multi,
    pub send_arp: proto_media_send_arp,
}
pub type proto_media_send_arp = Option<
    unsafe extern "C" fn(
        ifnet_t,
        u_short,
        *const sockaddr_dl,
        *const sockaddr,
        *const sockaddr_dl,
        *const sockaddr,
    ) -> errno_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockaddr_dl {
    pub sdl_len: u_char,
    pub sdl_family: u_char,
    pub sdl_index: u_short,
    pub sdl_type: u_char,
    pub sdl_nlen: u_char,
    pub sdl_alen: u_char,
    pub sdl_slen: u_char,
    pub sdl_data: [core::ffi::c_char; 12],
}
pub type proto_media_resolve_multi = Option<
    unsafe extern "C" fn(ifnet_t, *const sockaddr, *mut sockaddr_dl, size_t) -> errno_t,
>;
pub type proto_media_detached = Option<
    unsafe extern "C" fn(ifnet_t, protocol_family_t) -> errno_t,
>;
pub type protocol_family_t = u_int32_t;
pub type proto_media_ioctl = Option<
    unsafe extern "C" fn(
        ifnet_t,
        protocol_family_t,
        core::ffi::c_ulong,
        *mut core::ffi::c_void,
    ) -> errno_t,
>;
pub type proto_media_event = Option<
    unsafe extern "C" fn(ifnet_t, protocol_family_t, *const kev_msg) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kev_msg {
    pub vendor_code: u_int32_t,
    pub kev_class: u_int32_t,
    pub kev_subclass: u_int32_t,
    pub event_code: u_int32_t,
    pub dv: [kev_d_vectors; 5],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct kev_d_vectors {
    pub data_length: u_int32_t,
    pub data_ptr: *mut core::ffi::c_void,
}
pub type proto_media_preout = Option<
    unsafe extern "C" fn(
        ifnet_t,
        protocol_family_t,
        *mut mbuf_t,
        *const sockaddr,
        *mut core::ffi::c_void,
        *mut core::ffi::c_char,
        *mut core::ffi::c_char,
    ) -> errno_t,
>;
pub type proto_media_input_v2 = Option<
    unsafe extern "C" fn(ifnet_t, protocol_family_t, mbuf_t) -> errno_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_68 {
    pub input: proto_media_input,
    pub pre_output: proto_media_preout,
    pub event: proto_media_event,
    pub ioctl: proto_media_ioctl,
    pub detached: proto_media_detached,
    pub resolve_multi: proto_media_resolve_multi,
    pub send_arp: proto_media_send_arp,
}
pub type proto_media_input = Option<
    unsafe extern "C" fn(
        ifnet_t,
        protocol_family_t,
        mbuf_t,
        *mut core::ffi::c_char,
    ) -> errno_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_69 {
    pub sle_next: *mut if_proto,
}
pub type ifnet_check_multi = Option<
    unsafe extern "C" fn(ifnet_t, *const sockaddr) -> errno_t,
>;
pub type ifnet_del_proto_func = Option<
    unsafe extern "C" fn(ifnet_t, protocol_family_t) -> errno_t,
>;
pub type ifnet_add_proto_func = Option<
    unsafe extern "C" fn(
        ifnet_t,
        protocol_family_t,
        *const ifnet_demux_desc,
        u_int32_t,
    ) -> errno_t,
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifnet_demux_desc {
    pub type_0: u_int32_t,
    pub data: *mut core::ffi::c_void,
    pub datalen: u_int32_t,
}
pub type ifnet_framer_extended_func = Option<
    unsafe extern "C" fn(
        ifnet_t,
        *mut mbuf_t,
        *const sockaddr,
        *const core::ffi::c_char,
        *const core::ffi::c_char,
        *mut u_int32_t,
        *mut u_int32_t,
    ) -> errno_t,
>;
pub type ifnet_framer_func = Option<
    unsafe extern "C" fn(
        ifnet_t,
        *mut mbuf_t,
        *const sockaddr,
        *const core::ffi::c_char,
        *const core::ffi::c_char,
        *mut u_int32_t,
        *mut u_int32_t,
    ) -> errno_t,
>;
pub type ifnet_event_func = Option<unsafe extern "C" fn(ifnet_t, *const kev_msg) -> ()>;
pub type ifnet_demux_func = Option<
    unsafe extern "C" fn(
        ifnet_t,
        mbuf_t,
        *mut core::ffi::c_char,
        *mut protocol_family_t,
    ) -> errno_t,
>;
pub type ifnet_set_bpf_tap = Option<
    unsafe extern "C" fn(ifnet_t, bpf_tap_mode, bpf_packet_func) -> errno_t,
>;
pub type bpf_packet_func = Option<unsafe extern "C" fn(ifnet_t, mbuf_t) -> errno_t>;
pub type bpf_tap_mode = u_int32_t;
pub type ifnet_ioctl_func = Option<
    unsafe extern "C" fn(ifnet_t, core::ffi::c_ulong, *mut core::ffi::c_void) -> errno_t,
>;
pub type ifnet_ctl_func = Option<
    unsafe extern "C" fn(
        ifnet_t,
        ifnet_ctl_cmd_t,
        u_int32_t,
        *mut core::ffi::c_void,
    ) -> errno_t,
>;
pub type ifnet_ctl_cmd_t = u_int32_t;
pub type ifnet_input_poll_func = Option<
    unsafe extern "C" fn(
        ifnet_t,
        u_int32_t,
        u_int32_t,
        *mut mbuf_t,
        *mut mbuf_t,
        *mut u_int32_t,
        *mut u_int32_t,
    ) -> (),
>;
pub type ifnet_pre_enqueue_func = Option<
    unsafe extern "C" fn(ifnet_t, mbuf_t) -> errno_t,
>;
pub type dlil_output_func = Option<unsafe extern "C" fn(ifnet_t, mbuf_t) -> errno_t>;
pub type dlil_input_func = Option<
    unsafe extern "C" fn(
        ifnet_t,
        mbuf_t,
        mbuf_t,
        *const ifnet_stat_increment_param,
        boolean_t,
        *mut thread,
    ) -> errno_t,
>;
pub type ifnet_subfamily_t = u_int32_t;
pub type ifnet_family_t = u_int32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_data_internal {
    pub ifi_type: u_char,
    pub ifi_typelen: u_char,
    pub ifi_physical: u_char,
    pub ifi_addrlen: u_char,
    pub ifi_hdrlen: u_char,
    pub ifi_recvquota: u_char,
    pub ifi_xmitquota: u_char,
    pub ifi_unused1: u_char,
    pub ifi_mtu: u_int32_t,
    pub ifi_metric: u_int32_t,
    pub ifi_baudrate: u_int32_t,
    pub ifi_ipackets: u_int64_t,
    pub ifi_ierrors: u_int64_t,
    pub ifi_opackets: u_int64_t,
    pub ifi_oerrors: u_int64_t,
    pub ifi_collisions: u_int64_t,
    pub ifi_ibytes: u_int64_t,
    pub ifi_obytes: u_int64_t,
    pub ifi_imcasts: u_int64_t,
    pub ifi_omcasts: u_int64_t,
    pub ifi_iqdrops: u_int64_t,
    pub ifi_noproto: u_int64_t,
    pub ifi_recvtiming: u_int32_t,
    pub ifi_xmittiming: u_int32_t,
    pub ifi_alignerrs: u_int64_t,
    pub ifi_dt_bytes: u_int64_t,
    pub ifi_fpackets: u_int64_t,
    pub ifi_fbytes: u_int64_t,
    pub ifi_link_heuristics_cnt: u_int64_t,
    pub ifi_link_heuristics_time: u_int64_t,
    pub ifi_congested_link_cnt: u_int64_t,
    pub ifi_congested_link_time: u_int64_t,
    pub ifi_lqm_good_cnt: u_int64_t,
    pub ifi_lqm_good_time: u_int64_t,
    pub ifi_lqm_poor_cnt: u_int64_t,
    pub ifi_lqm_poor_time: u_int64_t,
    pub ifi_lqm_min_viable_cnt: u_int64_t,
    pub ifi_lqm_min_viable_time: u_int64_t,
    pub ifi_lqm_bad_cnt: u_int64_t,
    pub ifi_lqm_bad_time: u_int64_t,
    pub ifi_lastchange: timeval,
    pub ifi_lastupdown: timeval,
    pub ifi_hwassist: u_int32_t,
    pub ifi_tso_v4_mtu: u_int32_t,
    pub ifi_tso_v6_mtu: u_int32_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct ifaddrhead {
    pub tqh_first: *mut ifaddr,
    pub tqh_last: *mut *mut ifaddr,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_70 {
    pub tqe_next: *mut ifnet,
    pub tqe_prev: *mut *mut ifnet,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_71 {
    pub tqe_next: *mut ifnet,
    pub tqe_prev: *mut *mut ifnet,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_72 {
    pub tqe_next: *mut ifnet,
    pub tqe_prev: *mut *mut ifnet,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct if_description {
    pub ifd_maxlen: u_int32_t,
    pub ifd_len: u_int32_t,
    pub ifd_desc: *mut u_int8_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct socket {
    pub so_zone: core::ffi::c_int,
    pub so_type: core::ffi::c_short,
    pub so_protocol: uint16_t,
    pub so_family: core::ffi::c_int,
    pub so_error: u_short,
    pub so_options: u_int32_t,
    pub so_linger: core::ffi::c_short,
    pub so_state: core::ffi::c_short,
    pub so_pcb: *mut core::ffi::c_void,
    pub so_proto: *mut protosw,
    pub so_head: *mut socket,
    pub so_incomp: C2RustUnnamed_76,
    pub so_comp: C2RustUnnamed_75,
    pub so_list: C2RustUnnamed_74,
    pub so_qlen: core::ffi::c_short,
    pub so_incqlen: core::ffi::c_short,
    pub so_qlimit: core::ffi::c_short,
    pub so_timeo: core::ffi::c_short,
    pub so_pgid: pid_t,
    pub so_oobmark: u_int32_t,
    pub so_rcv: sockbuf,
    pub so_snd: sockbuf,
    pub so_tpcb: caddr_t,
    pub so_event: Option<
        unsafe extern "C" fn(*mut socket, *mut core::ffi::c_void, uint32_t) -> (),
    >,
    pub so_eventarg: *mut core::ffi::c_void,
    pub so_cred: kauth_cred_t,
    pub so_gencnt: so_gen_t,
    pub so_eventmask: uint32_t,
    pub last_pid: pid_t,
    pub last_upid: u_int64_t,
    pub so_filt: *mut socket_filter_entry,
    pub so_flags: u_int32_t,
    pub so_flags1: u_int32_t,
    pub so_upcallusecount: uint32_t,
    pub so_usecount: core::ffi::c_int,
    pub so_retaincnt: core::ffi::c_int,
    pub so_traffic_class: uint16_t,
    pub so_netsvctype: int8_t,
    pub so_restrictions: uint8_t,
    pub so_send_filt_thread: thread_t,
    pub lock_lr: [*mut core::ffi::c_void; 4],
    pub unlock_lr: [*mut core::ffi::c_void; 4],
    pub next_lock_lr: u_int8_t,
    pub next_unlock_lr: u_int8_t,
    pub so_pktheadroom: u_int16_t,
    pub so_ifdenied_notifies: u_int32_t,
    pub so_background_thread: thread_t,
    pub so_tc_stats: [data_stats; 4],
    pub so_klist: klist,
    pub so_fd_pcb: *mut flow_divert_pcb,
    pub so_flow_db: *mut soflow_db,
    pub so_cfil: *mut cfil_info,
    pub so_state_change_cnt: u_int32_t,
    pub e_pid: pid_t,
    pub e_upid: u_int64_t,
    pub so_rpid: pid_t,
    pub last_uuid: uuid_t,
    pub e_uuid: uuid_t,
    pub so_vuuid: uuid_t,
    pub so_ruuid: uuid_t,
    pub so_persona_id: uid_t,
    pub so_policy_gencnt: int32_t,
    pub so_extended_bk_start: u_int64_t,
    pub so_fallback_mode: u_int8_t,
    pub so_log_seqn: u_int8_t,
    pub so_mpkl_send_proto: uint8_t,
    pub so_mpkl_send_uuid: uuid_t,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct data_stats {
    pub rxpackets: u_int64_t,
    pub rxbytes: u_int64_t,
    pub txpackets: u_int64_t,
    pub txbytes: u_int64_t,
}
pub type so_gen_t = u_quad_t;
pub type kauth_cred_t = *mut ucred;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockbuf {
    pub sb_cc: uint32_t,
    pub sb_hiwat: uint32_t,
    pub sb_mbcnt: uint32_t,
    pub sb_mbmax: uint32_t,
    pub sb_ctl: uint32_t,
    pub sb_lowat: uint32_t,
    pub sb_mb: *mut mbuf,
    pub sb_mbtail: *mut mbuf,
    pub sb_lastrecord: *mut mbuf,
    pub sb_so: *mut socket,
    pub sb_sel: selinfo,
    pub sb_timeo: timeval,
    pub sb_flags: uint32_t,
    pub sb_idealsize: uint32_t,
    pub sb_upcall: Option<
        unsafe extern "C" fn(*mut socket, *mut core::ffi::c_void, core::ffi::c_int) -> (),
    >,
    pub sb_upcallarg: *mut core::ffi::c_void,
    pub sb_wantlock: uint32_t,
    pub sb_waiters: uint32_t,
    pub sb_cfil_thread: thread_t,
    pub sb_cfil_refs: uint32_t,
    pub sb_preconn_hiwat: uint32_t,
    pub sb_sendhead: *mut mbuf,
    pub sb_sendoff: core::ffi::c_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct selinfo {
    pub c2rust_unnamed: C2RustUnnamed_73,
    pub si_note: klist,
    pub si_flags: u_int,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub union C2RustUnnamed_73 {
    pub si_waitq: waitq,
    pub si_waitq_storage: [uint8_t; 48],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct waitq {
    pub opaque: [core::ffi::c_char; 48],
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_74 {
    pub tqe_next: *mut socket,
    pub tqe_prev: *mut *mut socket,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_75 {
    pub tqh_first: *mut socket,
    pub tqh_last: *mut *mut socket,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_76 {
    pub tqh_first: *mut socket,
    pub tqh_last: *mut *mut socket,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct protosw {
    pub pr_entry: C2RustUnnamed_79,
    pub pr_domain: *mut domain,
    pub pr_protosw: *mut protosw,
    pub pr_type: u_int16_t,
    pub pr_protocol: u_int16_t,
    pub pr_flags: u_int32_t,
    pub pr_input: Option<unsafe extern "C" fn(*mut mbuf, core::ffi::c_int) -> ()>,
    pub pr_output: Option<
        unsafe extern "C" fn(*mut mbuf, *mut socket) -> core::ffi::c_int,
    >,
    pub pr_ctlinput: Option<
        unsafe extern "C" fn(
            core::ffi::c_int,
            *mut sockaddr,
            *mut core::ffi::c_void,
            *mut ifnet,
        ) -> (),
    >,
    pub pr_ctloutput: Option<
        unsafe extern "C" fn(*mut socket, *mut sockopt) -> core::ffi::c_int,
    >,
    pub pr_usrreqs: *mut pr_usrreqs,
    pub pr_init: Option<unsafe extern "C" fn(*mut protosw, *mut domain) -> ()>,
    pub pr_drain: Option<unsafe extern "C" fn() -> ()>,
    pub pr_lock: Option<
        unsafe extern "C" fn(
            *mut socket,
            core::ffi::c_int,
            *mut core::ffi::c_void,
        ) -> core::ffi::c_int,
    >,
    pub pr_unlock: Option<
        unsafe extern "C" fn(
            *mut socket,
            core::ffi::c_int,
            *mut core::ffi::c_void,
        ) -> core::ffi::c_int,
    >,
    pub pr_getlock: Option<
        unsafe extern "C" fn(*mut socket, core::ffi::c_int) -> *mut lck_mtx_t,
    >,
    pub pr_filter_head: C2RustUnnamed_78,
    pub pr_old: *mut protosw_old,
    pub pr_update_last_owner: Option<
        unsafe extern "C" fn(*mut socket, *mut proc_0, *mut proc_0) -> (),
    >,
    pub pr_copy_last_owner: Option<unsafe extern "C" fn(*mut socket, *mut socket) -> ()>,
    pub pr_mem_acct: *mut mem_acct,
}
#[derive(Copy, Clone)]
#[repr(C, packed(4))]
pub struct protosw_old {
    pub pr_type: core::ffi::c_short,
    pub pr_domain: *mut domain,
    pub pr_protocol: core::ffi::c_short,
    pub pr_flags: core::ffi::c_uint,
    pub pr_input: Option<unsafe extern "C" fn(*mut mbuf, core::ffi::c_int) -> ()>,
    pub pr_output: Option<
        unsafe extern "C" fn(*mut mbuf, *mut socket) -> core::ffi::c_int,
    >,
    pub pr_ctlinput: Option<
        unsafe extern "C" fn(
            core::ffi::c_int,
            *mut sockaddr,
            *mut core::ffi::c_void,
            *mut ifnet,
        ) -> (),
    >,
    pub pr_ctloutput: Option<
        unsafe extern "C" fn(*mut socket, *mut sockopt) -> core::ffi::c_int,
    >,
    pub pr_ousrreq: *mut core::ffi::c_void,
    pub pr_init: Option<unsafe extern "C" fn() -> ()>,
    pub pr_unused: Option<unsafe extern "C" fn() -> ()>,
    pub pr_unused2: Option<unsafe extern "C" fn() -> ()>,
    pub pr_drain: Option<unsafe extern "C" fn() -> ()>,
    pub pr_sysctl: Option<
        unsafe extern "C" fn(
            *mut core::ffi::c_int,
            u_int,
            *mut core::ffi::c_void,
            *mut size_t,
            *mut core::ffi::c_void,
            size_t,
        ) -> core::ffi::c_int,
    >,
    pub pr_usrreqs: *mut pr_usrreqs_old,
    pub pr_lock: Option<
        unsafe extern "C" fn(
            *mut socket,
            core::ffi::c_int,
            *mut core::ffi::c_void,
        ) -> core::ffi::c_int,
    >,
    pub pr_unlock: Option<
        unsafe extern "C" fn(
            *mut socket,
            core::ffi::c_int,
            *mut core::ffi::c_void,
        ) -> core::ffi::c_int,
    >,
    pub pr_getlock: Option<
        unsafe extern "C" fn(*mut socket, core::ffi::c_int) -> *mut lck_mtx_t,
    >,
    pub pr_filter_head: C2RustUnnamed_77,
    pub pr_next: *mut protosw_old,
    pub reserved: [u_int32_t; 1],
}
#[derive(Copy, Clone)]
#[repr(C, packed(4))]
pub struct C2RustUnnamed_77 {
    pub tqh_first: *mut socket_filter,
    pub tqh_last: *mut *mut socket_filter,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pr_usrreqs_old {
    pub pru_abort: Option<unsafe extern "C" fn(*mut socket) -> core::ffi::c_int>,
    pub pru_accept: Option<
        unsafe extern "C" fn(*mut socket, *mut *mut sockaddr) -> core::ffi::c_int,
    >,
    pub pru_attach: Option<
        unsafe extern "C" fn(
            *mut socket,
            core::ffi::c_int,
            *mut proc_0,
        ) -> core::ffi::c_int,
    >,
    pub pru_bind: Option<
        unsafe extern "C" fn(*mut socket, *mut sockaddr, *mut proc_0) -> core::ffi::c_int,
    >,
    pub pru_connect: Option<
        unsafe extern "C" fn(*mut socket, *mut sockaddr, *mut proc_0) -> core::ffi::c_int,
    >,
    pub pru_connect2: Option<
        unsafe extern "C" fn(*mut socket, *mut socket) -> core::ffi::c_int,
    >,
    pub pru_control: Option<
        unsafe extern "C" fn(
            *mut socket,
            u_long,
            caddr_t,
            *mut ifnet,
            *mut proc_0,
        ) -> core::ffi::c_int,
    >,
    pub pru_detach: Option<unsafe extern "C" fn(*mut socket) -> core::ffi::c_int>,
    pub pru_disconnect: Option<unsafe extern "C" fn(*mut socket) -> core::ffi::c_int>,
    pub pru_listen: Option<
        unsafe extern "C" fn(*mut socket, *mut proc_0) -> core::ffi::c_int,
    >,
    pub pru_peeraddr: Option<
        unsafe extern "C" fn(*mut socket, *mut *mut sockaddr) -> core::ffi::c_int,
    >,
    pub pru_rcvd: Option<
        unsafe extern "C" fn(*mut socket, core::ffi::c_int) -> core::ffi::c_int,
    >,
    pub pru_rcvoob: Option<
        unsafe extern "C" fn(
            *mut socket,
            *mut mbuf,
            core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub pru_send: Option<
        unsafe extern "C" fn(
            *mut socket,
            core::ffi::c_int,
            *mut mbuf,
            *mut sockaddr,
            *mut mbuf,
            *mut proc_0,
        ) -> core::ffi::c_int,
    >,
    pub pru_sense: Option<
        unsafe extern "C" fn(
            *mut socket,
            *mut core::ffi::c_void,
            core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub pru_shutdown: Option<unsafe extern "C" fn(*mut socket) -> core::ffi::c_int>,
    pub pru_sockaddr: Option<
        unsafe extern "C" fn(*mut socket, *mut *mut sockaddr) -> core::ffi::c_int,
    >,
    pub pru_sosend: Option<
        unsafe extern "C" fn(
            *mut socket,
            *mut sockaddr,
            *mut uio,
            *mut mbuf,
            *mut mbuf,
            core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub pru_soreceive: Option<
        unsafe extern "C" fn(
            *mut socket,
            *mut *mut sockaddr,
            *mut uio,
            *mut *mut mbuf,
            *mut *mut mbuf,
            *mut core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub pru_sopoll: Option<
        unsafe extern "C" fn(
            *mut socket,
            core::ffi::c_int,
            *mut ucred,
            *mut core::ffi::c_void,
        ) -> core::ffi::c_int,
    >,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct sockopt {
    pub sopt_dir: sopt_dir,
    pub sopt_level: core::ffi::c_int,
    pub sopt_name: core::ffi::c_int,
    pub sopt_val: user_addr_t,
    pub sopt_valsize: size_t,
    pub sopt_p: *mut proc_0,
}
pub type sopt_dir = core::ffi::c_uint;
pub const SOPT_SET: sopt_dir = 1;
pub const SOPT_GET: sopt_dir = 0;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_78 {
    pub tqh_first: *mut socket_filter,
    pub tqh_last: *mut *mut socket_filter,
}
#[derive(Copy, Clone)]
#[repr(C)]
pub struct pr_usrreqs {
    pub pru_flags: uint32_t,
    pub pru_abort: Option<unsafe extern "C" fn(*mut socket) -> core::ffi::c_int>,
    pub pru_accept: Option<
        unsafe extern "C" fn(*mut socket, *mut *mut sockaddr) -> core::ffi::c_int,
    >,
    pub pru_attach: Option<
        unsafe extern "C" fn(
            *mut socket,
            core::ffi::c_int,
            *mut proc_0,
        ) -> core::ffi::c_int,
    >,
    pub pru_bind: Option<
        unsafe extern "C" fn(*mut socket, *mut sockaddr, *mut proc_0) -> core::ffi::c_int,
    >,
    pub pru_connect: Option<
        unsafe extern "C" fn(*mut socket, *mut sockaddr, *mut proc_0) -> core::ffi::c_int,
    >,
    pub pru_connect2: Option<
        unsafe extern "C" fn(*mut socket, *mut socket) -> core::ffi::c_int,
    >,
    pub pru_connectx: Option<
        unsafe extern "C" fn(
            *mut socket,
            *mut sockaddr,
            *mut sockaddr,
            *mut proc_0,
            uint32_t,
            sae_associd_t,
            *mut sae_connid_t,
            uint32_t,
            *mut core::ffi::c_void,
            uint32_t,
            *mut uio,
            *mut user_ssize_t,
        ) -> core::ffi::c_int,
    >,
    pub pru_control: Option<
        unsafe extern "C" fn(
            *mut socket,
            u_long,
            caddr_t,
            *mut ifnet,
            *mut proc_0,
        ) -> core::ffi::c_int,
    >,
    pub pru_detach: Option<unsafe extern "C" fn(*mut socket) -> core::ffi::c_int>,
    pub pru_disconnect: Option<unsafe extern "C" fn(*mut socket) -> core::ffi::c_int>,
    pub pru_disconnectx: Option<
        unsafe extern "C" fn(
            *mut socket,
            sae_associd_t,
            sae_connid_t,
        ) -> core::ffi::c_int,
    >,
    pub pru_listen: Option<
        unsafe extern "C" fn(*mut socket, *mut proc_0) -> core::ffi::c_int,
    >,
    pub pru_peeraddr: Option<
        unsafe extern "C" fn(*mut socket, *mut *mut sockaddr) -> core::ffi::c_int,
    >,
    pub pru_rcvd: Option<
        unsafe extern "C" fn(*mut socket, core::ffi::c_int) -> core::ffi::c_int,
    >,
    pub pru_rcvoob: Option<
        unsafe extern "C" fn(
            *mut socket,
            *mut mbuf,
            core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub pru_send: Option<
        unsafe extern "C" fn(
            *mut socket,
            core::ffi::c_int,
            *mut mbuf,
            *mut sockaddr,
            *mut mbuf,
            *mut proc_0,
        ) -> core::ffi::c_int,
    >,
    pub pru_send_list: Option<
        unsafe extern "C" fn(
            *mut socket,
            *mut mbuf,
            *mut u_int,
            core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub pru_sense: Option<
        unsafe extern "C" fn(
            *mut socket,
            *mut core::ffi::c_void,
            core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub pru_shutdown: Option<unsafe extern "C" fn(*mut socket) -> core::ffi::c_int>,
    pub pru_sockaddr: Option<
        unsafe extern "C" fn(*mut socket, *mut *mut sockaddr) -> core::ffi::c_int,
    >,
    pub pru_sopoll: Option<
        unsafe extern "C" fn(
            *mut socket,
            core::ffi::c_int,
            *mut ucred,
            *mut core::ffi::c_void,
        ) -> core::ffi::c_int,
    >,
    pub pru_soreceive: Option<
        unsafe extern "C" fn(
            *mut socket,
            *mut *mut sockaddr,
            *mut uio,
            *mut *mut mbuf,
            *mut *mut mbuf,
            *mut core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub pru_sosend: Option<
        unsafe extern "C" fn(
            *mut socket,
            *mut sockaddr,
            *mut uio,
            *mut mbuf,
            *mut mbuf,
            core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub pru_sosend_list: Option<
        unsafe extern "C" fn(
            *mut socket,
            *mut mbuf,
            size_t,
            *mut u_int,
            core::ffi::c_int,
        ) -> core::ffi::c_int,
    >,
    pub pru_socheckopt: Option<
        unsafe extern "C" fn(*mut socket, *mut sockopt) -> core::ffi::c_int,
    >,
    pub pru_preconnect: Option<unsafe extern "C" fn(*mut socket) -> core::ffi::c_int>,
    pub pru_defunct: Option<unsafe extern "C" fn(*mut socket) -> core::ffi::c_int>,
}
pub type sae_connid_t = __uint32_t;
pub type sae_associd_t = __uint32_t;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct C2RustUnnamed_79 {
    pub tqe_next: *mut protosw,
    pub tqe_prev: *mut *mut protosw,
}
pub type interface_filter_t = *mut ifnet_filter;
pub type iff_input_func = Option<
    unsafe extern "C" fn(
        *mut core::ffi::c_void,
        ifnet_t,
        protocol_family_t,
        *mut mbuf_t,
        *mut *mut core::ffi::c_char,
    ) -> errno_t,
>;
pub type iff_output_func = Option<
    unsafe extern "C" fn(
        *mut core::ffi::c_void,
        ifnet_t,
        protocol_family_t,
        *mut mbuf_t,
    ) -> errno_t,
>;
pub type iff_event_func = Option<
    unsafe extern "C" fn(
        *mut core::ffi::c_void,
        ifnet_t,
        protocol_family_t,
        *const kev_msg,
    ) -> (),
>;
pub type iff_ioctl_func = Option<
    unsafe extern "C" fn(
        *mut core::ffi::c_void,
        ifnet_t,
        protocol_family_t,
        core::ffi::c_ulong,
        *mut core::ffi::c_void,
    ) -> errno_t,
>;
pub type iff_detached_func = Option<
    unsafe extern "C" fn(*mut core::ffi::c_void, ifnet_t) -> (),
>;
#[derive(Copy, Clone)]
#[repr(C)]
pub struct iff_filter {
    pub iff_cookie: *mut core::ffi::c_void,
    pub iff_name: *const core::ffi::c_char,
    pub iff_protocol: protocol_family_t,
    pub iff_input: iff_input_func,
    pub iff_output: iff_output_func,
    pub iff_event: iff_event_func,
    pub iff_ioctl: iff_ioctl_func,
    pub iff_detached: iff_detached_func,
}
pub type scalable_counter_t = *mut uint64_t;
#[no_mangle]
pub unsafe extern "C" fn iflt_attach_internal(
    mut interface: ifnet_t,
    mut filter: *const iff_filter,
    mut filter_ref: *mut interface_filter_t,
) -> errno_t {
    if interface.is_null() {
        return 2 as errno_t;
    }
    return dlil_attach_filter(interface, filter, filter_ref, 0x2 as u_int32_t)
        as errno_t;
}
#[no_mangle]
pub unsafe extern "C" fn iflt_attach(
    mut interface: ifnet_t,
    mut filter: *const iff_filter,
    mut filter_ref: *mut interface_filter_t,
) -> errno_t {
    if interface.is_null() {
        return 2 as errno_t;
    }
    return dlil_attach_filter(interface, filter, filter_ref, 0 as u_int32_t) as errno_t;
}
#[no_mangle]
pub unsafe extern "C" fn iflt_detach(mut filter_ref: interface_filter_t) {
    dlil_detach_filter(filter_ref);
}
