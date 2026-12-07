#!/usr/bin/env python3
"""Check every registered route against the exact upstream class activity enumeration."""
import argparse
import hashlib
from collections import Counter
from concurrent.futures import ThreadPoolExecutor
import json
from pathlib import Path
import subprocess
import sys


def inspect(cli, path):
    return json.loads(subprocess.check_output([cli, "inspect", path]))


def check_declaration(entry, spec, classes, version, pin):
    source = spec["source"]
    definition = classes[source["class"]]
    allowed = {int(key) for key in definition["attributes"]["activity_id"]["enum"]}
    declared = Counter(uid for route in spec["routes"] for uid in route["source_activities"])
    return {
        "id": entry["id"], "class": source["class"],
        "identity_matches": (spec["id"] == entry["id"] and source["class_uid"] == definition["uid"]
                             and source["version"] == version and source["nickel_sha256"] == pin),
        "missing": sorted(allowed - declared.keys()), "unexpected": sorted(declared.keys() - allowed),
        "duplicates": sorted(uid for uid, count in declared.items() if count > 1),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cli", required=True, help="ECSpect executable")
    parser.add_argument("--reference", type=Path, required=True, help="pinned OCSF Nickel reference")
    parser.add_argument("--registry", type=Path, required=True, help="directory containing manifest.ncl")
    parser.add_argument("--jobs", type=int, default=2)
    args = parser.parse_args()
    if args.jobs < 1:
        parser.error("--jobs must be positive")
    schema = inspect(args.cli, args.reference)
    pin = hashlib.sha256(args.reference.read_bytes()).hexdigest()
    entries = inspect(args.cli, args.registry / "manifest.ncl")["entries"]
    if not entries or len(entries) != len({entry["id"] for entry in entries}):
        raise ValueError("empty registry or repeated registration")

    def check(entry):
        spec = inspect(args.cli, args.registry / entry["file"])
        return check_declaration(entry, spec, schema["classes"], schema["version"], pin)

    with ThreadPoolExecutor(args.jobs) as pool:
        failures = [row for row in pool.map(check, entries)
                    if not row["identity_matches"] or row["missing"] or row["unexpected"] or row["duplicates"]]
    json.dump({"version": schema["version"], "reference_sha256": pin,
               "registrations": len(entries), "failures": failures}, sys.stdout, indent=2)
    print()
    return int(bool(failures))


if __name__ == "__main__":
    sys.exit(main())
