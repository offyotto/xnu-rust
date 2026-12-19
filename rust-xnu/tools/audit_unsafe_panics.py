#!/usr/bin/env python3
"""Source-site inventory, excluding test items and test-only helper sources.

Not a Rust safety proof: this counts lexical unsafe blocks and the explicit
panic macros/methods in production source, across all non-test feature branches.
Implicit indexing/overflow panics and macro-expansion multiplicity are not
counted. Raw identifiers, nested comments, strings and cfg(test) bodies are
masked before matching. The JSON ledger retains every counted source site.
"""
import argparse
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[1]
TOKEN = re.compile(r'//[^\n]*|/\*|(?:br|cr|r)(\#*)"|(?:b|c)?"|(?:b)?\'(?:\\(?:.|\n)|[^\'\\\n])\'', re.M)
SITE = re.compile(r'\bunsafe\s*\{|\b(?:assert(?:_eq|_ne)?|debug_assert(?:_eq|_ne)?|panic|unreachable|todo|unimplemented)!|\.\s*(?:unwrap|expect)\s*\(')

def blank(text):
    return ''.join('\n' if c == '\n' else ' ' for c in text)

def mask_literals(text):
    parts, pos = [], 0
    while m := TOKEN.search(text, pos):
        parts.append(text[pos:m.start()])
        start, end, kind = m.start(), m.end(), m[0]
        if kind == '/*':
            depth = 1
            while depth and end < len(text):
                n = re.search(r'/\*|\*/', text[end:])
                if n is None:
                    end = len(text)
                    break
                depth += 1 if n[0] == '/*' else -1
                end += n.end()
        elif kind.endswith('"'):
            if m[1] is not None:
                close = '"' + m[1]
                i = text.find(close, end)
                end = len(text) if i < 0 else i + len(close)
            else:
                while end < len(text):
                    c = text[end]
                    end += 1
                    if c == '\\':
                        end += 1
                    elif c == '"':
                        break
        parts.append(blank(text[start:end]))
        pos = end
    parts.append(text[pos:])
    return ''.join(parts)

def balanced_end(text, start, left='{', right='}'):
    depth = 1
    i = start + 1
    while depth and i < len(text):
        if text[i] == left:
            depth += 1
        elif text[i] == right:
            depth -= 1
        i += 1
    return i

def non_test(text):
    masked = mask_literals(text)
    # All inline test items in this checkout use cfg(test) or cfg(all(test,...)).
    # A separate tests.rs is excluded by production_files below.
    pattern = re.compile(r'#\s*\[\s*cfg\s*\(\s*(?:test\s*\)|all\s*\(\s*test\s*,[^\]]*)\s*\]')
    for m in reversed(list(pattern.finditer(masked))):
        cursor = m.end()
        # Skip any attributes on the same item, then find its body/semicolon.
        while True:
            a = re.match(r'\s*#\s*\[', masked[cursor:])
            if not a:
                break
            p = cursor + a.end() - 1
            cursor = balanced_end(masked, p, '[', ']')
        n = re.search(r'[;{]', masked[cursor:])
        if n:
            p = cursor + n.start()
            end = p + 1 if masked[p] == ';' else balanced_end(masked, p)
            masked = masked[:m.start()] + blank(masked[m.start():end]) + masked[end:]
    return masked

def production_files():
    for p in sorted((ROOT / 'crates').glob('*/**/*.rs')):
        rel = p.relative_to(ROOT / 'crates')
        if 'src' not in rel.parts or any(x in rel.parts for x in ('target', 'tests', 'examples')) or p.name == 'tests.rs':
            continue
        yield p
    yield ROOT / 'kernel/runtime.rs'

def preceding_safety(text, start):
    # Comment applies to the unsafe expression on this line, even when a let,
    # return, or Ok( precedes it. Require SAFETY in the immediately preceding
    # contiguous comment block (blank lines are ignored).
    line_start = text.rfind('\n', 0, start) + 1
    before = text[:line_start].splitlines()
    comments = []
    for line in reversed(before):
        s = line.strip()
        if not s:
            continue
        if not s.startswith('//'):
            break
        comments.append(s)
    return any('SAFETY:' in c for c in comments)

def const_ranges(masked):
    ranges = []
    for m in re.finditer(r"\bconst\s+(?:_|\w+)\s*:\s*\(\)\s*=", masked):
        depth = 0
        end = m.end()
        while end < len(masked):
            c = masked[end]
            if c in "([{":
                depth += 1
            elif c in ")]}":
                depth -= 1
            elif c == ";" and depth == 0:
                end += 1
                break
            end += 1
        ranges.append((m.start(), end))
    return ranges


def mach_assert_gated(text, start):
    # These sites use a statement attribute immediately preceding the macro.
    before = text[:start]
    return re.search(r"#\[cfg\(xnu_mach_assert\)\]\s*$", before) is not None


def collect():
    rows = []
    for p in production_files():
        text = p.read_text()
        masked = non_test(text)
        consts = const_ranges(masked)
        rel = str(p.relative_to(ROOT.parent))
        crate = p.relative_to(ROOT).parts[1] if 'crates' == p.relative_to(ROOT).parts[0] else '(shared runtime)'
        for m in SITE.finditer(masked):
            line = text.count('\n', 0, m.start()) + 1
            source_line = text.splitlines()[line - 1].strip()
            kind = 'unsafe' if m[0].startswith('unsafe') else re.sub(r'[^a-z_]', '', m[0])
            functions = list(re.finditer(r'\bfn\s+(\w+)', masked[:m.start()]))
            row = dict(crate=crate, path=rel, line=line, kind=kind,
                       function=functions[-1][1] if functions else '(module)',
                       text=source_line)
            if kind == 'unsafe':
                row['safety_comment'] = preceding_safety(text, m.start())
            else:
                row['evaluation'] = 'compile-time' if any(a <= m.start() < b for a, b in consts) else 'runtime'
                row['mach_assert_gated'] = mach_assert_gated(text, m.start())
            rows.append(row)
    return rows

def main():
    ap = argparse.ArgumentParser(description=__doc__)
    ap.add_argument('--json', type=Path)
    ap.add_argument('--missing-safety', action='store_true')
    ap.add_argument('--check', action='store_true', help='require SAFETY comments and a current classified panic ledger')
    args = ap.parse_args()
    rows = collect()
    if args.json:
        args.json.write_text(json.dumps(rows, indent=2) + '\n')
    if args.check:
        ledger = json.loads((ROOT / 'audit/E-panic-classification.json').read_text())
        expected = {(r['path'], r['after_line'], r['kind']): r for r in ledger if r['after_line'] is not None}
        seen = set()
        errors = []
        for row in rows:
            if row['kind'] == 'unsafe':
                if not row['safety_comment']:
                    errors.append(f"Missing SAFETY: {row['path']}:{row['line']}")
            else:
                key = (row['path'], row['line'], row['kind'])
                seen.add(key)
                old = expected.get(key)
                if old is None or old['text'] != row['text']:
                    errors.append(f"Unclassified or changed panic site: {key}")
                elif old['classification'] == 'a-assert' and not row['mach_assert_gated']:
                    errors.append(f"Native assertion lacks MACH_ASSERT cfg: {key}")
        for key in expected.keys() - seen:
            errors.append(f"Stale panic ledger entry: {key}")
        if errors:
            print('\n'.join(errors), file=sys.stderr)
            raise SystemExit(1)
        print('PASS: every production unsafe block has SAFETY; all explicit panic sites classified; native assertions cfg-gated')
    if args.missing_safety:
        for r in rows:
            if r['kind'] == 'unsafe' and not r['safety_comment']:
                print(f"{r['path']}:{r['line']} ({r['function']}): {r['text']}")
    else:
        print('| Crate | unsafe blocks | without SAFETY | explicit panic sites |')
        print('|---|---:|---:|---:|')
        for crate in sorted(set([p.name for p in (ROOT/'crates').iterdir() if p.is_dir()] + [r['crate'] for r in rows])):
            rr = [r for r in rows if r['crate'] == crate]
            u = [r for r in rr if r['kind'] == 'unsafe']
            print(f"| {crate} | {len(u)} | {sum(not r['safety_comment'] for r in u)} | {len(rr)-len(u)} |")
        unsafe = [r for r in rows if r['kind'] == 'unsafe']
        print(f"| **Total** | **{len(unsafe)}** | **{sum(not r['safety_comment'] for r in unsafe)}** | **{len(rows)-len(unsafe)}** |")

if __name__ == '__main__':
    main()
