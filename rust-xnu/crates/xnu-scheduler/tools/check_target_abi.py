#!/usr/bin/env python3
"""Compile the actual relevant pinned C layout declarations and current gate
assertions for freestanding Apple/AArch64/x86_64 targets. Not a full XNU build:
there is deliberately no SDK, platform header substitute or kernel link here.
"""
from pathlib import Path
import os, re, subprocess, tempfile
root=Path(__file__).resolve().parents[4]
PIN="f6217f891ac0bb64f3d375211650a4c1ff8ca1ea"
def original(path):return subprocess.check_output(["git","show",f"{PIN}:{path}"],cwd=root,text=True)
def block(s,a,b): i=s.index(a);return s[i:s.index(b,i)]
source="""
typedef __UINT64_TYPE__ uint64_t;
typedef __UINT32_TYPE__ uint32_t;
typedef __UINT16_TYPE__ uint16_t;
typedef __UINT8_TYPE__ uint8_t;
typedef uint64_t bitmap_t;
#define BITMAP_LEN(n) (((n)+63)/64)
#define CONFIG_RUST_SCHEDULER 1
#define CONFIG_SCHED_TIMESHARE_CORE 1
#define SCHED_TAILQ 1
#define SCHED_HEADQ 2
"""
q=original("osfmk/kern/queue.h")
source+=block(q,"struct queue_entry {","#if defined(KERNEL_PRIVATE)")
cq=original("osfmk/kern/circle_queue.h")
source+=block(cq,"typedef struct circle_queue_head {","static inline bool")
sched=original("osfmk/kern/sched.h")
for name in ["NRQS_MAX","MAXPRI","MINPRI","NOPRI","BASEPRI_REALTIME","NRQS"]:
    source+=re.search(r"^#define\s+"+name+r"\s+[^\n]*",sched,re.M)[0]+"\n"
for name in ["runq_stats","run_queue"]:
    source+=block(sched,"struct "+name+" {","};")+"};\n"
timer=original("osfmk/kern/timer.h")
source+=block(timer,"#if __LP64__","typedef struct timer")
pq=original("osfmk/kern/priority_queue.h")
source+=block(pq,"#ifdef __LP64__","#else /* __LP64__ */")+"#endif\n"
source+=block(pq,"struct priority_queue_sched_min {","#pragma mark generic interface")
for f in ["sched_prim.c","sched_clutch.c","timer.c"]:
    current=(root/"osfmk/kern"/f).read_text()
    # Only bridge assertions, identified by their Rust diagnostic text.
    source+="\n".join(re.findall(r"^[ \t]*_Static_assert\([^\n]*Rust[^\n]*",current,re.M))+"\n"
source+='#include "'+str(root/"osfmk/kern/rust_sched.h")+'"\n'
source+='#include "'+str(root/"osfmk/kern/rust_sched_wait.h")+'"\n'
for name in ['wait_result_t', 'wait_interrupt_t']:
    source+=re.search(r'typedef[^;]*\b'+name+r';',original('osfmk/kern/kern_types.h'))[0]+'\n'
assert re.search(r'__options_decl\(thread_handoff_option_t, uint32_t,',original('osfmk/kern/sched_prim.h'))
source+='typedef uint32_t thread_handoff_option_t;\n'
for path,pattern in [("thread.h",r"TH_(?:WAIT|RUN|UNINT|TERMINATE|WAIT_REPORT|WAKING|OPT_INTMASK|SFLAG_ABORT|SFLAG_ABORTSAFELY|SFLAG_ABORTED_MASK)"),("kern_types.h",r"THREAD_(?:UNINT|ABORTSAFE|WAITING|INTERRUPTED|WAIT_NOREPORT_KERNEL|WAIT_NOREPORT_USER)"),("ast.h",r"AST_NONE")]:
    for line in re.findall(r"^#define\s+(?:"+pattern+r")\s+[^\n]*",original("osfmk/kern/"+path),re.M):
        source+=line.split("/*")[0]+"\n"
source+='#define UINT64_MAX __UINT64_MAX__\n'
sched=original("osfmk/kern/sched.h")
source+=re.search(r"typedef enum \{\s*TH_MODE_NONE = 0,[\s\S]*?} sched_mode_t;",sched)[0]+"\n"
for p,n in [("thread.h","THREAD_TAG_CALLOUT"),("sched_prim.h","THREAD_HANDOFF_SETRUN_NEEDED"),("block_hint.h","kThreadWaitNone")]:
    declaration=re.search(n+r"\s*=\s*[^,]*",original("osfmk/kern/"+p))[0]
    source+="enum { "+declaration+" };\n"
adapter=(root/"osfmk/kern/rust_sched_wait_adapter.inc").read_text()
source+="\n".join(re.findall(r"^_Static_assert\([^\n]*Rust[^\n]*",adapter,re.M))+"\n"
# Verify selector ABI shared by Rust and every C native configuration.
header=(root/"osfmk/kern/rust_sched_wait.h").read_text()
rust=(root/"rust-xnu/crates/xnu-scheduler/src/wait_constants.rs").read_text()
for name,value in re.findall(r"XSW_([FO]_\w+)\s*=\s*(\d+)",header):
    assert re.search(r"const "+name+r": u32 = "+value+r";",rust),name
source+="_Static_assert(sizeof(struct runq_stats)==16,\"stats layout\");\n"
source+="_Static_assert(_Alignof(struct run_queue)==8,\"runqueue alignment\");\n"
with tempfile.TemporaryDirectory(prefix="scheduler-target-abi-") as d:
    c=Path(d)/"layout.c";c.write_text(source)
    for target in ["aarch64-none-elf","x86_64-none-elf","arm64-apple-darwin","arm64e-apple-darwin","x86_64-apple-darwin"]:
        for tagged in [0,1]:
            subprocess.run([os.environ.get("CC","clang"),"-target",target,"-std=gnu11","-ffreestanding","-nostdinc","-fsyntax-only","-Wall","-Wextra","-Werror",f"-DCONFIG_KERNEL_TAGGING={tagged}",str(c)],check=True)
            print(f"PASS C declaration/layout gate {target} tagged={tagged}")
