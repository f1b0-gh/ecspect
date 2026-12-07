#!/usr/bin/env python3
"""Extract exact reviewed CSV records and their audited JSON rows from the frozen audit."""
import argparse
import csv
import hashlib
import io
import json
from pathlib import Path
import tarfile


ARCHIVES = {
    "1.9.0": ("6acec3c351bce798e605867edce3103a13b50ccc89eddd7f0f9fb6169ddff130", 42),
    "1.10.0": ("6ffd63c2e0fdb6e50fb8041b3d9246988cd6a4746e6db82f7be16672a40a79ec", 66),
}


def json_rows(stream):
    decoder = json.JSONDecoder()
    buffer = ""
    started = False
    ended = False
    while chunk := stream.read(1024 * 1024):
        buffer += chunk
        position = 0
        while position < len(buffer):
            token = buffer[position]
            if token.isspace() or token == ",":
                position += 1
                continue
            if not started and token == "[":
                started = True
                position += 1
                continue
            if started and token == "]":
                ended = True
                position += 1
                continue
            if not started or ended:
                raise ValueError("unexpected token outside the field array")
            try:
                row, end = decoder.raw_decode(buffer, position)
            except json.JSONDecodeError:
                break
            yield row
            position = end
        buffer = buffer[position:]
    if buffer or not ended:
        raise ValueError("truncated audit fields")


class CsvLines:
    def __init__(self, stream):
        self.stream = stream
        self.lines = []

    def __iter__(self):
        return self

    def __next__(self):
        line = next(self.stream)
        self.lines.append(line)
        return line

    def record(self):
        raw = "".join(self.lines)
        self.lines.clear()
        return raw


def replacement_ids(decisions):
    marker = "migration/ocsf-1.10.0/historical-review/verified-native-rows.json#/"
    return {
        int(path.removeprefix(marker))
        for decision in json.loads(decisions.read_text())
        for path in decision["evidence"]
        if path.startswith(marker)
    }


def check_archive(archive, version):
    with archive.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != ARCHIVES[version][0]:
            raise ValueError(f"{version} archive differs from the frozen publication")


def compare_control(archive, reviewed):
    check_archive(archive, "1.9.0")
    selected = {row["id"]: row for row in reviewed}
    control = {}
    with tarfile.open(archive, "r:gz") as tar:
        with io.TextIOWrapper(tar.extractfile("audit/fields.json")) as data:
            for row in json_rows(data):
                row_id = row["id"]
                if row_id not in selected:
                    continue
                other = selected[row_id]
                if row_id in control or any(row[key] != other[key] for key in ("source", "target", "group")):
                    raise ValueError(f"1.9 and 1.10 historical identity differs for {row_id}")
                control[row_id] = {key: row[key] for key in (
                    "id", "canonical", "source_resolution", "path_verified", "group_verified", "diagnostics",
                )}
    if set(control) != set(selected) or sum(not row["path_verified"] for row in control.values()) != 42:
        raise ValueError("1.9 control does not account for the original 42 and the 24 changed rows")
    return control


def extract(archive, version, output, decisions=None, control_archive=None):
    if version != "1.10.0" and (decisions or control_archive):
        raise ValueError("the reviewed replacements and control comparison apply to the 1.10 audit")
    requested = replacement_ids(decisions) if decisions else set()
    native_csv = {}
    _, count = ARCHIVES[version]
    check_archive(archive, version)
    with tarfile.open(archive, "r:gz") as tar:
        csv.field_size_limit(tar.getmember("audit/field-correspondences.csv").size)
        with io.TextIOWrapper(tar.extractfile("audit/field-correspondences.csv"), newline="") as data:
            lines = CsvLines(data)
            reader = csv.reader(lines, strict=True)
            header = next(reader)
            selected = [lines.record()]
            ids = {}
            for values in reader:
                raw = lines.record()
                r = dict(zip(header, values, strict=True))
                if r["row_kind"] != "mapping":
                    continue
                row_id = int(r["mapping_row_id"])
                if row_id in requested:
                    if row_id in native_csv or r["structural_status"] != "paths_verified":
                        raise ValueError(f"duplicate or unverified native row {row_id}")
                    native_csv[row_id] = r
                if r["structural_status"] == "review_required":
                    if row_id in ids:
                        raise ValueError("duplicate reviewed mapping")
                    ids[row_id] = r
                    selected.append(raw)
        with io.TextIOWrapper(tar.extractfile("audit/fields.json")) as data:
            rows = []
            native = {}
            for r in json_rows(data):
                row_id = r["id"]
                if row_id in ids:
                    rows.append(r)
                if row_id in requested:
                    csv_row = native_csv[row_id]
                    if (row_id in native or r["origin"] != "native_nickel" or r["diagnostics"]
                            or not all(r[k] for k in ("path_verified", "group_verified", "delivery_in_scope", "in_scope"))
                            or r["source"] != csv_row["ocsf_source_path"]
                            or r["target"] != csv_row["ecspect_target"] or r["group"] != csv_row["group"]):
                        raise ValueError(f"native path evidence mismatch for {row_id}")
                    native[row_id] = {k: r[k] for k in (
                        "id", "canonical", "source", "target", "group", "source_resolution", "target_type",
                        "nickel_definitions", "path_verified", "group_verified", "semantic_equivalence", "provenance",
                    )}
            if set(native) != requested or set(native_csv) != requested:
                raise ValueError("native replacement ID set differs between the policy, CSV and JSON")
        summary = json.load(tar.extractfile("audit/summary.json"))
    if len(rows) != len(ids) or len(ids) != count or summary["review_rows"] != count or summary["ocsf_version"] != version:
        raise ValueError("independent CSV and JSON census differs")
    for r in rows:
        csv_row = ids[r["id"]]
        if r["source"] != csv_row["ocsf_source_path"] or r["target"] != csv_row["ecspect_target"] or r["group"] != csv_row["group"]:
            raise ValueError("JSON and CSV row identities differ")
    control = compare_control(control_archive, rows) if control_archive else None
    output.mkdir(parents=True, exist_ok=True)
    if control:
        (output / "control-1.9.0.json").write_text(json.dumps(control, indent=2, ensure_ascii=False) + "\n")
    (output / f"{version}.json").write_text(json.dumps(rows, indent=2, ensure_ascii=False) + "\n")
    (output / f"{version}.csv").write_bytes("".join(selected).encode())
    if decisions:
        (output / "verified-native-rows.json").write_text(json.dumps(native, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("archive", type=Path)
    parser.add_argument("version", choices=ARCHIVES)
    parser.add_argument("output", type=Path)
    parser.add_argument("--decisions", type=Path, help="compiled historical.ncl JSON to select frozen replacement evidence")
    parser.add_argument("--control-archive", type=Path, help="frozen 1.9 audit for comparison on the same row identities")
    args = parser.parse_args()
    extract(args.archive, args.version, args.output, args.decisions, args.control_archive)
