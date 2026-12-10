"""Measure DuckDB metadata access by stage and replay those reads on the warm local filesystem."""

from collections import Counter, defaultdict
import json
from math import ceil
import os
from pathlib import Path
import statistics
from time import perf_counter_ns, time_ns
from urllib.parse import unquote, urlsplit

from native_window import WindowReader


def replay(operations, repeats):
    """Time the same JSON/Avro opens, read lengths and offsets without Iceberg decoding."""
    samples = defaultdict(list)
    for _ in range(repeats):
        times = Counter()
        handles = defaultdict(list)
        try:
            for stage, path, op, size, offset in operations:
                start = perf_counter_ns()
                if op == "OPEN":
                    handles[path].append(os.open(path, os.O_RDONLY))
                elif op == "READ":
                    # A zero-byte DuckDB read encountered EOF. Request a byte at that offset.
                    result = os.pread(handles[path][-1], size or 1, offset)
                    if len(result) != size:
                        raise ValueError(f"Changed metadata while replaying {path}")
                elif op == "CLOSE":
                    os.close(handles[path].pop())
                times[stage] += perf_counter_ns() - start
        finally:
            for fds in handles.values():
                for fd in fds:
                    os.close(fd)
        for stage, elapsed in times.items():
            samples[stage].append(elapsed)
    return {stage: {"p50": round(statistics.median(ns) / 1000, 1),
                    "p95": round(sorted(ns)[ceil(0.95 * len(ns)) - 1] / 1000, 1)}
            for stage, ns in samples.items()}


def metadata_io(db, metadata, snapshot, start, end, repeats):
    reader = WindowReader(db, metadata, snapshot)
    reader.read(start, end)
    db.execute("CALL truncate_duckdb_logs()")
    db.execute("CALL enable_logging('FileSystem')")
    marks = []
    try:
        marks.append((time_ns() // 1000, "bind"))
        relation = reader.prepare(start, end)
        for prefix in ("", "repeat_"):
            marks.append((time_ns() // 1000, prefix + "submit"))
            with relation.to_arrow_reader() as stream:
                marks.append((time_ns() // 1000, prefix + "drain"))
                stream.read_all()
        marks.append((time_ns() // 1000, "done"))
    finally:
        db.execute("CALL disable_logging()")
    logs = db.execute("SELECT epoch_us(timestamp), message FROM duckdb_logs() "
                      "WHERE type = 'FileSystem' ORDER BY timestamp").fetchall()
    stages = {name: Counter() for _, name in marks[:-1]}
    operations = []
    for when, message in logs:
        record = json.loads(message)
        path = Path(unquote(urlsplit(record["path"]).path))
        if path.parent != metadata.parent or not (path == metadata or path.suffix == ".avro"):
            continue
        stage = next((name for (lo, name), (hi, _) in zip(marks, marks[1:]) if lo <= when < hi), None)
        if stage is None:
            continue
        kind = "json" if path == metadata else "avro"
        op = record["op"]
        size = int(record.get("bytes", 0))
        if op == "OPEN":
            stages[stage][f"{kind}_opens"] += 1
        elif op == "READ":
            stages[stage][f"{kind}_reads"] += 1
            stages[stage][f"{kind}_bytes"] += size
        elif op != "CLOSE":
            raise ValueError(f"Unexpected metadata operation: {record}")
        operations.append((stage, path, op, size, int(record.get("pos", 0))))
    if not operations:
        raise ValueError("DuckDB did not report metadata file access")
    return {"counts": stages, "local_replay_us": replay(operations, repeats)}
