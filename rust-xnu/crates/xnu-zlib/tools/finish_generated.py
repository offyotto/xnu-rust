#!/usr/bin/env python3
"""Apply deterministic integration edits after C2Rust 0.21/LLVM 21 translation.

This does not change any original C source or enable a native kernel component.
"""
import pathlib,re,json,hashlib
HERE=pathlib.Path(__file__).resolve().parent.parent
S=HERE/'src'
files=sorted(p for p in S.glob('*.rs') if p.stem not in ('lib','tests'))
# The script is intended for fresh translator output, not already-edited files.
export=re.compile(r'#\[no_mangle\]\s*(?:pub unsafe extern "C" fn|pub static(?: mut)?)\s+(\w+)')
names=sorted({m.group(1) for p in files for m in export.finditer(p.read_text())})
if not names:raise SystemExit('Expected fresh C2Rust output with exported definitions')
for p in files:
 s=p.read_text()
 if 'compile_error!' in s or 'unimplemented!' in s:raise SystemExit('Incomplete translation '+str(p))
 def rename(m):return m.group(0).replace('#[no_mangle]',f'#[export_name = "xnu_rust_zlib_{m.group(1)}"]')
 s=export.sub(rename,s)
 for name in names+['panic']:
  s=re.sub(r'(?m)^(    (?:fn|static(?: mut)?) '+re.escape(name)+r'\b)',f'    #[link_name = "xnu_rust_zlib_{name}"]\n\\1',s)
 opaque=re.findall(r'(?m)^    pub type (\w+);\n',s)
 s=re.sub(r'(?m)^    pub type \w+;\n','',s)
 if opaque:
  s='\n'.join('#[repr(C)]\npub struct '+n+' { _private: [u8; 0] }' for n in opaque)+'\n'+s
 if 'extern \"C\" fn(' in s:
  s='\n#[cfg(all(target_arch = \"aarch64\", target_vendor = \"apple\"))]\ncompile_error!(\"Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads\");\n'+s
 s='// Generated from libkern/zlib/'+p.stem+'.c; see README.md and LICENSE.sources.\n'+s
 if '#[no_mangle]' in s:raise SystemExit('Unnamespaced export in '+str(p))
 p.write_text(s)
(HERE/'exports.json').write_text(json.dumps(names,indent=2)+'\n')
root=HERE.parents[2]
inputs=sorted(list((root/'libkern/zlib').glob('*.c'))+list((root/'libkern/zlib').glob('*.h'))+[root/'libkern/libkern/zlib.h',root/'libkern/libkern/zconf.h'])
(HERE/'source-manifest.json').write_text(json.dumps([{'path':str(p.relative_to(root)),'sha256':hashlib.sha256(p.read_bytes()).hexdigest(),'physical_lines':p.read_bytes().count(b'\n')} for p in inputs],indent=2)+'\n')
print('Namespaced',len(names),'exports; recorded',len(inputs),'source inputs')
