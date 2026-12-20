#!/usr/bin/env python3
"""Regenerate the host-tested XNU zlib candidate using C2Rust 0.21 + LLVM 21.

Use --transpiler for an installed executable/wrapper. No tool is downloaded by
this script, and no original C source or native build gate is changed.
"""
import argparse,pathlib,subprocess,sys
ap=argparse.ArgumentParser();ap.add_argument('--transpiler',default='c2rust-transpile');ap.add_argument('--cc',default='clang');a=ap.parse_args()
here=pathlib.Path(__file__).resolve().parent.parent;root=here.parents[2]
resource=subprocess.check_output([a.cc,'-print-resource-dir'],text=True).strip()
flags=['-std=gnu11','-Wno-deprecated-non-prototype','-DKERNEL=1','-DXNU_KERNEL_PRIVATE=1','-D__abortlike=__attribute__((noreturn,cold,not_tail_called))','-D__printflike(a,b)=__attribute__((format(printf,a,b)))','-I'+str(root/'libkern'),'-idirafter',str(root/'bsd'),'-isystem',str(pathlib.Path(resource)/'include')]
files=sorted((root/'libkern/zlib').glob('*.c'))
# C2Rust may return success after a frontend diagnostic; reject it first here.
for p in files:subprocess.run([a.cc,'-fsyntax-only',*flags,str(p)],check=True)
subprocess.run([a.transpiler,'--emit-modules','--emit-no-std','--fail-on-error','--overwrite-existing','--translate-const-macros','none','--translate-fn-macros','none','--output-dir',str(here),*[str(p) for p in files],'--',*flags],check=True)
for script in ['finish_generated.py','raw_addresses.py','refine_generated.py']:
 subprocess.run([sys.executable,str(here/'tools'/script)],check=True)
subprocess.run(['cargo','fmt','--manifest-path',str(root/'rust-xnu/Cargo.toml'),'-p','xnu-zlib'],check=True)
