#!/usr/bin/env python3
"""Read the actual native risk columns independently of the ECSpect SDK."""
import argparse
import hashlib
import json
from pathlib import Path

import pyarrow
import pyarrow.parquet as parquet


def verify(path):
    reader = parquet.ParquetFile(path)
    root = "event.value.ecspect.value.security_control.value."
    columns = {
        "reported_risk_score.value.value": ("INT64", [16777216, 16777217, -(2**63), 2**63 - 1, None]),
        "reported_risk_score_decimal.value": ("BYTE_ARRAY", [None] * 4 + ["18446744073709551617"]),
        "risk_details.value": ("BYTE_ARRAY", ["case 🦀"] * 5),
    }
    schema = {reader.schema.column(i).path: reader.schema.column(i) for i in range(len(reader.schema))}
    result = {}
    if reader.metadata.num_rows != 5:
        raise ValueError("unexpected physical row count")
    for suffix, (kind, expected) in columns.items():
        name = root + suffix
        if schema[name].physical_type != kind:
            raise ValueError(f"physical type differs for {name}")
        values = reader.read(columns=[name]).to_pylist()
        for key in name.split("."):
            values = [value[key] if value is not None else None for value in values]
        if values != expected:
            raise ValueError(f"physical values differ for {name}")
        result[name] = {"physical_type": kind, "values": values}
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    return {"pyarrow": pyarrow.__version__, "sha256": digest, "rows": reader.metadata.num_rows, "columns": result}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("file", type=Path)
    print(json.dumps(verify(parser.parse_args().file), ensure_ascii=False))
