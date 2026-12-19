#!/usr/bin/env python3
"""Compile exact pinned and current production functions with service shims."""
import os, re, shlex, subprocess, sys
from pathlib import Path
PIN='f6217f891ac0bb64f3d375211650a4c1ff8ca1ea'
HERE=Path(__file__).resolve().parent.parent
ROOT=HERE.parents[2]

def pinned(path):
    return subprocess.check_output(['git','-C',str(ROOT),'show',f'{PIN}:{path}'],text=True)

def function(source, name):
    match=re.search(r'\n(?:__private_extern__\s+)?(?:int|void)\n'+name+r'\(',source)
    assert match, name
    start=match.start()+1
    brace=source.index('{',match.end())
    # The six selected bodies have balanced braces in their comments/strings.
    depth=0
    for i in range(brace,len(source)):
        depth += (source[i]=='{') - (source[i]=='}')
        if depth==0: return source[start:i+1]
    raise AssertionError(name)

def constants():
    result=''
    groups={
      'bsd/sys/proc_internal.h':['P_LINTRANSIT','P_LTRANSCOMMIT','P_LTRANSWAIT','P_LEXIT','P_LIST_DEADPARENT','PROC_CREATE_FORK','PROC_CREATE_SPAWN'],
      'bsd/sys/errno.h':['EAGAIN','EDEADLK'],
      'bsd/sys/resource.h':['RLIMIT_NPROC'], 'bsd/sys/acct.h':['AFORK'],
      'bsd/sys/event.h':['NOTE_FORK'],
      'osfmk/kern/task.h':['TCRW_CLEAR_INITIAL_WAIT','TCRW_CLEAR_FINAL_WAIT','TCRW_CLEAR_ALL_WAIT'],
    }
    for path,names in groups.items():
      source=pinned(path);current=(ROOT/path).read_text()
      for name in names:
        pattern=r'^#define\s+'+name+r'\s+.*$'
        definition=re.search(pattern,source,re.M).group(0)
        assert definition==re.search(pattern,current,re.M).group(0),(path,name)
        result+=definition+'\n'
    source=pinned('bsd/sys/proc_internal.h')
    for name in ['CLONEPROC_FORK','CLONEPROC_SPAWN']:
      value=re.search(r'\b'+name+r'\s*=\s*([^,]+),',source).group(1)
      result+=f'#define {name} {value}\n'
    return result

def generate(out):
    out.mkdir(parents=True,exist_ok=True)
    path='bsd/sys/proc_internal.h'
    original_header=pinned(path)
    assert original_header == (ROOT/path).read_text(), 'proc public/internal ABI changed; re-review required'
    consts=constants()
    current={p:(ROOT/p).read_text() for p in ['bsd/kern/kern_proc.c','bsd/kern/kern_fork.c']}
    reference={p:pinned(p) for p in current}
    configs=[(1,1,0,0,1),(0,0,0,0,0),(1,1,1,1,1),(1,1,1,0,1)]
    units=[]
    for config,(mac,dtrace,development,osx,assertions) in enumerate(configs):
      for variant,trans_gate,fork_gate,source in [('reference',0,0,reference),('integrated',1,1,current),('disabled',0,0,current),('fork_only',0,1,current),('transition_only',1,0,current)]:
        prefix=f'{variant}{config}_'
        prologue=f'#define PREFIX {prefix}\n#define CONFIG_MACF {mac}\n#define CONFIG_DTRACE {dtrace}\n#define DEVELOPMENT {development}\n#define DEBUG 0\n#define TEST_ASSERT {assertions}\n#define XNU_RUST_PROC_TRANS {trans_gate}\n#define XNU_RUST_FORK {fork_gate}\n'
        if osx: prologue+='#define XNU_TARGET_OS_OSX 1\n'
        body=prologue+consts+(HERE/'tests/oracle_prelude.h').read_text()
        if trans_gate or fork_gate:
            body+='\n#include "proc_transition_rust.h"\n#include "fork_lifecycle_rust.h"\n'
        for path,names in [('bsd/kern/kern_proc.c',['proc_transstart','proc_transcommit','proc_transend','proc_transwait']),('bsd/kern/kern_fork.c',['fork1','fork'])]:
            body+='\n'+'\n\n'.join(function(source[path],n) for n in names)+'\n'
        body+='\n'+(HERE/'tests/oracle_runner.c').read_text()
        file=out/(prefix+'oracle.c');file.write_text(body);units.append(file)
    return units

def main():
    from build_wait_oracle import generate_wait
    out=Path(sys.argv[1]); files=generate(out)+generate_wait(out)
    objs=[]
    for file in files:
        obj=file.with_suffix('.o')
        command=shlex.split(os.environ.get('CC','cc'))+['-std=c11','-O2','-Wall','-Wextra','-Werror','-c',str(file),'-I',str(ROOT/'bsd/kern'),'-I',str(out),'-fno-strict-aliasing','-o',str(obj)]
        subprocess.run(command,check=True);objs.append(obj)
    subprocess.run(shlex.split(os.environ.get('AR','ar'))+['crs',str(out/'libbsd_lifecycle_oracle.a'),*map(str,objs)],check=True)
if __name__=='__main__':main()
