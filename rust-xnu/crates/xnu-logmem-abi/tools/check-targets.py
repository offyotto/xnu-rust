#!/usr/bin/env python3
"""Actual native candidate -> Rust target objects, with explicit SDK declaration shims.
No native kernel activation, Apple link, protected ABI or boot claim.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--out',type=Path,default=Path('/tmp/xnu30-logmem-codegen'))
p.add_argument('--target',action='append')
a=p.parse_args()
here=Path(__file__).resolve().parents[1]
root=here.parents[2]
sys.path.insert(0,str(root/'rust-xnu/tools'))
import aggregate
out=a.out.resolve(); out.mkdir(parents=True,exist_ok=True)
selected=[{'crate':'xnu-logmem-abi','features':[]}]
aggregate.generate_project(selected,out/'project',False)
def run(args,**kwargs):
    print('+',' '.join(map(str,args)),flush=True)
    return subprocess.run(list(map(str,args)),check=True,**kwargs)
def strip_includes(text):
    return '\n'.join(line for line in text.splitlines() if not line.lstrip().startswith('#include'))
prelude=(here/'tests/target_prelude.h').read_text()
header=strip_includes((root/'libkern/os/log_mem.h').read_text())
body=strip_includes((root/'libkern/os/log_mem.c').read_text())
c=out/'actual-log_mem.c'
c.write_text('#define XNU_RUST_LOGMEM 1\n'+prelude+'\n'+header+'\n#include "log_mem_rust.h"\n'+body)
abi=out/'private-abi.c'
abi.write_text('''#include "log_mem_rust.h"
#ifdef __cplusplus
#define CHECK static_assert
#define ALIGN alignof
#else
#define CHECK _Static_assert
#define ALIGN _Alignof
#endif
CHECK(sizeof(struct xnu_logmem_view)==80,"view size");
CHECK(ALIGN(struct xnu_logmem_view)==8,"view alignment");
CHECK(offsetof(struct xnu_logmem_view,memory)==0,"memory");
CHECK(offsetof(struct xnu_logmem_view,bitmap)==8,"bitmap");
CHECK(offsetof(struct xnu_logmem_view,capacity_order)==16,"capacity");
CHECK(offsetof(struct xnu_logmem_view,minimum_order)==24,"minimum");
CHECK(offsetof(struct xnu_logmem_view,maximum_order)==32,"maximum");
CHECK(offsetof(struct xnu_logmem_view,counters)==40,"counters");
void *call_allocate(void *context, const struct xnu_logmem_view *view, size_t *amount) {
    return xnu_logmem_allocate(context,view,amount,1);
}
uint32_t call_release(void *context, const struct xnu_logmem_view *view, void *address, size_t amount) {
    return xnu_logmem_release(context,view,address,amount,1);
}
''')
exports=['xnu_logmem_allocate','xnu_logmem_release']
entries=['logmem_'+s for s in ['alloc','alloc_locked','free','free_locked','init','required_size','max_size','empty','ready']]
reports={}
for target in a.target or ['x86_64-unknown-none','aarch64-unknown-none-softfloat','x86_64-apple-darwin','aarch64-apple-darwin']:
    flags=['-C','panic=abort','-C','no-redzone=yes','-C','force-frame-pointers=yes','-C','codegen-units=1','-C','force-unwind-tables=no','-C','no-vectorize-loops','-C','no-vectorize-slp','-C','relocation-model=static']
    if target.startswith('aarch64'): flags+=['-Zfixed-x18']
    env=os.environ.copy()
    env.pop('RUSTFLAGS',None)
    env.update(RUSTC_BOOTSTRAP='1',CARGO_ENCODED_RUSTFLAGS='\x1f'.join(flags),CARGO_TARGET_DIR=str(out/'cargo'),CARGO_INCREMENTAL='0')
    env.setdefault('CARGO_HOME','/tmp/xnu-04-cargo')
    run(['cargo','build','--manifest-path',out/'project/Cargo.toml','--release','--target',target,'-Zbuild-std=core,compiler_builtins','--offline'],env=env)
    archive=out/'cargo'/target/'release/libxnu_kernel_aggregate.a'
    triple={'x86_64-unknown-none':'x86_64-none-elf','aarch64-unknown-none-softfloat':'aarch64-none-elf'}.get(target,target)
    cflags=['--target='+triple,'-ffreestanding','-fno-builtin','-fno-stack-protector','-fno-unwind-tables','-fno-asynchronous-unwind-tables','-ffunction-sections','-fdata-sections','-O2','-Wall','-Wextra','-Werror','-Wno-sign-compare','-mno-red-zone','-fno-omit-frame-pointer','-I',root/'libkern/os']
    cflags+=['-mgeneral-regs-only','-ffixed-x18'] if target.startswith('aarch64') else ['-mno-sse','-mno-sse2','-mno-avx']
    if 'apple' in target:cflags+=['-mkernel']
    obj=out/(target+'-native.o')
    run(['clang',*cflags,'-std=c11','-c',c,'-o',obj])
    for language,compiler,std in [('c','clang','c11'),('cpp','clang++','c++17')]:
        run([compiler,*cflags,'-std='+std,'-x','c' if language=='c' else 'c++','-c',abi,'-o',out/(target+'-abi-'+language+'.o')])
    undefined=subprocess.check_output(['llvm-nm','--undefined-only',str(obj)],text=True)
    assert all(name in undefined for name in exports),(target,undefined)
    if 'apple' not in target:
        linked=out/(target+'-reachable.o')
        run(['ld.lld','-r','--gc-sections',*[f'--undefined={name}' for name in entries],obj,archive,'-o',linked])
        report=aggregate.audit_object(linked,entries+exports,{'lck_spin_lock','lck_spin_unlock','lck_spin_init','bzero','page_mask','panic','memcpy','memset','memmove','memcmp','bcmp'},target)
        reports[target]=report
    else:
        names=subprocess.check_output(['llvm-nm','--defined-only',str(archive)],text=True)
        assert all(name in names for name in exports)
        reports[target]={'status':'Mach-O codegen/private ABI only; not kernel ABI or link approved'}
# Explicit fail-closed candidate header checks. No protected native build is enabled.
for triple,define in [('arm64e-apple-macos11',None),('armv7-none-eabi',None),('aarch64-none-elf','XNU_RUST_PROTECTED_ABI=1'),('aarch64-none-elf','CONFIG_SPTM=1'),('aarch64-none-elf','XNU_MONITOR=1')]:
    command=['clang','--target='+triple,'-ffreestanding','-I',str(root/'libkern/os'),'-c',str(abi),'-o',str(out/'rejected.o')]
    if define:command+=['-D'+define]
    result=subprocess.run(command,capture_output=True,text=True)
    assert result.returncode!=0 and 'Rust logmem' in result.stderr,(command,result.stderr)
reports['inputs']={str(path.relative_to(root)):hashlib.sha256(path.read_bytes()).hexdigest() for path in [root/'libkern/os/log_mem.c',root/'libkern/os/log_mem.h',root/'libkern/os/log_mem_rust.h',here/'src/lib.rs',root/'rust-xnu/crates/xnu-logmem/src/tree.rs',root/'rust-xnu/kernel/runtime.rs',root/'rust-xnu/tools/aggregate.py']}
(out/'verification.json').write_text(json.dumps(reports,indent=2)+'\n')
print(json.dumps(reports,indent=2))
