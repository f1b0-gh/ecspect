#!/usr/bin/env python3
"""Seal raw fleet receipts and replay their original bytes for the native crosswalk."""
import argparse
from contextlib import closing
import gzip
import hashlib
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile


BODY_LIMIT = 1024 * 1024
RELEASES = {
    "1.9.0": ("correspondences/native", "b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee"),
    "1.10.0": ("correspondences/native/1.10.0", "0620a8d715ba9e55aadb16d7196b4669d8cfc8d3b448d2ef55576c02a315e697"),
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest_file(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read_json(path):
    return json.loads(path.read_bytes())


def require_bindings(actual, expected):
    for key, value in expected.items():
        require(actual.get(key) == value, f"source binding differs in {key}")


def grouped_preparation(identifiers):
    """Reuse class-specific validation plans within each bounded SDK process."""
    classes = {}
    seen = set()
    for identifier in identifiers:
        parts = identifier.split(".", 2)
        require(len(parts) == 3 and parts[0] == "ocsf" and parts[1] and parts[2]
                and identifier not in seen, "invalid or duplicate OCSF class binding")
        seen.add(identifier)
        classes.setdefault(parts[1], []).append(identifier)
    groups, remainder = [], []
    for bindings in classes.values():
        end = len(bindings) // 4 * 4
        groups.extend(bindings[index:index + 4] for index in range(0, end, 4))
        remainder.extend(bindings[end:])
    groups.extend(remainder[index:index + 4] for index in range(0, len(remainder), 4))
    return groups


def check_schedule(groups, files):
    flattened = [identifier for group in groups for identifier in group]
    require(all(0 < len(group) <= 4 for group in groups)
            and len(flattened) == len(files) and set(flattened) == set(files),
            "fleet plan has missing, repeated or unknown declarations")


def receipt_bodies(raw, ids):
    """Preserve exact SDK JSON including number spellings and member ordering."""
    require(0 < len(ids) <= 4 and len(set(ids)) == len(ids), "invalid batch identifiers")
    require(len(raw) <= len(ids) * (BODY_LIMIT + 1) + 2, "oversized batch response")
    data = raw.decode("utf-8").strip()
    require(data.startswith("["), "missing receipt array")
    remaining = data[1:].lstrip()
    decoder = json.JSONDecoder()
    for index, identifier in enumerate(ids):
        obj, end = decoder.raw_decode(remaining)
        body = remaining[:end].encode("utf-8")
        require(len(body) <= BODY_LIMIT and obj["identity"]["id"] == identifier,
                "unexpected receipt identifier or byte count")
        remaining = remaining[end:].lstrip()
        require(remaining.startswith("]" if index + 1 == len(ids) else ","), "wrong receipt count")
        remaining = remaining[1:].lstrip()
        yield obj["identity"], body
    require(not remaining, "trailing bytes in batch response")


def admit_batch(connection, directory, ordinal, ids, bindings, files, reference_pin):
    prefix = directory / f"{ordinal:06d}"
    receipt = read_json(prefix.with_suffix(".receipt.json"))
    require_bindings(receipt, dict(bindings, ordinal=ordinal, ids=ids, exit_code=0))
    require(all(isinstance(receipt.get(key), str) and receipt[key] for key in
                ("pod", "node", "node_uid", "provider_id")), "missing worker provenance")
    stdout = prefix.with_suffix(".json")
    require(stdout.stat().st_size <= len(ids) * (BODY_LIMIT + 1) + 2, "oversized worker response")
    raw = stdout.read_bytes()
    require(hashlib.sha256(raw).hexdigest() == receipt["stdout_sha256"]
            and digest_file(prefix.with_suffix(".stderr")) == receipt["stderr_sha256"],
            "worker output digest differs")
    for identity, body in receipt_bodies(raw, ids):
        identifier = identity["id"]
        require_bindings(identity, {"catalogue_sha256": bindings["catalogue_sha256"],
                                    "rule_sha256": files[identifier]})
        require_bindings(identity["source"], {"version": bindings["ocsf_version"],
                                              "nickel_sha256": reference_pin})
        connection.execute("INSERT INTO receipts VALUES (?, ?)",
                           (identifier, gzip.compress(body, compresslevel=1, mtime=0)))
    return receipt["provider_id"]


def seal(args):
    root, fleet = args.root.resolve(strict=True), args.fleet.resolve(strict=True)
    binary, collector = (p.resolve(strict=True) for p in (args.binary, args.collector))
    build = read_json(fleet / "build.json")
    version_dir = fleet / args.version
    plan = read_json(version_dir / "plan.json")
    reg, source_pin = RELEASES[args.version]
    require(digest_file(binary) == build["worker_sha256"], "worker binary differs from build")
    snapshot = json.loads(subprocess.check_output([collector, "snapshot", root]))
    registry_path = reg + "/manifest.ncl"
    inputs = snapshot["files"]
    require(inputs["reference/ocsf/" + args.version + ".ncl"] == source_pin,
            "root contains a different published reference")
    require(inputs[registry_path] == build["registry_sha256"][args.version],
            "versioned registry differs from build")
    bindings = {"source_commit": build["source_commit"], "worker_sha256": build["worker_sha256"],
                "catalogue_sha256": snapshot["sha256"], "ocsf_version": args.version}
    require(snapshot["sha256"] == build["catalogue_sha256"], "collector used different Nickel inputs")
    require_bindings(plan, dict(bindings, format_version=1, registry_sha256=inputs[registry_path], reference_sha256=source_pin))
    entries = json.loads(subprocess.check_output([binary, "inspect", root / registry_path]))["entries"]
    files = {entry["id"]: inputs[reg + "/" + entry["file"]] for entry in entries}
    require(len(files) == len(entries), "duplicate registry identifiers")
    groups = plan["groups"]
    check_schedule(groups, files)
    batches = version_dir / "batches"
    for suffix in (".json", ".stderr", ".receipt.json"):
        expected = {f"{i:06d}{suffix}" for i in range(len(groups))}
        actual = {p.name for p in batches.iterdir() if p.name[6:] == suffix}
        require(actual == expected, f"fleet batch population differs for {suffix}")
    args.ledger.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=args.ledger.parent, prefix=".seal-") as temp:
        staging = Path(temp) / "receipts.sqlite"
        providers = set()
        with closing(sqlite3.connect(staging)) as connection, connection:
            connection.execute("CREATE TABLE receipts (id TEXT PRIMARY KEY, body BLOB NOT NULL)")
            connection.execute("CREATE TABLE metadata (payload TEXT NOT NULL)")
            for ordinal, ids in enumerate(groups):
                providers.add(admit_batch(connection, batches, ordinal, ids,
                                          bindings, files, source_pin))
            meta = dict(bindings, root=str(root), binary=str(binary), batch_count=len(groups),
                        declarations=len(entries), providers=sorted(providers),
                        registry_sha256=inputs[registry_path], source_archive_sha256=build["source_archive_sha256"],
                        build_sha256=digest_file(fleet / "build.json"),
                        plan_sha256=digest_file(version_dir / "plan.json"))
            connection.execute("INSERT INTO metadata VALUES (?)", (json.dumps(meta),))
        os.link(staging, args.ledger)
    print(json.dumps(dict(metadata=meta, ledger_sha256=digest_file(args.ledger)), sort_keys=True))


def serve(arguments):
    ledger = Path(os.environ["ECSPECT_ORDERED_RECEIPTS"]).resolve(strict=True)
    with closing(sqlite3.connect(ledger.as_uri() + "?mode=ro&immutable=1", uri=True)) as connection:
        (raw,), = connection.execute("SELECT payload FROM metadata")
        meta = json.loads(raw)
        if arguments and arguments[0] == "inspect":
            os.execv(meta["binary"], [meta["binary"], *arguments])
        require(len(arguments) >= 3 and arguments[0] == "crosswalk-native-prepare-batch",
                "unexpected native worker request")
        require(str(Path(arguments[1]).resolve(strict=True)) == meta["root"], "receipt root differs")
        ids = arguments[2:]
        version = "1.9.0"
        if ids[:1] == ["--ocsf-version"]:
            require(len(ids) >= 3, "missing explicit release or native ids")
            version, ids = ids[1], ids[2:]
        require(version == meta["ocsf_version"], "receipt release differs")
        require(0 < len(ids) <= 4 and len(set(ids)) == len(ids), "invalid native worker identifiers")
        bodies = []
        for identifier in ids:
            row = connection.execute("SELECT body FROM receipts WHERE id = ?", (identifier,)).fetchone()
            require(row is not None, f"missing sealed receipt for {identifier}")
            body = gzip.decompress(row[0])
            require(len(body) <= BODY_LIMIT, "oversized sealed receipt")
            bodies.append(body)
        sys.stdout.buffer.write(b"[" + b",".join(bodies) + b"]\n")


def main():
    if len(sys.argv) > 1 and sys.argv[1] == "schedule":
        parser = argparse.ArgumentParser(description="Group declarations by source class for native preparation")
        parser.add_argument("version", choices=RELEASES)
        parser.add_argument("--root", type=Path, required=True)
        parser.add_argument("--binary", type=Path, required=True)
        args = parser.parse_args(sys.argv[2:])
        registry = args.root / RELEASES[args.version][0] / "manifest.ncl"
        entries = json.loads(subprocess.check_output([args.binary, "inspect", registry]))["entries"]
        print(json.dumps(grouped_preparation(entry["id"] for entry in entries)))
    elif len(sys.argv) > 1 and sys.argv[1] == "seal":
        parser = argparse.ArgumentParser(description=__doc__)
        parser.add_argument("version", choices=RELEASES)
        for option in ("root", "fleet", "binary", "collector", "ledger"):
            parser.add_argument("--" + option, type=Path, required=True)
        seal(parser.parse_args(sys.argv[2:]))
    else:
        serve(sys.argv[1:])


if __name__ == "__main__":
    main()
