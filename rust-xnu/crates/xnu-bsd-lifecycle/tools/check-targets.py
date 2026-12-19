#!/usr/bin/env python3
"""Candidate Rust + extracted actual C entries; no SDK/layout/boot claim."""
import argparse,os,re,subprocess
from pathlib import Path
from build_oracle import HERE,ROOT,constants,function
from build_wait_oracle import resource_shims,wait_constants,wait_bodies
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--out',type=Path,default=Path('/tmp/xnu22-targets'))
p.add_argument('--target',action='append')
a=p.parse_args();a.out.mkdir(parents=True,exist_ok=True);out=a.out.resolve()
NAMES=['proc_transstart','proc_transcommit','proc_transend','proc_transwait','fork1','fork']
def run(command,**kwargs):
    print('+',' '.join(map(str,command)),flush=True)
    return subprocess.run(list(map(str,command)),check=True,**kwargs)
consts=constants()
sources={f:(ROOT/f'bsd/kern/{f}.c').read_text() for f in ['kern_proc','kern_fork']}
paths=[]
for trans_gate,fork_gate in [(0,0),(1,1),(0,1),(1,0)]:
  for cfg in [0,1]:
    unit=f'#define XNU_RUST_PROC_TRANS {trans_gate}\n#define XNU_RUST_FORK {fork_gate}\n#define CONFIG_MACF {cfg}\n#define CONFIG_DTRACE {cfg}\n#define DEVELOPMENT 0\n#define DEBUG 0\n'+consts+(HERE/'tests/target_prelude.h').read_text()+'\n#include "proc_transition_rust.h"\n#include "fork_lifecycle_rust.h"\n'
    for f,names in [('kern_proc',NAMES[:4]),('kern_fork',NAMES[4:])]:
      unit+='\n\n'.join(function(sources[f],name) for name in names)+'\n'
    file=out/f'candidate-trans{trans_gate}-fork{fork_gate}-cfg{cfg}.c';file.write_text(unit);paths.append((trans_gate,fork_gate,cfg,file))
resource_shims(out)
wait_paths=[]
for gate in [0,1]:
  for mac in [0,1]:
    unit=f'#define PREFIX \n#define WAIT_TARGET 1\n#define CONFIG_MACF {mac}\n#define XNU_RUST_WAIT4 {gate}\n'+wait_constants()+'\n'+(HERE/'tests/wait_common.h').read_text()
    unit+='\n#include "wait4_lifecycle_rust.h"\n'+wait_bodies((ROOT/'bsd/kern/kern_exit.c').read_text())
    file=out/f'wait4-gate{gate}-mac{mac}.c';file.write_text(unit);wait_paths.append((gate,mac,file))
for target in a.target or ['aarch64-unknown-none-softfloat','x86_64-unknown-none','aarch64-apple-darwin','x86_64-apple-darwin']:
    env=os.environ.copy();env['RUSTC_BOOTSTRAP']='1';env.setdefault('CARGO_HOME','/tmp/xnu-04-cargo');env['CARGO_TARGET_DIR']=str(out/'cargo')
    env['RUSTFLAGS']='-C panic=abort -C no-redzone=yes -C force-frame-pointers=yes -C no-vectorize-loops -C no-vectorize-slp'+(' -Z fixed-x18=yes' if target.startswith('aarch64') else '')
    run(['cargo','build','--manifest-path',HERE/'kernel/Cargo.toml','--release','--target',target,'-Z','build-std=core','--offline'],env=env)
    archive=out/'cargo'/target/'release/libxnu_bsd_lifecycle_kernel_fixture.a'
    symbols=subprocess.check_output(['llvm-nm','--defined-only',str(archive)],text=True)
    for name in NAMES+['wait4']: assert 'xnu_rust_'+name in symbols,(target,name)
    triple={'aarch64-unknown-none-softfloat':'aarch64-none-elf','x86_64-unknown-none':'x86_64-none-elf'}.get(target,target)
    flags=['-mgeneral-regs-only','-ffixed-x18'] if target.startswith('aarch64') else ['-mno-red-zone']
    if 'apple' in target: flags+=['-mkernel']
    for trans_gate,fork_gate,cfg,file in paths:
      obj=out/f'{target}-trans{trans_gate}-fork{fork_gate}-cfg{cfg}.o'
      run(['clang','--target='+triple,'-ffreestanding','-fno-builtin','-fno-stack-protector','-std=c11','-O2','-Wall','-Wextra','-Werror',*flags,'-c',file,'-I',ROOT/'bsd/kern','-o',obj])
      refs=subprocess.check_output(['llvm-nm','--undefined-only',str(obj)],text=True)
      for name in NAMES:
        assert ('xnu_rust_'+name in refs)==bool(trans_gate if name.startswith('proc_trans') else fork_gate),(target,trans_gate,fork_gate,name)
      if (trans_gate or fork_gate) and 'apple' not in target:
        linked=obj.with_name(obj.stem+'-linked.o')
        run(['ld.lld','-r',obj,archive,'-o',linked])
        refs=subprocess.check_output(['llvm-nm','--undefined-only',str(linked)],text=True)
        assert 'xnu_rust_' not in refs,(target,refs)
        print('remaining native/mock services (not kernel linked):\n'+refs)
    for gate,mac,file in wait_paths:
      obj=out/f'{target}-wait4-gate{gate}-mac{mac}.o'
      run(['clang','--target='+triple,'-ffreestanding','-fno-builtin','-fno-stack-protector','-std=c11','-O2','-Wall','-Wextra','-Werror',*flags,'-c',file,'-I',ROOT/'bsd/kern','-I',out,'-o',obj])
      refs=subprocess.check_output(['llvm-nm','--undefined-only',str(obj)],text=True)
      assert ('xnu_rust_wait4' in refs)==bool(gate),(target,gate,refs)
      if gate and 'apple' not in target:
        linked=obj.with_name(obj.stem+'-linked.o')
        run(['ld.lld','-r',obj,archive,'-o',linked])
        refs=subprocess.check_output(['llvm-nm','--undefined-only',str(linked)],text=True)
        assert 'xnu_rust_' not in refs,(target,refs)
        print('remaining wait4 native services (not kernel linked):\n'+refs)
    print(target,'candidate codegen and C→Rust symbol references passed; native layouts/link/boot remain open')
