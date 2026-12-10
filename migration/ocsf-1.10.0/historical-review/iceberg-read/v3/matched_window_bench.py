"""Measure full native SDK event delivery for a selective predicate on process.pid."""

from math import ceil
from statistics import median
from time import perf_counter_ns

import pyarrow as pa
import pyarrow.compute as pc

from native_window import WindowReader
from v3_interop import row_bag


def compare(db, metadata, snapshot, start, end, rows, repeats):
    reader = WindowReader(db, metadata, snapshot)
    schema = reader.prepare(start, end).limit(0).to_arrow_table().schema
    path = ("process", "value", "pid", "value", "value")
    field = schema.field(path[0])
    for name in path[1:]:
        field = field.type.field(name)
    if not pa.types.is_integer(field.type):
        raise ValueError(f"Expected the SDK integer PID, got {field.type}")

    def mask(values):
        return pc.equal(pc.bit_wise_and(values, 127), 0)

    def eager():
        table = reader.read(start, end)
        pid = table[path[0]]
        for name in path[1:]:
            pid = pc.struct_field(pid, name)
        return table.filter(mask(pid))

    def projected():
        return reader.read_matched(start, end, {"pid": tuple(path)}, lambda batch: mask(batch["pid"]))

    methods = {"full": eager, "projected": projected}
    expected = eager()
    bag = row_bag(expected.to_pylist())
    expected_rows = (rows + 127) // 128
    if expected.num_rows != expected_rows:
        raise ValueError("Unexpected count for the fixture's sequential PIDs")
    samples = {key: [] for key in methods}
    for i in range(-1, repeats):
        for key in (("full", "projected") if i % 2 == 0 else ("projected", "full")):
            before = perf_counter_ns()
            actual = methods[key]()
            ns = perf_counter_ns() - before
            if actual.schema != expected.schema or row_bag(actual.to_pylist()) != bag:
                raise ValueError("Result differs from the full-width Iceberg read")
            if i >= 0:
                samples[key].append(ns / 1e6)
    return {"field_path": path, "input_rows": rows, "matched_rows": expected_rows,
            "repeats": repeats, "ms": {k: {"p50": round(median(v), 3),
            "p95": round(sorted(v)[ceil(.95 * len(v))-1], 3)} for k, v in samples.items()}}
