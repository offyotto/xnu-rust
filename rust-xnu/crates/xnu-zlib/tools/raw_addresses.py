#!/usr/bin/env python3
"""Avoid creating Rust references to generated C static storage."""
import pathlib,re
root=pathlib.Path(__file__).resolve().parent.parent/'src'
for p in root.glob('*.rs'):
 if p.stem in ('lib','tests'):continue
 s=p.read_text()
 for name,ty in re.findall(r'(?m)^\s*(?:pub )?static mut (\w+): ([^\n=]+) =',s):
  ty=ty.strip()
  if ty.startswith('[') and ty.endswith(']'):
   element=ty[1:-1].rsplit(';',1)[0].strip()
   s=re.sub(r'\b'+re.escape(name)+r'\s*\.as_mut_ptr\(\)',f'core::ptr::addr_of_mut!({name}).cast::<{element}>()',s)
   s=re.sub(r'\b'+re.escape(name)+r'\s*\.as_ptr\(\)',f'core::ptr::addr_of!({name}).cast::<{element}>()',s)
  s=re.sub(r'&mut\s+'+re.escape(name)+r'\b',f'&raw mut {name}',s)
 p.write_text(s)
