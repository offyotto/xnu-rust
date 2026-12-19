#!/usr/bin/env python3
"""Materialize/check the human-reviewed line ledger; NOT a semantic prover.

Each endpoint below is inclusive. All source lines of all 22 selected functions
must be covered. Counterpart line numbers refer to unchanged integration-base
production files, not rewritten model implementations.
"""
import argparse
import csv
import hashlib
import io
import json
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[3]
HERE = Path(__file__).resolve().parent
PIN = "f6217f891ac0bb64f3d375211650a4c1ff8ca1ea"
BASE = "681ecdb1a52b5e9dd364fac897e257c7237c84f2"
RIGHT = "osfmk/ipc/ipc_right.c"
WAIT = "osfmk/kern/sched_prim.c"
PAGER = "osfmk/vm/vm_compressor_pager.c"
R = "rust-xnu/crates/xnu-ipc/src/right_ffi.rs"
W = "rust-xnu/crates/xnu-scheduler/src/wait.rs"
P = "rust-xnu/crates/xnu-vm-pager/src/lib.rs"
F = "rust-xnu/crates/xnu-vm-pager/src/ffi.rs"
WA = "osfmk/kern/rust_sched_wait_adapter.inc"
RA = "osfmk/ipc/ipc_right_rust.inc"

# end-C-line, counterpart, line-review result (executable statements reviewed
# individually; contiguous equivalent statements share one explanation).
FUNCTIONS = [
    (RIGHT, "ipc_right_lookup_read", 108, 261, [
        (119, f"{R}:112-118", "PARITY: scalar/opaque ABI and local storage"),
        (126, f"{R}:119-124", "PARITY: index-zero outputs 0/null before SMR, INVALID_NAME"),
        (153, f"{R}:125;{RA}:23", "PARITY: enter native SMR; publication/retirement guarantees remain native"),
        (158, f"{R}:126-130;{RA}:25", "PARITY: first entered table load; null leaves SMR and preserves outputs"),
        (164, f"{R}:131-135;{RA}:27-30", "PARITY: checked entry access; absent entry leaves SMR"),
        (178, f"{R}:136;{RA}:32", "PARITY: PAC-qualified volatile object access retained in C"),
        (185, f"{R}:137-141;{RA}:33-35", "PARITY: barrier before null/allow-invalid lock; early failure leaves SMR"),
        (221, f"{R}:142-144,157-159", "PARITY: reload table under object lock; terminated space unlocks then leaves SMR"),
        (236, f"{R}:145", "PARITY: fresh-enough table unchecked index under no-shrink invariant"),
        (241, f"{R}:146-147,157-159", "PARITY: identity mismatch INVALID_NAME with unlock-before-SMR-leave"),
        (248, f"{R}:148-149,157-159", "PARITY: generation/type rejection preserves outputs"),
        (255, f"{R}:150-153", "PARITY: leave SMR then bits/object stores; object lock transferred"),
        (261, f"{R}:157-159", "PARITY: ordered common cleanup; early failures use equivalent direct returns"),
    ]),
    (RIGHT, "ipc_right_lookup_write", 275, 299, [
        (282, f"{R}:167-172", "PARITY: ABI/local handle"),
        (284, f"{R}:173", "ASSERT-DIFFERENCE: same nonnull predicate, Rust unconditional vs configurable C assert"),
        (290, f"{R}:174-178", "PARITY: write lock then activity failure unlock/INVALID_TASK"),
        (295, f"{R}:179-183", "PARITY: lookup failure unlock/INVALID_NAME; output unchanged"),
        (299, f"{R}:184-187", "PARITY: successful output and retained space lock"),
    ]),
    (RIGHT, "ipc_right_lookup_two_write", 314, 347, [
        (324, f"{R}:193-200", "PARITY: two names and ordered opaque outputs"),
        (326, f"{R}:201", "ASSERT-DIFFERENCE: same predicate, unconditional Rust assertion"),
        (332, f"{R}:202-206", "PARITY: dead space unlock; no guard or output write"),
        (338, f"{R}:207-212;{RA}:107", "PARITY: first failure unlock then matching name guard"),
        (343, f"{R}:213-218;{RA}:107", "PARITY: second failure unlock then matching name guard; no partial output"),
        (347, f"{R}:219-223", "PARITY: first/second output store order including aliasing; retain lock"),
    ]),
    (RIGHT, "ipc_right_reverse", 361, 402, [
        (370, f"{R}:228-234", "PARITY: ABI and local-only storage"),
        (376, f"{R}:235-237;{RA}:54-55", "ASSERT-DIFFERENCE: Rust active-space assert unconditional; active/held port checks remain native"),
        (390, f"{R}:238-248", "PARITY: receiver path before hash, ordered outputs; same invariant predicates with unconditional Rust asserts"),
        (400, f"{R}:249-255;{RA}:58-64", "PARITY: native reverse hash and output handles; same send-only predicates with unconditional Rust asserts"),
        (402, f"{R}:256-258", "PARITY: false retains locks and preserves outputs"),
    ]),
    (RIGHT, "ipc_right_request_cancel", 414, 427, [
        (420, f"{R}:263-269", "PARITY: read request index"),
        (425, f"{R}:270-273;{RA}:71", "PARITY: clear entry request before native cancellation; transfer existing send-once token"),
        (427, f"{R}:274-276", "PARITY: empty returns null; locks unchanged"),
    ]),
    (RIGHT, "ipc_right_inuse", 636, 641, [
        (641, f"{R}:281-283", "PARITY: type-mask nonzero query only"),
    ]),
    (RIGHT, "ipc_right_check", 659, 741, [
        (668, f"{R}:289-296", "PARITY: ABI and local bit storage"),
        (671, f"{R}:297-298", "ASSERT-DIFFERENCE: same active/identity predicates, unconditional Rust"),
        (679, f"{R}:299-306", "PARITY: native lock; active or exact send-once destination exception returns false holding lock"),
        (685, f"{R}:307-309", "ASSERT-DIFFERENCE: same no-receive/positive-uref predicates, unconditional Rust"),
        (694, f"{R}:310-318", "PARITY: decrement matching right; duplicate positive-uref C assert subsumed by Rust line 309"),
        (703, f"{R}:313", "PARITY: send hash deletion moved into same send branch after decrement; no intervening observable action"),
        (723, f"{R}:319", "PARITY: clear type/pinned, preserve urefs/gen/roll, set dead-name"),
        (732, f"{R}:320-326", "PARITY: request-type check and saturated notification uref; clear request exactly once"),
        (741, f"{R}:327-332", "PARITY: bits then null object; unlock then modified; caller retains dead-port reference"),
    ]),
    (RIGHT, "ipc_right_terminate", 753, 836, [
        (771, f"{R}:339-342", "ASSERT-DIFFERENCE: same dead-space predicate, unconditional Rust; exclusive termination ownership required"),
        (776, f"{R}:343-347", "PARITY: dead-name null/request invariants, no ref consumed; Rust assertions unconditional"),
        (785, f"{R}:348-353", "PARITY: pset lock then destruction consumes ref/unlocks; request predicate unchanged"),
        (800, f"{R}:354-361", "PARITY: empty tokens, port lock, cancel request only while active"),
        (806, f"{R}:362-364", "PARITY: decrement send count; capture no-senders only at zero"),
        (820, f"{R}:365-375", "PARITY: receive destruction / send-once notification / plain send unlock-release; same assertions, unconditional Rust"),
        (828, f"{R}:376-380", "PARITY: no-senders before port-deleted; consume existing notification tokens"),
        (833, f"{R}:381-382;{RA}:111-114", "PARITY: strange type uses original native unreachable text"),
        (836, f"{R}:383-388", "PARITY: hollow object then retain gen/roll only; no hash/free-list operation"),
    ]),
    (RIGHT, "ipc_right_destroy", 851, 972, [
        (864, f"{R}:395-399", "PARITY: capture bits/type; active-space predicate unconditional in Rust"),
        (873, f"{R}:400-406", "PARITY: dead-name invariants, dealloc then space unlock"),
        (890, f"{R}:407-417", "PARITY: pset assertions/lock, dealloc, space unlock then destroy/unlock/ref consumption"),
        (900, f"{R}:418-422", "PARITY: port/token locals then port lock"),
        (911, f"{R}:423-430;{RA}:108", "PARITY: guarded receive rejection precedes pinned test; port unlock, space unlock, guard, INVALID_RIGHT"),
        (919, f"{R}:431-436;{RA}:109", "PARITY: active pinned rejection before consumption; unlocks then pinned guard/INVALID_CAPABILITY"),
        (928, f"{R}:437-442", "PARITY: active request cancellation or inactive nonreceive request clearing"),
        (935, f"{R}:443-447", "PARITY: pure-send hash deletion then entry dealloc under locks; space unlock"),
        (942, f"{R}:448-450;{RA}:73", "PARITY: native ip_srights_dec return equals locked post-decrement count; zero captures token"),
        (956, f"{R}:451-461", "PARITY: native receiver/sonce/send consumption and lock handoff; invariant predicates retained"),
        (966, f"{R}:462-466", "PARITY: no-senders emit precedes deleted notification"),
        (972, f"{R}:467-470;{RA}:111-114", "PARITY: same unreachable default; other paths SUCCESS"),
    ]),
    (RIGHT, "ipc_right_info", 1854, 1908, [
        (1870, f"{R}:477-488", "PARITY: initial bits/request/port captured in source order"),
        (1880, f"{R}:489-497", "PARITY: receive validity predicate; optional locked request-type then space unlock"),
        (1893, f"{R}:498-504", "PARITY: active send check leaves port locked; request type then port/space unlock"),
        (1898, f"{R}:505-510", "PARITY: dead conversion reloads bits; space unlock then caller-owned port ref release"),
        (1902, f"{R}:511-513", "PARITY: other types unlock space only"),
        (1908, f"{R}:514-519", "PARITY: type/urefs ordered stores, SUCCESS; public wrapper uses typed scalar locals"),
    ]),
    (WAIT, "thread_timer_expire", 754, 774, [
        (762, f"{W}:52-55;{WA}:250-253", "PARITY: magic/interrupt-disabled native assertions before lock"),
        (764, f"{W}:56;{WA}:254", "PARITY: native thread lock"),
        (770, f"{W}:57-60;{WA}:256", "PARITY: clear armed before clear_wait callback, may drop/reacquire lock"),
        (774, f"{W}:61-64", "PARITY: reread active AFTER callback, decrement with native narrowing, unlock"),
    ]),
    (WAIT, "thread_unblock", 787, 940, [
        (800, f"{W}:70-74", "PARITY: current thread before wait-result assignment"),
        (811, f"{W}:75-80", "PARITY: cancel only armed timer, active-- only successful cancel, clear armed"),
        (822, f"{W}:81-89;{WA}:171-175", "PARITY: preserve full boolean_t interrupt payload; state mask update"),
        (832, f"{W}:90-97", "PARITY: ready branch; time check, right-to-left timestamp writes, timer start"),
        (839, f"{W}:98-101", "PARITY: optional sched call before exactly one runnable-count increment"),
        (845, f"{W}:102-104;{WA}:182-192", "PARITY: AUTO_JOIN and noninterrupt propagation conditions remain native-configured"),
        (858, f"{W}:105-108;{WA}:181,273", "PARITY: already-running assertion then relaxed run-count read, no increment"),
        (868, f"{W}:109-113;{WA}:193-197", "PARITY: RT wrapping deadline before original KTRC payload"),
        (876, f"{W}:114-117", "PARITY: quantum/computation/reason/block-hint clear order"),
        (895, f"{W}:119-128;{WA}:198-202", "PARITY: interrupt/noncallout iwakeup, TTD bin counters and comparison order"),
        (903, f"{W}:129-133;{WA}:203-204", "PARITY: interrupt ledger before conditional idle ledger"),
        (919, f"{W}:133-143", "PARITY: callout propagation counters/ledgers; self-alias writes occur in original order"),
        (925, f"{W}:144-148", "PARITY: callout booleans normalized, woke_thread reset"),
        (931, f"{W}:149-151;{WA}:205-209", "PARITY: KPERF only ready; original full interrupt boolean_t preserved"),
        (940, f"{W}:152-156;{WA}:210-216", "PARITY: MACH_MAKE_RUNNABLE then DTRACE wakeup before return"),
    ]),
    (WAIT, "thread_allowed_for_handoff", 951, 964, [
        (964, f"{W}:161-171;{WA}:217", "PARITY: current thread then global allowance and both RT predicates short circuit; no ref/lock change"),
    ]),
    (WAIT, "thread_go", 974, 1020, [
        (980, f"{W}:177-180", "PARITY: ABI/current thread"),
        (998, f"{W}:181;{WA}:218-228", "PARITY: every magic/waitq/state/started/lock/interrupt assertion retained native"),
        (1004, f"{W}:182-183;{WA}:229-234", "PARITY: unblock first, wake backtrace only newly runnable and configuration enabled"),
        (1015, f"{W}:184-186;{WA}:235-240", "PARITY: allowed handoff ref increment BEFORE null assertion/publication/chosen processor"),
        (1020, f"{W}:187-192;{WA}:241", "PARITY: otherwise original PREEMPT|TAILQ setrun; no extra action if already running"),
    ]),
    (WAIT, "thread_mark_wait_locked", 1031, 1098, [
        (1045, f"{W}:198-201;{WA}:242-245", "PARITY: native fatal idle check and disallowed-state assertion"),
        (1058, f"{W}:202-204", "PARITY: mask then min with options, safe-point predicate"),
        (1066, f"{W}:205-211;{WA}:246", "PARITY: abort/sticky-safe predicates; sleep probe except terminating thread"),
        (1070, f"{W}:212-215", "PARITY: WAIT plus UNINT when effective interruptibility zero"),
        (1079, f"{W}:216-225;{WA}:247-248", "PARITY: sched-call presence and task-specific original NOREPORT mask"),
        (1089, f"{W}:226-232;{WA}:249", "PARITY: state/safe point, block-hint assertion, transfer/clear pending hint, WAITING write+return"),
        (1098, f"{W}:233-242", "PARITY: safe abort flags clear only when appropriate; pending hint clear; INTERRUPTED write+return"),
    ]),
    (WAIT, "thread_interrupt_level", 1113, 1124, [
        (1124, f"{W}:247-257", "PARITY: preserve unrelated options, replace masked level, return old level"),
    ]),
    (WAIT, "thread_quantum_init", 3927, 3964, [
        (3936, f"{W}:318-322;{WA}:275", "PARITY: RT computation capped by native maximum"),
        (3942, f"{W}:323;{WA}:274,276", "PARITY: fixed policy quantum capped by native maximum"),
        (3947, f"{W}:324-325;{WA}:274", "PARITY: all remaining modes use policy initial quantum"),
        (3959, f"{W}:326-333;{WA}:277-278", "PARITY: optional CPULIMIT(now), cap only positive remaining; zero left to native ledger sleep"),
        (3964, f"{W}:334-337;{WA}:279-282,144", "PARITY: native 0<quantum<UINT32_MAX assertions then native uint32 store"),
    ]),
    (WAIT, "thread_run_queue_remove_for_handoff", 6023, 6058, [
        (6038, f"{W}:272-276", "PARITY: lock thread BEFORE obtaining current processor"),
        (6049, f"{W}:259-266,277;{WA}:257-271", "PARITY: bound, configured SMT, processor RT, thread RT, configured cluster order"),
        (6054, f"{W}:277-281;{WA}:272", "PARITY: removal only eligible; return original handle iff native removal true"),
        (6058, f"{W}:282-285", "PARITY: unlock on success and null; no thread reference change"),
    ]),
    (WAIT, "thread_prepare_for_handoff", 6075, 6110, [
        (6083, f"{W}:291-301", "PARITY: non-SETRUN delegates; SETRUN gets processor BEFORE locking"),
        (6099, f"{W}:259-266,302;{WA}:257-271", "PARITY: bound/SMT/cluster, deliberately no RT exclusion in SETRUN path"),
        (6104, f"{W}:302-308;{WA}:241", "PARITY: eligible handle or setrun+null then unlock"),
        (6110, f"{W}:296-298,309-311", "PARITY: other option path preserves remove helper result; no ref consume"),
    ]),
    (PAGER, "compressor_memory_object_data_request", 423, 472, [
        (439, f"{PAGER}:529-541", "PARITY: public ABI, entry statistic before guards"),
        (449, f"{PAGER}:542-548", "PARITY: original alignment/overflow panic strings; FAILURE fallback after nonreturning panic"),
        (457, f"{PAGER}:549-554", "PARITY: native lookup before zero-length-only guard and Rust query"),
        (460, f"{P}:81-82;{F}:94-108", "PARITY: lookup(false,offset) before range/presence checks"),
        (472, f"{P}:83-90", "PARITY: range or missing/empty slot FAILURE, occupied SUCCESS; no outputs"),
    ]),
    (PAGER, "vm_compressor_pager_put", 749, 815, [
        (774, f"{PAGER}:875-890;{P}:155", "PARITY: public ABI/statistic then delta=0; duplicate zero after guards harmless under exclusive output contract"),
        (783, f"{PAGER}:891-896", "PARITY: native pager lookup BEFORE conversion guard; original overflow panic/fallback"),
        (791, f"{P}:156;{F}:179-192;{PAGER}:897-903", "PARITY: allocating slot lookup; None returns private missing marker then original native out-of-range panic"),
        (803, f"{P}:157-160;{F}:70-72", "PARITY: occupied slot native free, ignore its return, delta-- even if replacement later fails"),
        (815, f"{P}:161-166;{F}:65-68", "PARITY: original head/scratch/flags forwarded; delta++ iff backend SUCCESS; exact backend result"),
    ]),
    (PAGER, "vm_compressor_pager_get", 818, 893, [
        (834, f"{PAGER}:966-980;{P}:103", "PARITY: public ABI/statistic and delta=0; duplicate zero unobservable under output contract"),
        (842, f"{PAGER}:981-988", "PARITY: overflow before pager lookup, original panic/fallback, fault untouched on fatal guard"),
        (845, f"{P}:104;{F}:43-48", "PARITY: nonallocating slot lookup first"),
        (849, f"{P}:105-107;{PAGER}:302-304", "PARITY: out-of-range triage(arg=0) then MEMORY_FAILURE"),
        (857, f"{P}:108-113;{PAGER}:305-307", "PARITY: missing/empty triage(arg=0) then MEMORY_ERROR, otherwise SUCCESS"),
        (859, f"{P}:114", "PARITY: default fault always published after range/presence discrimination"),
        (864, f"{P}:115-123;{F}:57-64", "PARITY: only established slot read; add PAGE_UNMODIFIED exactly when native predicate false"),
        (869, f"{P}:124-128;{PAGER}:308-310", "PARITY: defined decode failures triage original signed result; swapped-in fault upgrade"),
        (878, f"{P}:129-132;{PAGER}:316-320", "PARITY: NEED_BLOCK native configurable assertion then FAILURE; no failure triage"),
        (890, f"{P}:133-137", "PARITY: final slot occupancy only after success; delta-- iff consumed; C nonnull assert dominated by established Some"),
        (893, f"{P}:138-139", "PARITY: exact final return"),
    ]),
]

PRODUCTION = [RIGHT, WAIT, PAGER, R, W, P, F, WA, RA,
              "osfmk/ipc/ipc_right_rust.h", "osfmk/kern/rust_sched_wait.h",
              "osfmk/vm/vm_compressor_pager_rust.h",
              "rust-xnu/crates/xnu-scheduler/src/wait_constants.rs"]


def git(*args):
    return subprocess.check_output(["git", *args], cwd=ROOT)


def materialize():
    assert git("rev-parse", "upstream-baseline").decode().strip() == PIN
    text = {p: git("show", f"{PIN}:{p}").decode().splitlines() for p in (RIGHT, WAIT, PAGER)}
    out = io.StringIO()
    writer = csv.writer(out, delimiter="\t", lineterminator="\n")
    writer.writerow(["pinned_path", "function", "pinned_line", "counterpart", "review_result", "pinned_source_json"])
    count = 0
    assert len({name for _, name, _, _, _ in FUNCTIONS}) == 22
    for path, name, start, end, regions in FUNCTIONS:
        assert re.search(r"\b" + name + r"\s*\(", "\n".join(text[path][start - 1:start + 10])), name
        assert text[path][end - 1].strip() == "}", name
        assert regions[-1][0] == end, name
        previous = start - 1
        for stop, counterpart, result in regions:
            assert previous < stop <= end, name
            for line in range(previous + 1, stop + 1):
                writer.writerow([path, name, line, counterpart, result, json.dumps(text[path][line - 1])])
                count += 1
            previous = stop
    provenance = {"pin": PIN, "integration_base": BASE, "functions": len(FUNCTIONS),
                  "pinned_sources_sha256": {p: hashlib.sha256(git("show", f"{PIN}:{p}")).hexdigest()
                                            for p in (RIGHT, WAIT, PAGER)},
                  "covered_source_lines_including_comments": count, "production": {}}
    for path in PRODUCTION:
        data = (ROOT / path).read_bytes()
        assert data == git("show", f"{BASE}:{path}"), f"production/gate changed: {path}"
        item = {"sha256": hashlib.sha256(data).hexdigest(), "state": "unchanged-disabled-candidate"}
        if path in (R, W, P, F):
            # These four reviewed production files contain no cfg(test) modules.
            code = re.sub(r"//[^\n]*", "", data.decode())
            assert "cfg(test)" not in code
            item["unsafe_keywords"] = len(re.findall(r"\bunsafe\b", code))
            item["panic_macros"] = len(re.findall(r"\bpanic\s*!", code))
            item["assert_macros"] = len(re.findall(r"\bassert(?:_eq|_ne)?\s*!", code))
        provenance["production"][path] = item
    return out.getvalue(), json.dumps(provenance, indent=2) + "\n", count


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    ledger, provenance, count = materialize()
    for name, value in [("line-audit.tsv", ledger), ("provenance.json", provenance)]:
        path = HERE / name
        if args.check:
            assert path.read_text() == value, f"stale generated review artifact: {name}"
        else:
            path.write_text(value)
    print(f"review coverage: {len(FUNCTIONS)} functions, {count} pinned source lines; no uncovered lines")
    print(f"production identity: {len(PRODUCTION)} files unchanged from {BASE}")
    print("gate disposition: HOLD; slice 1 boot absent; no Worker A handoff")
    print("semantic labels are manual review findings, not an automated equivalence proof")


if __name__ == "__main__":
    main()
