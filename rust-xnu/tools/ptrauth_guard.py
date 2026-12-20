#!/usr/bin/env python3
"""Conservative PAC boundary census/tripwire, NOT a native AST/alias proof.

All Apple AArch64 callback-bearing modules are compile-time rejected separately.
That hard gate must remain until native AST, ABI and C-shim validation exists;
this textual check cannot prove safety of arbitrary casts or generated code.
"""
from __future__ import annotations

import argparse
import hashlib
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
GUARD_MESSAGE = "Apple AArch64 native callback storage is unverified; use C-owned call shims, not Rust function-pointer loads"
GUARD = '\n#[cfg(all(target_arch = "aarch64", target_vendor = "apple"))]\ncompile_error!("' + GUARD_MESSAGE + '");\n'
CALLBACK = re.compile(r'\b(?:(unsafe)\s+)?extern(?:\s+"[^"\n]+")?\s+fn\s*\(')
QUALIFIER = re.compile(r'\b(?:(?:XNU|OS)_PTRAUTH_SIGNED(?:_FUNCTION)?_PTR(?:_AUTH_NULL)?|__ptrauth\w*|__mach_port_array_auth|__ipc_desc_sign|StorageSignedFunctionPointer|BlockInvokeFunction|BlockCopyFunction|BlockDisposeFunction|BlockByrefKeepFunction|BlockByrefDestroyFunction)\b')
NATIVE_DIRS = ("osfmk", "bsd", "libkern", "libsa", "libkdd", "libsyscall", "iokit", "pexpert", "san", "security", "EXTERNAL_HEADERS")


def mask_comments(text):
    """Preserve source offsets; tolerate nested Rust comments and string literals."""
    out = list(text)
    i = 0
    while i < len(text):
        if text.startswith('//', i):
            end = text.find('\n', i)
            end = len(text) if end < 0 else end
        elif text.startswith('/*', i):
            start, depth = i, 1
            i += 2
            while i < len(text) and depth:
                if text.startswith('/*', i):
                    depth += 1
                    i += 2
                elif text.startswith('*/', i):
                    depth -= 1
                    i += 2
                else:
                    i += 1
            end, i = i, start
        elif text[i] == '"':
            i += 1
            while i < len(text):
                if text[i] == '\\':
                    i += 2
                elif text[i] == '"':
                    i += 1
                    break
                else:
                    i += 1
            continue
        else:
            i += 1
            continue
        for pos in range(i, end):
            if out[pos] != '\n':
                out[pos] = ' '
        i = end
    return ''.join(out)


def closing_brace(text, opening):
    depth = 0
    for i in range(opening, len(text)):
        if text[i] == '{':
            depth += 1
        elif text[i] == '}':
            depth -= 1
            if not depth:
                return i
    raise ValueError("unclosed source scope; cannot certify inventory")


def structs(text):
    return [(m.group(1), m.end() - 1, closing_brace(text, m.end() - 1))
            for m in re.finditer(r'\bstruct\s+(\w+)(?:\s*<[^;{}]+>)?\s*\{', text)]


def rust_callbacks(source, path):
    text = mask_comments(source)
    scopes = structs(text)
    rows = []
    for match in CALLBACK.finditer(text):
        # A quoted example is not a declaration. The actual inventory has no
        # callback-producing macros; macro expansion remains an explicit blocker.
        prefix_start = max(text.rfind(';', 0, match.start()), text.rfind('{', 0, match.start()),
                           text.rfind('}', 0, match.start()), text.rfind(',', 0, match.start())) + 1
        prefix = text[prefix_start:match.start()]
        alias = re.search(r'\btype\s+(\w+)\s*=\s*(?:Option\s*<\s*)?(?:unsafe\s*)?$', prefix)
        field = re.search(r'\b(\w+)\s*:\s*(?:Option\s*<\s*)?(?:unsafe\s*)?$', prefix)
        cast = re.search(r'\bas\s*(?:unsafe\s*)?$', prefix)
        if not (alias or field or cast):
            raise ValueError(f"{path}: unclassified function-pointer spelling at line {text.count(chr(10), 0, match.start()) + 1}")
        owner = next((name for name, start, end in scopes if start < match.start() < end), None)
        name = alias.group(1) if alias else field.group(1) if field else '<explicit cast>'
        rows.append({"path": str(path), "line": text.count('\n', 0, match.start()) + 1,
                     "owner": owner or "<type alias>", "name": name,
                     "kind": "function-pointer-type" if alias else "signed-function-pointer-field" if field else "function-pointer-cast",
                     "state": "blocked-needs-C-call-shim", "guarded": GUARD.strip() in source})
    # Include stored copies of aliases, not only their original type definition.
    aliases = [r['name'] for r in rows if r['kind'] == 'function-pointer-type']
    for owner, start, end in scopes:
        for alias in aliases:
            for match in re.finditer(r'\b(\w+)\s*:\s*' + re.escape(alias) + r'\b', text[start:end]):
                rows.append({"path": str(path), "line": text.count('\n', 0, start + match.start()) + 1,
                             "owner": owner, "name": match.group(1), "kind": "stored-function-pointer-alias",
                             "type": alias, "state": "blocked-needs-C-call-shim", "guarded": GUARD.strip() in source})
    return rows


def native_census(root):
    """Retain all qualifier-bearing source lines, including macro definitions.

    A qualifier can be hidden behind another macro/typedef, so this is a source
    census rather than a claim that preprocessing or C++ layout was performed.
    """
    rows = []
    for directory in NATIVE_DIRS:
        for path in sorted((root / directory).rglob('*')):
            if not path.is_file() or path.suffix not in ('.h', '.c', '.cc', '.cpp', '.hpp', '.inc'):
                continue
            raw = path.read_text(errors='replace')
            if not QUALIFIER.search(raw):
                continue
            source = mask_comments(raw)
            for number, line in enumerate(source.splitlines(), 1):
                if QUALIFIER.search(line):
                    rows.append({"path": str(path.relative_to(root)), "line": number, "declaration": line.strip()})
    return rows


def protected_field_identifiers(census):
    names = set()
    for row in census:
        # Explicitly qualified native fields with their native prefix. Generic
        # names ('data', 'port', etc.) cannot be type-resolved textually.
        for match in re.finditer(r'\)\s*(?:volatile\s+)?([a-z]+_[a-zA-Z0-9_]+)\s*(?:[;\[])', row['declaration']):
            names.add(match.group(1))
    return names


def direct_native_tokens(source, path, names):
    text = mask_comments(source)
    rows = []
    for name in sorted(names):
        for match in re.finditer(r'\b' + re.escape(name) + r'\b', text):
            rows.append({"path": str(path), "line": text.count('\n', 0, match.start()) + 1,
                         "name": name, "kind": "native-protected-identifier",
                         "state": "blocked-review-required"})
    return rows


def inventory(root=ROOT):
    callbacks, tokens, hashes = [], [], {}
    census = native_census(root)
    names = protected_field_identifiers(census)
    for path in sorted((root / 'rust-xnu/crates').glob('*/src/**/*.rs')):
        relative = path.relative_to(root)
        source = path.read_text()
        callbacks += rust_callbacks(source, relative)
        tokens += direct_native_tokens(source, relative, names)
        hashes[str(relative)] = hashlib.sha256(source.encode()).hexdigest()
    return {"schema": 1, "scope": "all crate src files, including inactive feature modules; not an expanded/native AST",
            "native_abi_verified": False, "callbacks": callbacks, "native_protected_tokens": tokens,
            "native_qualifier_census": census, "rust_source_sha256": hashes,
            "limitations": ["No generated/preprocessed C/C++ AST or transitive call-graph proof",
                            "Text tripwire does not resolve aliases, casts, macros or byte offsets",
                            "Apple AArch64 compile-time rejection is the fail-closed enforcement, not this scanner"]}


def require_c_shims(report):
    violations = report['callbacks'] + report['native_protected_tokens']
    if violations:
        raise ValueError(f"{len(violations)} direct/unresolved PAC boundary declarations; C-owned call/access shims required")
    raise ValueError("Native arm64e AST/ABI certification absent; empty textual scan is not approval")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('mode', choices=('inventory', 'check'))
    parser.add_argument('--out', type=Path)
    args = parser.parse_args()
    report = inventory()
    if args.out:
        args.out.parent.mkdir(parents=True, exist_ok=True)
        args.out.write_text(json.dumps(report, indent=2) + '\n')
    print(f"C callback declarations/stored aliases: {len(report['callbacks'])}")
    print(f"Native protected identifier hits: {len(report['native_protected_tokens'])}")
    print(f"Qualifier-bearing native source lines: {len(report['native_qualifier_census'])}")
    if args.mode == 'check':
        for row in report['callbacks'] + report['native_protected_tokens']:
            print(f"{row['path']}:{row['line']}: {row.get('owner', '<native>')}.{row['name']}: {row['state']}")
        require_c_shims(report)


if __name__ == '__main__':
    try:
        main()
    except ValueError as error:
        sys.stdout.flush()
        print('ptrauth-guard: ' + str(error), file=sys.stderr)
        sys.exit(1)
