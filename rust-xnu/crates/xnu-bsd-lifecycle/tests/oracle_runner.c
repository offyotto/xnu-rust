void FN(run)(const struct input *input, struct output *output) {
    in=*input; memset(&out,0,sizeof(out));
    memset(&parent_object,0,sizeof(parent_object)); memset(&child_object,0,sizeof(child_object));
    parent_task.proc=&parent_object; child_task.proc=&child_object;
    caller_thread.task=&parent_task; caller_thread.active=!in.thread_inactive;
    child_thread_object.task=&child_task;
    parent_object.pid=41; parent_object.task=&parent_task;
    parent_object.p_lflag=in.parent_dead ? P_LEXIT : 0;
    child_object.pid=173; child_object.task=&child_task;
    child_object.p_lflag=in.flags;
    child_object.p_transholder = in.holder==0 ? NULL : in.holder==1 ? &caller_thread : &other_thread;
    current_proc_value=in.current ? &child_object : &parent_object;
    nprocs=in.nprocs; maxproc=in.maxproc; user_count=in.user_count;
    process_lock_owned=in.locked!=0; list_owned=0; sleep_index=0;
    signal_owned=1; task_refs=1; thread_refs=1;
    control_copied=map_ready=ipc_enabled=security_set=return_cleared=terminated=0;
    dtrace_proc_waitfor_exec_ptr=in.dtrace_hook ? wait_hook : NULL;
    dtrace_proc_waitfor_hook=NULL;
    int32_t retval[2]={-77,-88};
    thread_t child=&other_thread;
    switch(in.operation) {
      case 0: out.error=proc_transstart(&child_object,in.locked,in.nonblock); break;
      case 1: proc_transcommit(&child_object,in.locked); break;
      case 2: proc_transend(&child_object,in.locked); break;
      case 3: out.error=proc_transwait(&child_object,in.locked); break;
      case 4: out.error=fork1(&parent_object,&child,in.kind,(coalition_t *)&in); break;
      case 5: out.error=fork(&parent_object,NULL,retval); break;
      default: abort();
    }
    out.retval0=retval[0]; out.retval1=retval[1];
    out.child_out=child==&child_thread_object ? 1 : child==&other_thread ? 2 : 3;
    out.flags=child_object.p_lflag; out.acflag=child_object.p_acflag;
    out.listflag=child_object.p_listflag; out.holder=holder_id(child_object.p_transholder);
    out.process_lock=process_lock_owned; out.list_lock=list_owned;
    out.task_refs=task_refs; out.thread_refs=thread_refs; out.signal_owned=signal_owned;
    out.sleep_count=sleep_index; out.user_count=user_count;
    *output=out;
}
#if XNU_RUST_FORK && XNU_RUST_PROC_TRANS
size_t FN(abi_size)(int which) { return which ? sizeof(struct xnu_rust_fork_ops) : sizeof(struct xnu_rust_transition_ops); }
size_t FN(abi_offset)(int which) { return which ? offsetof(struct xnu_rust_fork_ops,fork_kind) : offsetof(struct xnu_rust_transition_ops,in_transit); }
#endif
