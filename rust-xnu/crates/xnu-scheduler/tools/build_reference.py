#!/usr/bin/env python3
"""Host C original-vs-current bridge. Original functions are read from the pinned
Git commit; the current branch's real gated entry bodies are compiled separately.
No copied scheduler algorithm is used as the oracle. Platform mocks are explicit
in tests/prelude.h and tests/reference.c. No network, Apple SDK or build mutation.
"""
import os
from pathlib import Path
import re
import subprocess
import sys

PIN = "f6217f891ac0bb64f3d375211650a4c1ff8ca1ea"
root, out = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
tagged = sys.argv[3] == "tagged"
crate = Path(__file__).resolve().parents[1]

def original(path):
    return subprocess.check_output(["git", "show", f"{PIN}:{path}"], cwd=root, text=True)

def no_includes(source):
    return re.sub(r"^#include[^\n]*\n", "", source, flags=re.M)

def block(source, start, stop):
    a = source.index(start)
    return source[a:source.index(stop, a)]

def function(source, name):
    # Top-level function with a one-line return type; exact body, including CPP.
    match = re.search(r"^[\w *]+\n" + re.escape(name) + r"\(", source, re.M)
    if not match:
        raise ValueError(f"missing original function {name}")
    start = match.start()
    brace = source.index("{", match.end())
    depth = 1
    i = brace + 1
    while depth:
        if source[i] == "{": depth += 1
        if source[i] == "}": depth -= 1
        i += 1
    return source[start:i] + "\n"

# Shared shape comes from the pinned headers, including actual circle helpers.
for name in ["queue.h", "circle_queue.h", "bits.h", "timer.h"]:
    (out / name).write_text(no_includes(original("osfmk/kern/" + name)))
(out / "timer-current.h").write_text(no_includes((root/"osfmk/kern/timer.h").read_text()))
sched_h = original("osfmk/kern/sched.h")
constants = ["NRQS_MAX", "MAXPRI", "MINPRI", "NOPRI", "BASEPRI_REALTIME", "NRQS"]
shapes = "\n".join(re.search(r"^#define\s+" + c + r"\s+[^\n]*", sched_h, re.M)[0] for c in constants)
for name in ["runq_stats", "run_queue"]:
    shapes += "\n" + block(sched_h, "struct " + name + " {", "};") + "};\n"
shapes += function(sched_h, "rq_bitmap_set")
(out / "shapes.h").write_text(shapes)
# This header is used without guessing an opaque thread layout. The host fake
# intentionally places linkage and priority behind unrelated padding.
(out / "prelude.h").write_text((crate / "tests/prelude.h").read_text())
base = original("osfmk/kern/sched_prim.c")
current = (root / "osfmk/kern/sched_prim.c").read_text()
base_timer = original("osfmk/kern/timer.c")
current_timer = (root / "osfmk/kern/timer.c").read_text()
names = ["run_queue_init", "run_queue_enqueue", "run_queue_dequeue", "run_queue_remove", "run_queue_peek", "sched_stats_handle_runq_change", "timer_init", "timer_start", "timer_stop", "timer_update"]
rename = "".join(f"#define {n} ref_{n}\n" for n in names)
original_code = rename + '#include "prelude.h"\n'
original_code += block(base, "/*\n *\trun_queue_init:", "/*\n *\trealtime_setrun:")
original_code += function(base, "sched_stats_handle_runq_change")
original_code += base_timer[base_timer.index("void\ntimer_init("): ]
(out / "original.c").write_text(original_code)
candidate = '#define CONFIG_RUST_SCHEDULER 1\n#include "prelude.h"\n#include "' + str(root / "osfmk/kern/rust_sched.h") + '"\n'
candidate += block(current, "/* XNU_RUST_SCHEDULER_RUNQ_BEGIN */", "/* XNU_RUST_SCHEDULER_RUNQ_END */")
candidate += function(current, "sched_stats_handle_runq_change")
candidate += current_timer[current_timer.index("#if defined(CONFIG_RUST_SCHEDULER)"):]
candidate += "\nuint64_t candidate_timer_grab(timer_t timer) { return timer_grab(timer); }\n"
candidate += "void candidate_timer_copy(timer_t dst, timer_t src) { timer_copy(dst, src); }\n"
(out / "candidate.c").write_text(candidate)
objects = []
flags = ["-O2", "-g", "-Wall", "-Wextra", "-Werror", "-I" + str(out)]
if os.environ.get("XNU_REFERENCE_SANITIZE"):
    sanitizer = "thread" if os.environ["XNU_REFERENCE_SANITIZE"] == "thread" else "address,undefined"
    flags += ["-fsanitize="+sanitizer, "-fno-omit-frame-pointer"]
for source in [out / "original.c", out / "candidate.c", crate / "tests/reference.c"]:
    obj = out / (source.stem + ".o")
    subprocess.run([os.environ.get("CC", "clang"), "-std=gnu11", *flags, "-c", str(source), "-o", str(obj)], check=True)
    objects.append(obj)

# Clutch has packed pointer fields. All-feature tagged host runs still exercise
# ordinary queues/timers; the existing priority-queue low-address/MTE corpus is
# the runtime evidence for tagged heaps. Never execute 44-bit encoding on ASLR.
if not tagged:
    clutch = (root / "osfmk/kern/sched_clutch.c").read_text()
    old_clutch = original("osfmk/kern/sched_clutch.c")
    for mode, src in [("ref", old_clutch), ("candidate", clutch)]:
        if mode == "ref":
            ins = block(src, "\t/* Insert thread into the clutch_bucket stable", "\n\t/* Increment the urgency counter")
            rem = block(src, "\t/* Remove thread from the clutch_bucket */", "\n\t/*\n\t * Warning: After this point")
        else:
            ins = block(src, "\t/* XNU_RUST_SCHEDULER_CLUTCH_INSERT_BEGIN */", "\t/* XNU_RUST_SCHEDULER_CLUTCH_INSERT_END */")
            rem = block(src, "\t/* XNU_RUST_SCHEDULER_CLUTCH_REMOVE_BEGIN */", "\t/* XNU_RUST_SCHEDULER_CLUTCH_REMOVE_END */")
        (out / f"{mode}_clutch.h").write_text(
            f"static void {mode}_insert(struct bucket *clutch_bucket, struct clutch_thread *thread, uint64_t current_timestamp, uint32_t options) {{\n{ins}\n}}\n"
            f"static void {mode}_remove(struct bucket *clutch_bucket, struct clutch_thread *thread) {{\n{rem}\n}}\n")
    obj = out / "clutch.o"
    subprocess.run([os.environ.get("CXX", "clang++"), "-std=gnu++17", "-fblocks", *flags, "-I"+str(root), "-c", str(crate/"tests/clutch.cpp"), "-o", str(obj)], check=True)
    objects.append(obj)
subprocess.run([os.environ.get("AR", "ar"), "crs", str(out / "libscheduler_reference.a"), *map(str, objects)], check=True)
