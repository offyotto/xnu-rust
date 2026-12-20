#!/usr/bin/env python3
"""Known semantic-preserving corrections after namespacing and raw_addresses."""
import pathlib
p=pathlib.Path(__file__).resolve().parent.parent/'src/deflate.rs';s=p.read_text()
needle='func != configuration_table[level as usize].func'
if needle in s:
 s=s.replace(needle, '(((*s).level == 0) as u8 + ((*s).level <= 3) as u8)\n        != ((level == 0) as u8 + (level <= 3) as u8)')
 s=s.replace('    let mut func: compress_func = None;\n','').replace('    func = configuration_table[(*s).level as usize].func;\n','')
 # In this recorded configuration, table entries 0 / 1..3 / 4..9 select
 # stored / fast / slow respectively. Compare algorithm identity, not Rust
 # function addresses, whose equality need not be stable across codegen units.
 s=s.replace('    if (((*s).level == 0)', '    // The pinned configuration_table maps levels 0, 1..3, 4..9 to three algorithms.\n    if (((*s).level == 0)')
 p.write_text(s)
