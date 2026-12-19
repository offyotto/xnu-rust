#include <stdio.h>
#include <stdlib.h>
#include <string.h>
struct wait_child_input {int32_t pid,pgrp,state,shadow;uint32_t lflags,flags,listflags,xstat;int32_t has_rusage;};
struct wait_input {
 int32_t operation,pid,options,parent_pgrp,caller64,mac_error,status_error,rusage_error;
 int32_t want_status,want_rusage,child_count,sigblocked,continuation_error,sleep_error,sleep_action,collision_action,partial;
 struct wait_child_input children[3];
};
struct wait_event {int32_t kind,arg;uint32_t lflags[3],flags[3],listflags[3],siglist;int32_t listlock,proclock;};
struct wait_output {
 int32_t error,retval0,retval1,pid,listlock,proclock,sleeps,collisions,args_saved,retval_saved,reaped,reap_flags;
 uint32_t lflags[3],flags[3],listflags[3],siglist;
 uint32_t event_count;struct wait_event events[128];
 uint8_t status[16],usage[256];
};
static struct wait_input wi;
static struct wait_output wo;
static struct proc parent,children[3];
static struct rusage_superset usages[3];
static struct uthread uth;
static struct wait4_nocancel_args arguments;
static int list_owned,proc_owned,retval_storage[2],sleep_count,collision_count;
static void require(int e,const char*s){if(!e){fprintf(stderr,"wait fixture invariant: %s\n",s);abort();}}
#define CHECK(e) require(!!(e),#e)
static int id(proc_t p){if(p==&parent)return -1;for(int i=0;i<3;i++)if(p==&children[i])return i;abort();}
static void event(int k,int a){
 CHECK(wo.event_count<128);struct wait_event *e=&wo.events[wo.event_count++];
 e->kind=k;e->arg=a;e->siglist=uth.uu_siglist;e->listlock=list_owned;e->proclock=proc_owned;
 for(int i=0;i<3;i++){e->lflags[i]=children[i].p_lflag;e->flags[i]=children[i].p_flag;e->listflags[i]=children[i].p_listflag;}
}
SERVICE void wait_audit_pid(int pid){event(1,pid);}
SERVICE void proc_list_lock(void){CHECK(!list_owned);list_owned=1;event(2,0);}
SERVICE void proc_list_unlock(void){CHECK(list_owned);event(3,0);list_owned=0;}
SERVICE void proc_lock(proc_t p){CHECK(proc_owned==0);proc_owned=id(p)+2;event(4,id(p));}
SERVICE void proc_unlock(proc_t p){CHECK(proc_owned==id(p)+2);event(5,id(p));proc_owned=0;}
SERVICE int proc_getpid(proc_t p){event(6,id(p));return p->pid;}
SERVICE int proc_is_shadow(proc_t p){CHECK(list_owned);event(7,id(p));return p->shadow;}
SERVICE int mac_proc_check_wait(proc_t q,proc_t p){CHECK(q==&parent && p && !list_owned);event(8,id(p));return wi.mac_error;}
SERVICE uthread_t current_uthread(void){event(9,0);return &uth;}
SERVICE thread_t current_thread(void){event(10,0);return &uth;}
SERVICE proc_t current_proc(void){event(11,0);return &parent;}
SERVICE void *get_bsdthread_info(thread_t t){CHECK(t==&uth);event(12,0);return &uth;}
SERVICE void thread_set_pending_block_hint(thread_t t,int hint){CHECK(t==&uth && hint==kThreadWaitOnProcess);event(13,0);}
SERVICE int msleep(void *ev,void *lock,int pri,const char *msg,void *timeout){
 CHECK(list_owned && lock==&proc_list_mlock && pri==PWAIT && !strcmp(msg,"waitcoll") && !timeout);
 CHECK(uth.uu_save.uus_wait4_data.args==&arguments);
 int i;for(i=0;i<3;i++)if(ev==&children[i].p_stat)break;CHECK(i<3);
 event(14,i);CHECK(++collision_count<4);children[i].p_listflag&=~P_LIST_WAITING;
 if(wi.collision_action==1)children[i].p_stat=SZOMB;
 if(wi.collision_action==2){if(parent.p_children.lh_first==&children[i])parent.p_children.lh_first=children[i].p_sibling.le_next;else{proc_t p=parent.p_children.lh_first;while(p&&p->p_sibling.le_next!=&children[i])p=p->p_sibling.le_next;CHECK(p);p->p_sibling.le_next=children[i].p_sibling.le_next;}}
 return -7;
}
SERVICE int msleep0(void *q,void *lock,int pri,const char *msg,int timeout,int (*continuation)(int)){
 CHECK(q==&parent && lock==&proc_list_mlock && pri==(PWAIT|PCATCH|PDROP) && !strcmp(msg,"wait") && !timeout && continuation==wait1continue);
 CHECK(list_owned && uth.uu_save.uus_wait4_data.args==&arguments && uth.uu_save.uus_wait4_data.retval==retval_storage);
 event(15,0);list_owned=0;CHECK(++sleep_count<4);
 if(wi.sleep_action && sleep_count==1){CHECK(parent.p_children.lh_first);parent.p_children.lh_first->p_stat=SZOMB;return 0;}
 return wi.sleep_error;
}
SERVICE void wakeup(void *ev){int i;for(i=0;i<3;i++)if(ev==&children[i].p_stat)break;CHECK(i<3 && list_owned && !(children[i].p_listflag&P_LIST_WAITING));event(16,i);}
SERVICE int copyout(caddr_t src,user_addr_t addr,size_t len){
 CHECK(!list_owned);CHECK(addr==0x10||addr==0x20);event(17,(int)len);
 uint8_t *dst=addr==0x10?wo.status:wo.usage;size_t cap=addr==0x10?sizeof(wo.status):sizeof(wo.usage);CHECK(len<=cap);
 int err=addr==0x10?wi.status_error:wi.rusage_error;
 size_t n=err?(wi.partial ? len/2:0):len;memcpy(dst,src,n);return err;
}
SERVICE void OSBitAndAtomic(uint32_t mask,uint32_t *field){int i;for(i=0;i<3;i++)if(field==&children[i].p_flag)break;CHECK(i<3&&!list_owned);*field&=mask;event(18,i);}
SERVICE void reap_child_locked(proc_t q,proc_t p,reap_flags_t flags){CHECK(q==&parent&&!list_owned&&(p->p_listflag&P_LIST_WAITING));wo.reaped=id(p)+1;wo.reap_flags=(int)flags;event(19,id(p));}
SERVICE void __pthread_testcancel(int why){CHECK(why==1);event(20,0);}
void FN(run_wait)(const struct wait_input *input,struct wait_output *output){
 wi=*input;memset(&wo,0,sizeof(wo));memset(&parent,0,sizeof(parent));memset(children,0,sizeof(children));memset(usages,0,sizeof(usages));memset(&uth,0,sizeof(uth));
 memset(wo.status,0xa5,sizeof(wo.status));memset(wo.usage,0xa5,sizeof(wo.usage));
 CHECK(wi.child_count>=0&&wi.child_count<=3);
 parent.p_pgrpid=wi.parent_pgrp;parent.caller64=wi.caller64;
 parent.p_children.lh_first=wi.child_count?&children[0]:NULL;
 for(int i=0;i<3;i++){
  const struct wait_child_input *c=&wi.children[i];proc_t p=&children[i];
  p->pid=c->pid;p->p_pgrpid=c->pgrp;p->p_stat=c->state;p->shadow=c->shadow;p->p_lflag=c->lflags;p->p_flag=c->flags;p->p_listflag=c->listflags;p->p_xstat=c->xstat;
  p->p_sibling.le_next=i+1<wi.child_count?&children[i+1]:NULL;p->p_ru=c->has_rusage?&usages[i]:NULL;
  usages[i].ru.ru_utime.tv_sec=INT64_C(0x123456789);usages[i].ru.ru_utime.tv_usec=12345;
  usages[i].ru.ru_stime.tv_sec=-123;usages[i].ru.ru_stime.tv_usec=54321;
  usages[i].ru.ru_maxrss=INT64_C(0x8877665544);usages[i].ru.ru_nivcsw=-567;
 }
 arguments=(struct wait4_nocancel_args){wi.pid,wi.want_status?0x10:0,wi.options,wi.want_rusage?0x20:0};
 retval_storage[0]=-77;retval_storage[1]=-88;
 uth.uu_sigmask=wi.sigblocked?sigmask(SIGCHLD):0;uth.uu_siglist=0x80000000|sigmask(SIGCHLD);
 list_owned=proc_owned=sleep_count=collision_count=0;
 if(wi.operation==2){uth.uu_save.uus_wait4_data.args=&arguments;uth.uu_save.uus_wait4_data.retval=retval_storage;wo.error=wait1continue(wi.continuation_error);}
 else if(wi.operation==1)wo.error=wait4(&parent,(struct wait4_args *)&arguments,retval_storage);
 else wo.error=wait4_nocancel(&parent,&arguments,retval_storage);
 wo.retval0=retval_storage[0];wo.retval1=retval_storage[1];wo.pid=arguments.pid;wo.listlock=list_owned;wo.proclock=proc_owned;
 wo.sleeps=sleep_count;wo.collisions=collision_count;wo.args_saved=uth.uu_save.uus_wait4_data.args==&arguments;wo.retval_saved=uth.uu_save.uus_wait4_data.retval==retval_storage;
 wo.siglist=uth.uu_siglist;for(int i=0;i<3;i++){wo.lflags[i]=children[i].p_lflag;wo.flags[i]=children[i].p_flag;wo.listflags[i]=children[i].p_listflag;}
 *output=wo;
}
#if XNU_RUST_WAIT4
size_t FN(wait_abi_size)(void){return sizeof(struct xnu_rust_wait4_ops);}
size_t FN(wait_abi_offset)(void){return offsetof(struct xnu_rust_wait4_ops,zombie);}
#endif
