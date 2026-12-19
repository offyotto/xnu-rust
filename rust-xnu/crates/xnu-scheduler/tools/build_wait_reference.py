#!/usr/bin/env python3
"""Exact source differential oracle across all 32 autojoin/KPERF/backtrace/SMT/AMP
configurations. C headers/leaf primitives are explicit mocks, not native XNU.
Original, current-disabled, and current-enabled entry bodies compile separately.
"""
from pathlib import Path
import os, re, subprocess, sys
root, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
crate = Path(__file__).resolve().parents[1]
PIN='f6217f891ac0bb64f3d375211650a4c1ff8ca1ea'
def original(p):return subprocess.check_output(['git','show',f'{PIN}:{p}'],cwd=root,text=True)
def function(source,name):
    match=re.search(r'^[\w *]+\n'+name+r'\(',source,re.M)
    start=match.start();brace=source.index('{',match.end());depth=1;i=brace+1
    while depth:
        if source[i]=='{':depth+=1
        if source[i]=='}':depth-=1
        i+=1
    return source[start:i]+'\n'
names=['thread_timer_expire','thread_unblock','thread_allowed_for_handoff','thread_go','thread_mark_wait_locked','thread_interrupt_level','thread_run_queue_remove_for_handoff','thread_prepare_for_handoff','thread_quantum_init']
base=original('osfmk/kern/sched_prim.c');current=(root/'osfmk/kern/sched_prim.c').read_text()
consts=[]
# Constants come from the pinned real declarations, not the candidate Rust values.
for path,pattern in [('osfmk/kern/thread.h',r'TH_(?:WAIT|RUN|UNINT|TERMINATE|WAIT_REPORT|WAKING|OPT_INTMASK|SFLAG_ABORT|SFLAG_ABORTSAFELY|SFLAG_ABORTED_MASK)'),('osfmk/kern/kern_types.h',r'THREAD_(?:UNINT|ABORTSAFE|WAITING|INTERRUPTED|WAIT_NOREPORT_KERNEL|WAIT_NOREPORT_USER)'),('osfmk/kern/ast.h',r'AST_NONE')]:
    consts+=re.findall(r'^#define\s+(?:'+pattern+r')\s+[^\n]*',original(path),re.M)
consts += ['#define TH_MODE_REALTIME 1','#define TH_MODE_FIXED 2','#define THREAD_TAG_CALLOUT 2','#define THREAD_HANDOFF_SETRUN_NEEDED 1','#define kThreadWaitNone 0']
# Check the pinned enums the above five values describe, rejecting changes.
assert 'TH_MODE_NONE = 0,' in original('osfmk/kern/sched.h')
assert re.search(r'TH_MODE_NONE = 0,[^\n]*\n\s*TH_MODE_REALTIME,[^\n]*\n\s*TH_MODE_FIXED,',original('osfmk/kern/sched.h'))
for p,n,v in [('thread.h','THREAD_TAG_CALLOUT','0x02'),('sched_prim.h','THREAD_HANDOFF_SETRUN_NEEDED','0x1'),('block_hint.h','kThreadWaitNone','0x00')]:
    assert re.search(n+r'\s*=\s*'+v+r'\s*,',original('osfmk/kern/'+p))
(out/'wait_constants.h').write_text('\n'.join(c.split('/*')[0] for c in consts)+'\n')
(out/'wait_prelude.h').write_text((crate/'tests/wait_prelude.h').read_text())
header=(root/'osfmk/kern/rust_sched_wait.h').read_text()
adapter=(root/'osfmk/kern/rust_sched_wait_adapter.inc').read_text()
adapter=re.sub(r'^#include[^\n]*\n','',adapter,flags=re.M)
current=re.sub(r'^#include[^\n]*\n','',current,flags=re.M)
primitives=['read','write','op','current_thread','current_processor']
objects=[]
flags=['-O2','-g','-Wall','-Wextra','-Werror','-Wno-unused-but-set-variable','-I'+str(out)]
if os.environ.get('XNU_REFERENCE_SANITIZE'):
    sanitizer='thread' if os.environ['XNU_REFERENCE_SANITIZE']=='thread' else 'address,undefined'
    flags+=['-fsanitize='+sanitizer,'-fno-omit-frame-pointer']
protos=''
entries=[]
for cfg in range(32):
    c=''.join(f'#define {name} {(cfg>>i)&1}\n' for i,name in enumerate(['CONFIG_SCHED_AUTO_JOIN','KPERF','SCHED_TRACE_THREAD_WAKEUPS','CONFIG_SCHED_SMT','__AMP__']))
    for mode,source in [('old',base),('off',current),('on',current)]:
        prefix=f'wait_{mode}_{cfg}_'
        code=c+f'#define CONFIG_RUST_SCHEDULER {int(mode=="on")}\n'
        code+=''.join(f'#define {n} {prefix}{n}\n' for n in names)
        if mode=='on':code+=''.join(f'#define xnu_sched_wait_{n} {prefix}{n}\n' for n in primitives)
        code+='#include "wait_prelude.h"\n'+header+'\n'
        if mode=='on':code+=adapter+'\n'
        code+='\n'.join(function(source,n) for n in names)
        path=out/f'wait_{mode}_{cfg}.c';path.write_text(code)
        obj=path.with_suffix('.o')
        subprocess.run([os.environ.get('CC','clang'),'-std=gnu11',*flags,'-c',str(path),'-o',str(obj)],check=True)
        objects.append(obj)
        protos+=f'extern void {prefix}thread_quantum_init(thread_t,uint64_t);\n'
        protos+=f'extern void {prefix}thread_timer_expire(void *,void *);\nextern int {prefix}thread_unblock(thread_t,int);\nextern int {prefix}thread_allowed_for_handoff(thread_t);\nextern void {prefix}thread_go(thread_t,int,bool);\nextern int {prefix}thread_mark_wait_locked(thread_t,int);\nextern int {prefix}thread_interrupt_level(int);\nextern thread_t {prefix}thread_run_queue_remove_for_handoff(thread_t);\nextern thread_t {prefix}thread_prepare_for_handoff(thread_t,uint32_t);\n'
        if mode=='on':
            protos+=f'extern uint64_t {prefix}read(thread_t,uint32_t);\nextern void {prefix}write(thread_t,uint32_t,uint64_t);\nextern uint64_t {prefix}op(thread_t,void *,uint32_t,uint64_t);\nextern thread_t {prefix}current_thread(void);\nextern processor_t {prefix}current_processor(void);\n'
        entry='{'+','.join(prefix+n for n in names)
        entry+=','+(','.join(prefix+n for n in primitives) if mode=='on' else 'NULL,NULL,NULL,NULL,NULL')+'}'
        entries.append(entry)
protos+='static const struct wait_api all_apis[]={\n'+',\n'.join(entries)+'\n};\n'
(out/'wait_apis.h').write_text(protos)
obj=out/'wait_reference.o'
subprocess.run([os.environ.get('CC','clang'),'-std=gnu11',*flags,'-c',str(crate/'tests/wait_reference.c'),'-o',str(obj)],check=True)
objects.append(obj)
subprocess.run([os.environ.get('AR','ar'),'crs',str(out/'libscheduler_reference.a'),*map(str,objects)],check=True)
