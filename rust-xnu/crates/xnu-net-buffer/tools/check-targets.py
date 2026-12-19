#!/usr/bin/env python3
"""Check exact changed C entry excerpts + native adapters, NOT full kernel TUs or SDK/boot."""
import argparse
import os
from pathlib import Path
import re
import subprocess

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--target', action='append')
parser.add_argument('--out', type=Path, default=Path('/tmp/xnu24-targets'))
args = parser.parse_args()
here = Path(__file__).resolve().parents[1]
root = here.parents[2]
out = args.out.resolve()
out.mkdir(parents=True, exist_ok=True)
def run(cmd, **kwargs):
    print('+', ' '.join(map(str, cmd)), flush=True)
    return subprocess.run(list(map(str, cmd)), check=True, **kwargs)
def symbols(path, defined=False):
    return {line.split()[-1] for line in subprocess.check_output(['llvm-nm', '--defined-only' if defined else '--undefined-only', str(path)],text=True).splitlines() if line.strip() and not line.endswith(':')}
host_env = os.environ.copy()
host_env['CARGO_TARGET_DIR'] = str(out/'host-harness')
run(['cargo', 'test', '--manifest-path', root/'rust-xnu/Cargo.toml', '-p', 'xnu-net-buffer', '--all-features', '--no-run'],env=host_env)
compiled = list((out/'host-harness/debug/build').glob('xnu-net-buffer-*/out/candidate_uipc_mbuf.c'))
assert len(compiled)==1, compiled
support=compiled[0].parent
units=[]
for name in ['uipc_mbuf','uipc_socket2']:
    source=(support/f'candidate_{name}.c').read_text()
    source=re.sub(r'^#define (?:m_\w+|sb\w+) candidate_\w+\n','',source,flags=re.M)
    for cf in [0,1]:
        for gate in [0,1]:
            text=source.replace('#define CONTENT_FILTER 1',f'#define CONTENT_FILTER {cf}').replace('#define CONTENT_FILTER 0',f'#define CONTENT_FILTER {cf}')
            text=re.sub(r'(#define CONFIG_XNU_RUST_\w+) 1',fr'\g<1> {gate}',text)
            path=out/f'{name}-cf{cf}-gate{gate}.c'
            path.write_text(text)
            units.append((name,cf,gate,path))
mbuf_exports=['m_copydata','m_cat','m_adj','m_length','m_chain_capacity','m_last','m_fixhdr','m_length2','m_getptr','m_append','m_pullup','m_copyup']
sock_exports=['sbreserve','sbspace','sballoc','sbfree','sbdroprecord']
for target in args.target or ['aarch64-unknown-none-softfloat','x86_64-unknown-none','aarch64-apple-darwin','x86_64-apple-darwin']:
    env=os.environ.copy()
    env.update(RUSTC_BOOTSTRAP='1',CARGO_TARGET_DIR=str(out/'cargo'))
    env.setdefault('CARGO_HOME','/tmp/xnu-04-cargo')
    flags='-C panic=abort -C no-redzone=yes -C force-frame-pointers=yes'
    if target.startswith('aarch64'): flags+=' -Z fixed-x18=yes'
    env['RUSTFLAGS']=flags
    run(['cargo','build','--manifest-path',here/'kernel/Cargo.toml','--release','--target',target,'-Z','build-std=core','--offline'],env=env)
    archive=out/'cargo'/target/'release/libxnu_net_buffer_kernel.a'
    defined=symbols(archive,True)
    prefix='_' if 'apple' in target else ''
    assert {prefix+'xnu_rs_'+name for name in mbuf_exports+sock_exports} <= defined
    triple={'aarch64-unknown-none-softfloat':'aarch64-none-elf','x86_64-unknown-none':'x86_64-none-elf'}.get(target,target)
    cflags=['-mgeneral-regs-only','-ffixed-x18'] if target.startswith('aarch64') else ['-mno-red-zone']
    if 'apple' in target: cflags+=['-mkernel']
    objs={}
    for name,cf,gate,path in units:
        obj=out/f'{target}-{name}-cf{cf}-gate{gate}.o'
        run(['clang','--target='+triple,'-ffreestanding','-fno-builtin','-fno-stack-protector','-fno-strict-aliasing','-std=c11','-O2','-Wall','-Wextra','-Werror',*cflags,'-I',here/'tests','-I',support,'-I',root/'bsd/kern','-c',path,'-o',obj])
        needed={prefix+'xnu_rs_'+n for n in (mbuf_exports if name=='uipc_mbuf' else sock_exports)}
        refs=symbols(obj)
        assert (needed <= refs) if gate else not (needed & refs)
        objs[(name,cf,gate)]=obj
    if 'apple' not in target:
        for cf in [0,1]:
            # Both candidate adapters link against the archive; required native
            # services remain external rather than being substituted here.
            link=out/f'{target}-cf{cf}-candidate.o'
            run(['ld.lld','-r',objs[('uipc_mbuf',cf,1)],objs[('uipc_socket2',cf,1)],archive,'-o',link])
            unresolved=symbols(link)
            allowed={'m_free','m_get','m_get_common','m_mclhasreference','m_freem','m_copy_pkthdr','max_protohdr','os_log_info','panic','bcopy','memcpy','memset','memmove','memcmp','bcmp','sb_max','sb_efficiency','cfil_sock_data_space','proto_memacct_add','proto_memacct_sub','inp_incr_sndbytes_total','inp_incr_sndbytes_unsent','inp_decr_sndbytes_total'}
            assert unresolved <= allowed,(target,unresolved-allowed)
            print('Relocatable candidate link unresolved native services:',sorted(unresolved))
    print(target,'codegen/ABI references passed; no SDK link or execution')
