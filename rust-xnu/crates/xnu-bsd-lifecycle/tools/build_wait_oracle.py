"""Additional exact wait4/wrapper/continuation and rusage C oracle units."""
import re
from build_oracle import HERE,ROOT,pinned,function

def wait_constants():
    groups={
      'bsd/sys/proc_internal.h':['P_LIST_WAITING','P_LIST_DEADPARENT','P_LWAITED','P_LTRACED'],
      'bsd/sys/proc.h':['P_CONTINUED','SZOMB','SSTOP'],
      'bsd/sys/wait.h':['WNOHANG','WUNTRACED','WCONTINUED','WAIT_ANY','_WSTOPPED','W_STOPCODE'],
      'bsd/sys/signal.h':['SIGCHLD','SIGCONT'], 'bsd/sys/param.h':['PWAIT','PCATCH','PDROP'],
      'bsd/sys/errno.h':['EINVAL','ECHILD','ENOMEM']}
    text=''
    for path,names in groups.items():
      source=pinned(path);current=(ROOT/path).read_text()
      for name in names:
        pattern=r'^#define\s+'+name+r'(?:\s+|\().*$'
        d=re.search(pattern,source,re.M).group(0);assert d==re.search(pattern,current,re.M).group(0),(path,name)
        text+=d+'\n'
    value=re.search(r'\bREAP_REPARENTED_TO_INIT\s*=\s*([^,]+),',pinned('bsd/kern/kern_exit.c')).group(1)
    return text+f'#define REAP_REPARENTED_TO_INIT {value}\n'

def resource_shims(out):
    source=pinned('bsd/sys/resource.h');result=''
    assert source==(ROOT/'bsd/sys/resource.h').read_text(), 'rusage ABI changed; re-review required'
    for name in ['rusage','user64_rusage','user32_rusage']:
      match=re.search(r'struct\s+'+name+r'\s*{.*?\n};',source,re.S);assert match,name
      result+=match.group(0)+'\n'
    (out/'resource_shims.h').write_text(result)

def wait_bodies(source):
    return '\n'.join(function(source,n) for n in ['munge_user64_rusage','munge_user32_rusage','wait1continue','wait4','wait4_nocancel'])

def generate_wait(out):
    resource_shims(out);paths=[]
    original=pinned('bsd/kern/kern_exit.c');current=(ROOT/'bsd/kern/kern_exit.c').read_text()
    for mac in [0,1]:
      for variant,gate,source in [('reference',0,original),('integrated',1,current),('disabled',0,current)]:
        prefix=f'wait_{variant}{mac}_'
        text=f'#define PREFIX {prefix}\n#define CONFIG_MACF {mac}\n#define XNU_RUST_WAIT4 {gate}\n'+wait_constants()
        text+='\n'+(HERE/'tests/wait_common.h').read_text()
        if gate:text+='\n#include "wait4_lifecycle_rust.h"\n'
        text+='\n'+wait_bodies(source)+'\n'+(HERE/'tests/wait_runtime.h').read_text()
        file=out/(prefix+'oracle.c');file.write_text(text);paths.append(file)
    return paths
