#!/usr/bin/env python3
"""Audit every pinned IOKit/C++ path and preserve original gate-off source."""
import csv
from pathlib import Path
import subprocess
HERE=Path(__file__).resolve().parent.parent
ROOT=HERE.parents[2]
PIN='f6217f891ac0bb64f3d375211650a4c1ff8ca1ea'
paths=subprocess.check_output(['git','-C',str(ROOT),'ls-tree','-r','--name-only',PIN,'iokit','libkern/c++','libkern/libkern/c++'],text=True).splitlines()
with (HERE/'domain-ledger.tsv').open() as f:
    rows=list(csv.DictReader(f,delimiter='\t'))
assert len(rows)==len(paths)==len({r['upstream_path'] for r in rows})
assert set(paths)=={r['upstream_path'] for r in rows}
assert all(r['original_active']=='yes' and r['verified_kernel_replacement']=='no' for r in rows)
for path in ['iokit/Kernel/IODMACommand.cpp','iokit/Kernel/IOMultiMemoryDescriptor.cpp','iokit/Kernel/IOSubMemoryDescriptor.cpp']:
    old=subprocess.check_output(['git','-C',str(ROOT),'show',f'{PIN}:{path}'],text=True)
    new=(ROOT/path).read_text()
    out=[]; depth=0; fallback=False
    for line in new.splitlines():
        if line == '#include "../../rust-xnu/crates/xnu-iokit-memory/include/xnu_iokit_memory.h"': continue
        if line in ['/* BEGIN XNU_RUST_IOKIT_MULTI_ADAPTERS */','/* END XNU_RUST_IOKIT_MULTI_ADAPTERS */']: continue
        if line=='#if XNU_RUST_IOKIT_MEMORY':
            assert depth==0
            depth=1; fallback=False; continue
        if depth and line.startswith('#if'): depth+=1
        if depth and line.startswith('#endif'):
            depth-=1
            if depth==0: fallback=False; continue
        if depth==1 and line=='#else': fallback=True; continue
        if not depth or fallback: out.append(line)
    assert depth==0
    assert ''.join(old.split())==''.join('\n'.join(out).split()),f'Changed default native source: {path}'
print(f'{len(rows)} pinned domain paths enumerated; original default bodies unchanged; zero verified kernel replacements')
