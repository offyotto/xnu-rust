#!/usr/bin/env python3
"""Ensure the domain inventory cannot silently omit a pinned public path."""
import csv
from pathlib import Path
import subprocess

crate = Path(__file__).resolve().parents[1]
root = crate.parents[2]
pin = "f6217f891ac0bb64f3d375211650a4c1ff8ca1ea"
expected = subprocess.check_output([
    "git", "-C", str(root), "ls-tree", "-r", "--name-only", pin, "--",
    "iokit", "libkern/c++", "libkern/libkern/c++",
], text=True).splitlines()
with (crate / "domain-inventory.tsv").open() as stream:
    rows = list(csv.DictReader(stream, delimiter="\t"))
assert [row["upstream_path"] for row in rows] == expected
assert all(row["original_active"] == "yes" for row in rows)
candidates = [row for row in rows if row["candidate_use"] != "none"]
assert len(candidates) == 2
assert all(row["rust_counterpart"].startswith("partial:") for row in candidates)
print(f"{len(rows)} pinned domain paths inventoried; 2 partial gated candidates; 0 verified kernel replacements")
