#!/usr/bin/env python3
"""Check that the worker30 support inventory keeps every pinned domain path open."""
from pathlib import Path
import csv
import subprocess
here=Path(__file__).resolve().parents[1]
root=here.parents[2]
commit='f6217f891ac0bb64f3d375211650a4c1ff8ca1ea'
common=['osfmk/kern/'+name for name in ['kalloc.c','kalloc.h','zalloc.c','zalloc.h','zalloc_internal.h','queue.h','bits.h','mpsc_queue.c','mpsc_queue.h']]
expected=set(subprocess.check_output(['git','ls-tree','-r','--name-only',commit,'libkern/','libsa/','san/','bsd/libkern/',*common],cwd=root,text=True).splitlines())
rows=list(csv.DictReader((here/'domain-ledger.tsv').open(),delimiter='\t'))
actual={row['path'] for row in rows}
assert actual==expected and len(actual)==len(rows),(len(expected),len(actual),expected-actual,actual-expected)
assert all(row['verified_kernel_replacement']=='no' for row in rows)
assert all(row['native_state']=='original-active' for row in rows)
print(f'{len(rows)} pinned support paths retained, no verified kernel replacement claimed')
