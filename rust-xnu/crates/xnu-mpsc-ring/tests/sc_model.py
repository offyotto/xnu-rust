#!/usr/bin/env python3
"""Independent bounded SC state model for the Rust MPSC ring algorithm.

This is not a test of the compiled crate, Rust weak memory, the pinned C
implementation, or kernel hardware. It models the interleaving of SC ring
metadata accesses and individual payload copies, with a logical byte FIFO as
an oracle. Every fixture has capacity 4, a 5-bit (32-value) position domain, two
writers with two writes apiece, and up to three consumer transactions. The
small domain exercises wrap with the actual maximum capacity/sequence-space
ratio (1/8). Exhausting a whole epoch while a writer is suspended is outside
these fixtures. The model treats spurious weak CAS failures as stuttering and
omits allocation, endpoint claims and inter-thread token handoff. Forgetting
a write leaves its hold and omits all further actions by that writer.

Run from the worktree: python3 rust-xnu/crates/xnu-mpsc-ring/tests/sc_model.py
"""

import json
from enum import IntEnum
from typing import NamedTuple

CAPACITY = 4
MODULUS = 32
EMPTY = -1


class WriterStage(IntEnum):
    LOAD = 0
    HOLD = 1
    CAS = 2
    COPY = 3
    FORGOTTEN = 5


class ReaderStage(IntEnum):
    LOAD = 0
    HOLD0 = 1
    HOLD1 = 2
    ADVANCE = 3
    FINISH = 4


class Producer(NamedTuple):
    operation: int = 0
    stage: WriterStage = WriterStage.LOAD
    expected_head: int = 0
    expected_tail: int = 0
    written: int = 0


class Consumer(NamedTuple):
    transaction: int = 0
    stage: ReaderStage = ReaderStage.LOAD
    snapshot_tail: int = 0
    limit: int = 0
    copied: int = 0
    expected_head: int = 0


class State(NamedTuple):
    head: int
    tail: int
    holds: tuple
    backing: tuple
    fifo: tuple
    released: int
    producers: tuple
    reader: Consumer


def wrap(value):
    return value % MODULUS


def put(items, index, value):
    return items[:index] + (value,) + items[index + 1:]


def store_producer(state, writer, value):
    return state._replace(producers=put(state.producers, writer, value))


def require(condition, property_name, state):
    if not condition:
        raise AssertionError(f"{property_name}: {state}")


def explore(name, start, prefix, sizes, reader_count, can_forget):
    backing = [0] * CAPACITY
    fifo = tuple(range(1, prefix + 1))
    for offset, value in enumerate(fifo):
        backing[(start + offset) % CAPACITY] = value
    initial = State(wrap(start + prefix), start, (EMPTY, EMPTY),
                    tuple(backing), fifo, 1, (Producer(), Producer()), Consumer())
    seen = set()
    stack = [initial]
    stats = dict(name=name, states=0, transitions=0, wrap_transitions=0,
                 safe_truncations=0, forget_transitions=0, failed_writer_cas=0)

    def push(state):
        stats["transitions"] += 1
        stack.append(state)

    while stack:
        state = stack.pop()
        if state in seen:
            continue
        seen.add(state)
        require(len(seen) <= 1_500_000, "model state budget", state)
        require(wrap(state.head - state.tail) == len(state.fifo) < CAPACITY,
                "modular head-tail equals bounded FIFO occupancy", state)

        for writer, p in enumerate(state.producers):
            if p.operation == len(sizes[writer]) or p.stage == WriterStage.FORGOTTEN:
                continue
            size = sizes[writer][p.operation]
            block = 1 + writer * 3 + p.operation
            byte_id = 1 + 4 * block
            # The separate queues store unique logical values for every byte of
            # every admitted write, independent of the physical backing array.
            if p.stage == WriterStage.LOAD:
                push(store_producer(state, writer, Producer(
                    p.operation, WriterStage.HOLD, state.head, state.tail)))
            elif p.stage == WriterStage.HOLD:
                available = CAPACITY - wrap(p.expected_head - p.expected_tail)
                if size >= available:
                    updated = state._replace(holds=put(state.holds, writer, EMPTY))
                    push(store_producer(updated, writer, Producer(p.operation + 1)))
                else:
                    updated = state._replace(holds=put(state.holds, writer, p.expected_head))
                    push(store_producer(updated, writer, p._replace(stage=WriterStage.CAS)))
            elif p.stage == WriterStage.CAS:
                if (p.expected_head, p.expected_tail) == (state.head, state.tail):
                    head = wrap(p.expected_head + size)
                    stats["wrap_transitions"] += int(head < state.head)
                    updated = state._replace(head=head,
                                             fifo=state.fifo + tuple(range(byte_id, byte_id + size)))
                    push(store_producer(updated, writer, p._replace(stage=WriterStage.COPY)))
                else:
                    stats["failed_writer_cas"] += 1
                    push(store_producer(state, writer, Producer(
                        p.operation, WriterStage.HOLD, state.head, state.tail)))
            elif p.stage == WriterStage.COPY:
                if can_forget and p.written == 0:
                    stats["forget_transitions"] += 1
                    push(store_producer(state, writer, p._replace(stage=WriterStage.FORGOTTEN)))
                if p.written == size:
                    updated = state._replace(holds=put(state.holds, writer, EMPTY),
                                             released=state.released | (1 << block))
                    push(store_producer(updated, writer, Producer(p.operation + 1)))
                else:
                    index = wrap(p.expected_head + p.written - state.tail)
                    value = byte_id + p.written
                    require(index < len(state.fifo) and state.fifo[index] == value,
                            "write targets its own outstanding reservation", state)
                    updated = state._replace(backing=put(
                        state.backing, (p.expected_head + p.written) % CAPACITY, value))
                    push(store_producer(updated, writer, p._replace(written=p.written + 1)))

        r = state.reader
        if r.transaction == reader_count:
            continue
        if r.stage == ReaderStage.LOAD:
            push(state._replace(reader=Consumer(r.transaction, ReaderStage.HOLD0,
                                                state.tail, wrap(state.head - state.tail))))
        elif r.stage in (ReaderStage.HOLD0, ReaderStage.HOLD1):
            require(state.tail == r.snapshot_tail, "tail fixed during hold scan", state)
            held = state.holds[int(r.stage) - 1]
            limit = r.limit if held == EMPTY else min(r.limit, wrap(held - r.snapshot_tail))
            if r.stage == ReaderStage.HOLD1:
                stats["safe_truncations"] += int(limit < wrap(state.head - state.tail))
                for i in range(limit):
                    value = state.fifo[i]
                    block = (value - 1) // 4
                    require(state.released & (1 << block),
                            "snapshot prefix contains only released reservations", state)
                    require(state.backing[(r.snapshot_tail + i) % CAPACITY] == value,
                            "snapshot prefix matches the FIFO byte oracle", state)
            push(state._replace(reader=r._replace(stage=ReaderStage(int(r.stage) + 1), limit=limit)))
        elif r.stage == ReaderStage.ADVANCE:
            require(state.tail == r.snapshot_tail, "tail fixed until cursor finish", state)
            if r.copied < r.limit:
                require(state.backing[(r.snapshot_tail + r.copied) % CAPACITY] == state.fifo[r.copied],
                        "delayed cursor still sees the correct byte", state)
                push(state._replace(reader=r._replace(copied=r.copied + 1)))
            # Cancelling versus beginning a finish are both choices here. The
            # copied prefix is the commit amount in the finish branch. Repeated
            # local commits do not change the shared state of the ring.
            push(state._replace(reader=Consumer(r.transaction + 1)))
            push(state._replace(reader=r._replace(stage=ReaderStage.FINISH, expected_head=state.head)))
        else:
            require(state.tail == r.snapshot_tail, "exclusive cursor owns the tail", state)
            if r.expected_head == state.head:
                push(state._replace(tail=wrap(r.snapshot_tail + r.copied), fifo=state.fifo[r.copied:],
                                    reader=Consumer(r.transaction + 1)))
            else:
                push(state._replace(reader=r._replace(expected_head=state.head)))

    stats["states"] = len(seen)
    return stats


if __name__ == "__main__":
    fixtures = [
        ("physical+sequence wrap and CAS contention", 30, 1, ((2, 1), (1, 2)), 3, False),
        ("zero-byte and forgotten reservations", 31, 0, ((0, 2), (1, 2)), 3, True),
        ("full return after competing reservations", 29, 2, ((1, 3), (0, 1)), 3, False),
    ]
    for fixture in fixtures:
        print(json.dumps(explore(*fixture)))
