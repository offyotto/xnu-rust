#!/usr/bin/env python3
"""Check every tracked path in the declared network lane against the pinned tree."""
import argparse
from pathlib import Path
import subprocess
p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--write',action='store_true')
a=p.parse_args()
here=Path(__file__).resolve().parents[1]
root=here.parents[2]
pin='f6217f891ac0bb64f3d375211650a4c1ff8ca1ea'
all_paths=subprocess.check_output(['git','-C',str(root),'ls-tree','-r','--name-only',pin],text=True).splitlines()
net_prefixes=('bsd/net/','bsd/netinet/','bsd/netinet6/','bsd/netkey/','bsd/skywalk/')
kern_names=('uipc_','kpi_mbuf','kpi_socket','socket_','sys_socket','vsock_','mcache')
sys_names=('socket','sockio','mbuf','kpi_mbuf','kpi_socket','protosw','domain','sys_domain','vsock','mcache')
paths=[s for s in all_paths if s.startswith(net_prefixes) or
       (s.startswith('bsd/kern/') and Path(s).name.startswith(kern_names)) or
       (s.startswith('bsd/sys/') and Path(s).name.startswith(sys_names)) or s=='bsd/sys/_types/_socklen_t.h']
rows=['upstream_path\toriginal_active\trust_counterpart\tcandidate_production_callsite\tverified_kernel_replacement']
for s in paths:
    counterpart='not ported in this checkpoint'
    gate='none'
    if s=='bsd/kern/uipc_mbuf.c':
        counterpart='xnu-net-buffer/src/mbuf.rs: twelve chain entries only; rest original'
        gate='CONFIG_XNU_RUST_MBUF_CHAIN=1; native C bridge and other functions remain'
    elif s=='bsd/kern/uipc_socket2.c':
        counterpart='xnu-net-buffer/src/sockbuf.rs: sbreserve/sbspace/sballoc/sbfree/sbdroprecord only; rest original'
        gate='CONFIG_XNU_RUST_SOCKBUF=1; native filters/accounting/layout remain'
    rows.append(f'{s}\tyes; default native build unchanged\t{counterpart}\t{gate}\tno')
expected='\n'.join(rows)+'\n'
ledger=here/'domain-inventory.tsv'
if a.write: ledger.write_text(expected)
else: assert ledger.read_text()==expected,'network source ledger differs from pinned path inventory'
print(f'{len(paths)} tracked network-lane paths accounted for; no verified kernel replacements')
