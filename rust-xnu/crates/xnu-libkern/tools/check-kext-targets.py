#!/usr/bin/env python3
"""Verify actual OSKextVersion C entries and Rust/private ABI on explicit targets.
Only the bare targets receive reachable-object audits; Apple is codegen evidence,
not an approved kernel ABI, Apple SDK/KDK native link, protected target or boot.
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

p=argparse.ArgumentParser(description=__doc__)
p.add_argument('--out',type=Path,default=Path('/tmp/xnu30-kext-codegen'))
p.add_argument('--target',action='append')
a=p.parse_args()
here=Path(__file__).resolve().parents[1]
root=here.parents[2]
sys.path.insert(0,str(root/'rust-xnu/tools'))
import aggregate
out=a.out.resolve(); out.mkdir(parents=True,exist_ok=True)
selected=[{'crate':'xnu-libkern','features':['kext-version-ffi']}]
aggregate.generate_project(selected,out/'project',False)
def run(args,**kwargs):
    print('+',' '.join(map(str,args)),flush=True)
    return subprocess.run(list(map(str,args)),check=True,**kwargs)
def strip_includes(text):
    return '\n'.join(line for line in text.splitlines() if not line.lstrip().startswith('#include'))
def pinned(path):
    return subprocess.check_output(['git','show','f6217f891ac0bb64f3d375211650a4c1ff8ca1ea:'+path],cwd=root,text=True)
types=pinned('libkern/libkern/OSTypes.h')
begin=types.index('#if defined(__LP64__)\n/*')
end=types.index('#endif  /* !__LP64__ */',begin)+len('#endif  /* !__LP64__ */')
public_types=types[begin:end]+'\n'
public_types+='\n'.join(line for line in pinned('libkern/libkern/OSKextLibPrivate.h').splitlines() if line.startswith('typedef int64_t OSKextVersion;') or line.startswith('#define kOSKextVersionMaxLength '))
prelude=(here/'tests/kext-version/target_prelude.h').read_text()+'\n'+public_types+'\n'
body=strip_includes((root/'libkern/OSKextVersion.c').read_text())
c=out/'actual-OSKextVersion.c'
c.write_text('#define KERNEL 1\n#define XNU_RUST_KEXT_VERSION 1\n'+prelude+'\n#include "OSKextVersion_rust.h"\n'+body)
abi=out/'private-and-native-abi.c'
abi.write_text(prelude+'''\n#include "OSKextVersion_rust.h"
#ifdef __cplusplus
#define CHECK static_assert
#define ALIGN alignof
extern "C" {
#else
#define CHECK _Static_assert
#define ALIGN _Alignof
#endif
OSKextVersion OSKextParseVersionString(const char *);
Boolean OSKextVersionGetString(OSKextVersion, char *, uint32_t);
CHECK(sizeof(OSKextVersion)==8,"public version width");
CHECK(ALIGN(OSKextVersion)==8,"public version alignment");
CHECK(sizeof(Boolean)==1,"public Boolean width");
CHECK(ALIGN(Boolean)==1,"public Boolean alignment");
CHECK(kOSKextVersionMaxLength==20,"public max length");
static int64_t (*const private_parse)(const char *) = xnu_kext_parse_version;
static uint8_t (*const private_format)(int64_t,char *,uint32_t) = xnu_kext_format_version;
static OSKextVersion (*const native_parse)(const char *) = OSKextParseVersionString;
static Boolean (*const native_format)(OSKextVersion,char *,uint32_t) = OSKextVersionGetString;
int64_t kext_abi_parse(const char *text) {
    return native_parse(text) + private_parse(text);
}
uint32_t kext_abi_format(OSKextVersion version, char *output, uint32_t length) {
    return (uint32_t)native_format(version,output,length) + (uint32_t)private_format(version,output,length);
}
#ifdef __cplusplus
}
#endif
''')
exports=['xnu_kext_parse_version','xnu_kext_format_version']
entries=['OSKextParseVersionString','OSKextVersionGetString']
probes=['kext_abi_parse','kext_abi_format']
reports={}
for target in a.target or ['x86_64-unknown-none','aarch64-unknown-none-softfloat','x86_64-apple-darwin','aarch64-apple-darwin']:
    flags=['-C','panic=abort','-C','no-redzone=yes','-C','force-frame-pointers=yes','-C','codegen-units=1','-C','force-unwind-tables=no','-C','no-vectorize-loops','-C','no-vectorize-slp','-C','relocation-model=static']
    if target.startswith('aarch64'): flags+=['-Zfixed-x18']
    env=os.environ.copy(); env.pop('RUSTFLAGS',None)
    env.update(RUSTC_BOOTSTRAP='1',CARGO_ENCODED_RUSTFLAGS='\x1f'.join(flags),CARGO_TARGET_DIR=str(out/'cargo'),CARGO_INCREMENTAL='0')
    run(['cargo','build','--manifest-path',out/'project/Cargo.toml','--release','--target',target,'-Zbuild-std=core,compiler_builtins','--offline'],env=env)
    archive=out/'cargo'/target/'release/libxnu_kernel_aggregate.a'
    triple={'x86_64-unknown-none':'x86_64-none-elf','aarch64-unknown-none-softfloat':'aarch64-none-elf'}.get(target,target)
    cflags=['--target='+triple,'-ffreestanding','-fno-builtin','-fno-stack-protector','-fno-unwind-tables','-fno-asynchronous-unwind-tables','-ffunction-sections','-fdata-sections','-O2','-Wall','-Wextra','-Werror','-mno-red-zone','-fno-omit-frame-pointer','-I',root/'libkern']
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
        run(['ld.lld','-r','--gc-sections',*[f'--undefined={name}' for name in entries+probes],obj,out/(target+'-abi-c.o'),archive,'-o',linked])
        reports[target]=aggregate.audit_object(linked,entries+exports+probes,{'panic','memcpy','memset','memmove','memcmp','bcmp'},target)
    else:
        names=subprocess.check_output(['llvm-nm','--defined-only',str(archive)],text=True)
        assert all(name in names for name in exports)
        reports[target]={'status':'Mach-O codegen/public+private C/C++ ABI only; no kernel ABI/link approval'}
# Candidate-specific guards; baseline native gate-off variants must remain compilable.
rejections=[]
for triple,define in [('arm64e-apple-macos11',None),('armv7-none-eabi',None),('aarch64-none-elf','XNU_RUST_PROTECTED_ABI=1'),('aarch64-none-elf','CONFIG_SPTM=1'),('aarch64-none-elf','XNU_MONITOR=1')]:
    command=['clang','--target='+triple,'-ffreestanding','-I',str(root/'libkern'),'-c',str(c),'-o',str(out/'rejected.o')]
    if define:command+=['-D'+define]
    result=subprocess.run(command,capture_output=True,text=True)
    assert result.returncode!=0 and 'Rust kext version' in result.stderr,(command,result.stderr)
    fallback=out/'fallback-OSKextVersion.c'
    fallback.write_text('#define KERNEL 1\n#define XNU_RUST_KEXT_VERSION 0\n'+prelude+'\n'+body)
    command[command.index(str(c))]=str(fallback)
    run(command)
    rejections.append([triple,define])
# Nonkernel CF wrapper is retained with an explicit external CF declaration,
# not recreated. Gate=1 fails; gate=0 remains compilable without a real SDK.
user_prelude=prelude+'\ntypedef const void *CFStringRef;\n#define kCFStringEncodingASCII 0\nextern int CFStringGetCString(CFStringRef,char *,long,unsigned);\n'
for gate in [0,1]:
    user=out/('user-mode-'+str(gate)+'.c')
    user.write_text(f'#define XNU_RUST_KEXT_VERSION {gate}\n'+user_prelude+'\n'+body)
    result=subprocess.run(['clang','--target=x86_64-none-elf','-std=c11','-ffreestanding','-Wall','-Wextra','-Werror','-c',str(user),'-o',str(out/'user.o')],capture_output=True,text=True)
    if gate==0:assert result.returncode==0,result.stderr
    else:assert result.returncode!=0 and 'kernel-only' in result.stderr,result.stderr
reports['fail_closed_variants']=rejections+[['nonkernel','XNU_RUST_KEXT_VERSION=1']]
paths=[root/'libkern/OSKextVersion.c',root/'libkern/OSKextVersion_rust.h',here/'src/version.rs',here/'src/kext_version_ffi.rs',here/'build.rs',here/'build_kext.rs',root/'rust-xnu/kernel/runtime.rs',root/'rust-xnu/tools/aggregate.py',Path(__file__).resolve()]
reports['inputs']={str(path.relative_to(root)):hashlib.sha256(path.read_bytes()).hexdigest() for path in paths}
reports['toolchain']={tool:subprocess.check_output([tool,'--version'],text=True).splitlines()[0] for tool in ['rustc','cargo','clang','llvm-nm','ld.lld']}
(out/'verification.json').write_text(json.dumps(reports,indent=2)+'\n')
print(json.dumps(reports,indent=2))
