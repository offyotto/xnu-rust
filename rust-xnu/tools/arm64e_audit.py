"""Fail-closed source and emitted-object checks for the arm64e diagnostic."""
from __future__ import annotations

from collections import Counter
import hashlib
from pathlib import Path
import re
import subprocess

from ptrauth_guard import mask_comments

FLOAT_RUST = re.compile(r'\b(?:f(?:16|32|64|128)|c_float|c_double)\b')
FLOAT_C = re.compile(r'\b(?:float|double|_Float(?:16|32|64|128)|__fp16|__bf16)\b')
FORBIDDEN_OPERAND = re.compile(
    r'\b(?:[vqdshbzp][0-9]+|za[0-9]*[hv]?|zt[0-9]+|ffr|fpcr|fpsr|fpmr|x18|w18)\b', re.I)
RED_ZONE = re.compile(r'\[sp,\s*#-(?:0x)?[0-9a-f]+\](?!\s*!)', re.I)
LR_OPERAND = re.compile(r'\b(?:[xw]30|lr)\b', re.I)
OBJECT = re.compile(r'^(.+):\s+file format (.+)$')
SECTION = re.compile(r'^Disassembly of section ([^,]+),([^:]+):$')
SYMBOL = re.compile(r'^\s*([0-9a-f]+) <(.+)>:$')
INSTRUCTION = re.compile(r'^\s*([0-9a-f]+):\s+(\S+)(?:\s+(.*))?$')
FORBIDDEN_SECTIONS = {'__eh_frame', '__compact_unwind', '__unwind_info', '__gcc_except_tab',
                      '__mod_init_func', '__mod_term_func'}


def float_hits(path, text, pattern=FLOAT_RUST):
    code = mask_comments(text)
    return [f"{path}:{code.count(chr(10), 0, m.start()) + 1}: {m[0]}" for m in pattern.finditer(code)]


def check_ffi_sources(root, selected, generated):
    # A deliberately stronger rule than searching for `extern` definitions:
    # forbid float types throughout kernel Rust sources (including inactive
    # cfgs, aliases, record fields and macro bodies), and in bridge headers.
    # It is not a full expanded AST proof for generated/foreign code or sysroot.
    rust = set((root / 'rust-xnu/crates').glob('*/src/**/*.rs')) | set(generated)
    c_headers = {root / p for c in selected for p in c['sources'] + c.get('interfaces', [])
                 if Path(p).suffix in ('.h', '.hpp')}
    violations = []
    for paths, pattern in ((rust, FLOAT_RUST), (c_headers, FLOAT_C)):
        for path in sorted(paths):
            shown = path.relative_to(root) if path.is_relative_to(root) else path
            violations.extend(float_hits(shown, path.read_text(), pattern))
    if violations:
        raise ValueError('Floating-point kernel FFI/source types forbidden:\n  ' + '\n  '.join(violations))
    return {'rust_sources_checked': len(rust), 'native_bridge_headers_checked': len(c_headers),
            'source_type_violations': 0}


def header_sections(headers):
    """Check headers and count every executable section's bytes by object."""
    members, defects = {}, []
    for header in re.split(r'^File: ', headers, flags=re.M)[1:]:
        label = header.splitlines()[0]
        if label in members:
            defects.append(f"{label}: duplicate archive member name")
        members[label] = {}
        if not all(x in header for x in ('Format: Mach-O arm64\n', 'Arch: aarch64\n', 'AddressSize: 64bit\n',
                                        'CpuSubType: CPU_SUBTYPE_ARM64E (', 'FileType: Relocatable (')):
            defects.append(f"{label}: not a relocatable Mach-O arm64e member")
        for section in re.findall(r'^  Section \{\n(.*?)^  \}', header, flags=re.M | re.S):
            desc = dict(re.findall(r'^    (Name|Segment|Size): (\S+)', section, re.M))
            name = desc.get('Name', '')
            if name in FORBIDDEN_SECTIONS or name.startswith('__thread') or 'ThreadLocal' in section:
                defects.append(f"{label}: forbidden unwind/TLS/init section {name}")
            if 'PureInstructions (' in section or 'SomeInstructions (' in section:
                key = (desc['Segment'], name)
                if key in members[label]:
                    defects.append(f"{label}: repeated executable section {key}")
                members[label][key] = int(desc['Size'], 16)
    if not members:
        defects.append('no readable object/member headers')
    return members, defects


def audit_listings(headers, disassembly):
    members, defects = header_sections(headers)
    instruction_counts, seen = Counter(), set()
    counts = Counter()
    issues = []
    obj = section = symbol = None
    body = []
    previous_address = None

    def finish_symbol():
        if not body:
            return
        counts['nonempty_symbol_blocks'] += 1
        spills = [i for i, (_, opcode, args) in enumerate(body)
                  if (opcode.startswith('st') and LR_OPERAND.search(args.split('[', 1)[0]))
                  or (opcode == 'mov' and not LR_OPERAND.search(args.split(',', 1)[0])
                      and LR_OPERAND.search(args.partition(',')[2]))]
        if not spills:
            return
        counts['lr_saving_symbol_blocks'] += 1
        opcodes = [op for _, op, _ in body]
        sign = 'pacibsp' in opcodes[:spills[0]]
        retab = 'retab' in opcodes
        other_ret = any(op in ('ret', 'retaa') for op in opcodes)
        separate_ret = any(a == 'autibsp' and b == 'ret' for a, b in zip(opcodes, opcodes[1:]))
        counts['lr_blocks_without_prior_pacibsp'] += not sign
        counts['lr_blocks_without_retab'] += not retab
        counts['lr_blocks_with_non_retab_return'] += other_ret
        counts['lr_blocks_with_autibsp_ret_pair'] += separate_ret
        if not sign or not retab or other_ret:
            issues.append({'object': obj, 'section': section, 'symbol': symbol,
                           'lr_save_address': body[spills[0]][0], 'prior_pacibsp': sign, 'has_retab': retab,
                           'has_non_retab_return': other_ret, 'has_autibsp_ret_pair': separate_ret})
        body.clear()

    for line in disassembly.splitlines():
        if m := OBJECT.match(line):
            finish_symbol()
            body.clear()
            obj, section, symbol = m[1], None, None
            previous_address = None
            seen.add(obj)
            if m[2] != 'mach-o arm64':
                defects.append(f"{obj}: disassembly format is not Mach-O arm64")
        elif m := SECTION.match(line):
            finish_symbol()
            body.clear()
            section, symbol = m.groups(), None
            previous_address = None
        elif m := SYMBOL.match(line):
            finish_symbol()
            body.clear()
            symbol = m[2]
        elif m := INSTRUCTION.match(line):
            address, opcode, operand = m[1], m[2], (m[3] or '')
            if obj is None or section is None or symbol is None:
                defects.append(f"unclassified instruction: {line.strip()}")
                continue
            address_number = int(address, 16)
            if previous_address is not None and address_number != previous_address + 4:
                defects.append(f"{obj}:{section}: gap/duplicate in instruction addresses at {address}")
            previous_address = address_number
            # Ignore symbolic annotations/comments, not operands. Vector/scalar
            # FP, SVE/SME registers, architectural FP state and x18 are banned.
            operands = operand.split(';', 1)[0].split('<', 1)[0].strip()
            if FORBIDDEN_OPERAND.search(operands) or opcode in ('smstart', 'smstop'):
                counts['forbidden_register_instructions'] += 1
                defects.append(f"{obj}:{symbol}+{address}: prohibited FP/SIMD or x18 operand: {opcode} {operands}")
            if opcode.startswith(('<', '.')) or opcode == 'undefined':
                defects.append(f"{obj}:{symbol}+{address}: undecoded instruction: {opcode} {operands}")
            if RED_ZONE.search(operands):
                defects.append(f"{obj}:{symbol}+{address}: access below sp without frame allocation: {opcode} {operands}")
            counts['instructions'] += 1
            counts['pacibsp_instructions'] += (opcode == 'pacibsp')
            counts['retab_instructions'] += (opcode == 'retab')
            instruction_counts[(obj, section)] += 4  # AArch64 instruction width.
            body.append((address, opcode, operands))
    finish_symbol()
    if set(members) != seen:
        defects.append('object/member coverage differs between readobj and objdump')
    expected = {(member, section): size for member, sections in members.items() for section, size in sections.items() if size}
    if instruction_counts != expected:
        defects.append(f"decoded executable-byte coverage mismatch: {dict(instruction_counts)} != {expected}")
    if not counts['instructions']:
        defects.append('no decoded machine code; refusing a vacuous pass')
    return {'object_members': len(members), 'executable_sections': len(expected),
            'counts': dict(counts), 'machine_code_defects': defects, 'strict_lr_violations': issues,
            'strict_policy_pass': not defects and not issues,
            'scope': 'literal B-key PACIBSP/RETAB check in disassembled symbol blocks, not CFG or PAC ABI proof'}


def audit_path(path, out):
    out.mkdir(parents=True, exist_ok=True)
    header_command = ['llvm-readobj', '--file-headers', '--sections', str(path)]
    # Match the producing CPU when *decoding* LSE and other instructions. This
    # does not turn SIMD/FP on in the target build or permit it in the audit.
    disasm_command = ['llvm-objdump', '--disassemble', '--disassemble-zeroes', '--no-show-raw-insn',
                      '--mcpu=apple-m1', '--mattr=+pauth', str(path)]
    print('+ ' + ' '.join(header_command), flush=True)
    headers = subprocess.check_output(header_command, text=True)
    print('+ ' + ' '.join(disasm_command), flush=True)
    disassembly = subprocess.check_output(disasm_command, text=True)
    (out / f'{path.name}.headers').write_text(headers)
    (out / f'{path.name}.disassembly').write_text(disassembly)
    report = audit_listings(headers, disassembly)
    report.update(artifact=str(path), sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                  header_command=header_command, disassembly_command=disasm_command,
                  disassembly_sha256=hashlib.sha256(disassembly.encode()).hexdigest())
    counts = report['counts']
    print(f"DISASSEMBLY {path.name}: {counts.get('instructions', 0)} instructions; "
          f"{counts.get('lr_saving_symbol_blocks', 0)} LR-saving symbol blocks; "
          f"{counts.get('forbidden_register_instructions', 0)} FP/SIMD/x18 hits; "
          f"{len(report['strict_lr_violations'])} strict LR policy violations; "
          f"{len(report['machine_code_defects'])} other defects", flush=True)
    return report
