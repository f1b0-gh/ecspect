"""Rehearse switching two local CLI/catalogue installations and restoring the control."""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import sys


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def validate(records, status, expected, binding):
    refused = sum(not rule["valid"] for rule in expected)
    if status != int(refused > 0) or len(records) != len(expected) + 1:
        raise ValueError(f"unexpected CLI status or record count: exit {status}, {len(records)} records")
    for line, (record, rule) in enumerate(zip(records, expected), start=1):
        actual = [(entry["diagnostic"]["code"], entry["diagnostic"]["path"])
                  for entry in record["report"]["diagnostics"]]
        wanted = [(entry["code"], entry["path"]) for entry in rule["diagnostics"]]
        if record["line"] != line or record["valid"] is not rule["valid"] or sorted(actual) != sorted(wanted):
            raise ValueError(f"canary or diagnostics differ at input line {line}")
    summary = records[-1]
    if (summary["complete"] is not True or summary["examined"] != len(expected)
            or summary["accepted"] != len(expected) - refused or summary["refused"] != refused
            or (summary["release"]["id"], summary["configuration"]["id"], summary["selection"]) != binding):
        raise ValueError("canary summary or selected release contract differs")


def write(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n")


def installation(values):
    binary, catalogue, release, dataset, selection = values
    return {"cli": str(Path(binary).resolve(strict=True)), "cli_sha256": digest(Path(binary)),
            "root": str(Path(catalogue).resolve(strict=True)), "release": release,
            "dataset": dataset, "selection": selection}


def switch_and_check(output, step, name, events, expected):
    pending = output / "next"
    pending.symlink_to(f"{name}.installation.json")
    pending.replace(output / "active")
    installation = json.loads((output / "active").read_bytes())
    binary = Path(installation["cli"])
    if digest(binary) != installation["cli_sha256"]:
        raise ValueError("installed CLI changed after selection")
    binding = tuple(installation[k] for k in ("release", "dataset", "selection"))
    args = [binary, "check-data", installation["root"], *binding, events]
    result = output / f"{step}.ndjson"
    with result.open("wb") as out, (output / f"{step}.stderr").open("wb") as err:
        status = subprocess.run(args, stdout=out, stderr=err).returncode
    records = [json.loads(line) for line in result.read_bytes().splitlines()]
    validate(records, status, expected, binding)
    summary = records[-1]
    return {"exit_code": status, "accepted": summary["accepted"], "refused": summary["refused"],
            "release": summary["release"], "configuration": summary["configuration"],
            "stdout_sha256": digest(result)}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for side in ("control", "candidate"):
        parser.add_argument("--" + side, nargs=5, required=True,
                            metavar=("CLI", "ROOT", "RELEASE_ID", "DATASET_ID", "SELECTION_ID"))
    parser.add_argument("--events", type=Path, required=True)
    parser.add_argument("--expect", type=Path, required=True, help="ordered expected validity and diagnostics per line")
    parser.add_argument("--output", type=Path, required=True, help="new directory for the private rehearsal and receipts")
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(mode=0o700)
    receipt = {"status": "incomplete", "steps": {}}
    try:
        for name in ("control", "candidate"):
            write(output / f"{name}.installation.json", installation(getattr(args, name)))
        expected = json.loads(args.expect.read_bytes())
        if not isinstance(expected, list) or not expected:
            raise ValueError("at least one expected event required")
        events = args.events.resolve(strict=True)
        receipt.update(events_sha256=digest(events), expectations_sha256=digest(args.expect))
        def check(step, name):
            receipt["steps"][step] = switch_and_check(output, step, name, events, expected)
        check("before", "control")
        try:
            check("candidate", "candidate")
        finally:
            check("restored", "control")
        if receipt["steps"]["before"] != receipt["steps"]["restored"] or digest(events) != receipt["events_sha256"]:
            raise ValueError("control receipts or input bytes changed after rollback")
        receipt["status"] = "passed"
    except (OSError, ValueError, KeyError, TypeError) as error:
        receipt.update(status="failed", error=str(error))
        print(error, file=sys.stderr)
    finally:
        write(output / "receipt.json", receipt)
    return int(receipt["status"] != "passed")


if __name__ == "__main__":
    sys.exit(main())
