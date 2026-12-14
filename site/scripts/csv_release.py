"""Publishable CSV copies and anonymous readback for qualified native crosswalk audits."""
import argparse
from collections import Counter
import csv
import gzip
import hashlib
import json
from pathlib import Path
import re
import shutil
import sys
import tempfile
from urllib.parse import quote
from urllib.request import urlopen


EXPORTS = {"class-correspondences.csv": "source_class", "correspondence-groups.csv": "group",
           "field-correspondences.csv": "row_kind"}


def file_sha256(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def stage_export(audit, version, name, stage, summary):
    plain = stage / f"{version}-{name}"
    packed = plain.with_suffix(".csv.gz")
    shutil.copyfile(audit / name, plain)
    with plain.open(encoding="utf-8", newline="") as source:
        reader = csv.reader(source, strict=True)
        headers = next(reader, [])
        if not headers or headers[0] != EXPORTS[name] or len(set(headers)) != len(headers):
            raise ValueError(f"{name} has unexpected headers")
        kinds = Counter()
        rows = 0
        for row in reader:
            if len(row) != len(headers):
                raise ValueError(f"{name} record {rows + 1} has {len(row)} columns, expected {len(headers)}")
            if headers[0] == "row_kind":
                kinds[row[0]] += 1
            rows += 1
    if name == "field-correspondences.csv":
        expected = Counter(mapping=summary["mapping_rows"], source_unlinked=summary["unlinked_attributes"],
                           source_excluded=summary["excluded_attributes"])
        if kinds != expected:
            raise ValueError(f"{plain.name} row kinds differ from its native summary")
    else:
        expected_rows = summary["groups"] if name == "correspondence-groups.csv" else len(summary["class_routes"]["rows"])
        if rows != expected_rows:
            raise ValueError(f"{plain.name} row count differs from its native summary")
    with plain.open("rb") as source, packed.open("xb") as destination:
        with gzip.GzipFile(filename="", fileobj=destination, mode="wb", mtime=0, compresslevel=5) as compressor:
            shutil.copyfileobj(source, compressor, 1024 * 1024)
    return {"version": version, "name": plain.name, "rows": rows, "row_kinds": dict(kinds),
            "headers": headers, "bytes": plain.stat().st_size, "sha256": file_sha256(plain),
            "gzip_bytes": packed.stat().st_size, "gzip_sha256": file_sha256(packed)}


def prepare_release(audits, commit, output):
    if not re.fullmatch(r"[a-f0-9]{40}", commit) or not audits:
        raise ValueError("Supply the complete native Git commit and at least one qualified audit")
    if output.exists() or output.is_symlink():
        raise FileExistsError(output)
    versions = {}
    for audit in audits:
        summary = json.loads((audit / "summary.json").read_bytes())
        version = summary["ocsf_version"]
        if not isinstance(version, str) or not re.fullmatch(r"[0-9]+(?:\.[0-9]+){2}(?:-[a-z0-9][a-z0-9.-]*)?", version):
            raise ValueError(f"Unexpected OCSF version in {audit}: {version!r}")
        if version in versions:
            raise ValueError(f"Duplicate OCSF audit version {version}")
        versions[version] = (audit, summary)
    csv.field_size_limit(sys.maxsize)
    with tempfile.TemporaryDirectory(dir=output.parent, prefix=".csv-release-") as scratch:
        stage = Path(scratch) / "release"
        stage.mkdir()
        records = []
        for version, (audit, summary) in sorted(versions.items()):
            for name in sorted(EXPORTS):
                records.append(stage_export(audit, version, name, stage, summary))
        manifest = {"native_commit": commit, "exports": records}
        (stage / "csv-manifest.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
        stage.rename(output)


def verify_downloads(manifest_path, release_url):
    qualified = manifest_path.read_bytes()
    manifest = json.loads(qualified)
    base = release_url.rstrip("/") + "/"
    with urlopen(base + "csv-manifest.json", timeout=60) as source:
        if source.read(len(qualified) + 1) != qualified:
            raise ValueError("Public CSV manifest differs from the qualified local manifest")
    for record in manifest["exports"]:
        for suffix, key in [("", "sha256"), (".gz", "gzip_sha256")]:
            name = record["name"] + suffix
            with urlopen(base + quote(name, safe=""), timeout=60) as source:
                digest = hashlib.file_digest(source, "sha256").hexdigest()
            if digest != record[key]:
                raise ValueError(f"Public digest differs for {name}")
            print(f"{digest}  {name}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="action", required=True)
    prepare = commands.add_parser("prepare", help="stage exact CSV files, deterministic gzip copies and a manifest")
    prepare.add_argument("--audit", type=Path, action="append", required=True)
    prepare.add_argument("--native-commit", required=True)
    prepare.add_argument("--output", type=Path, required=True, help="a new directory with an existing parent")
    verify = commands.add_parser("verify", help="download each public asset and check its qualified digest")
    verify.add_argument("--manifest", type=Path, required=True)
    verify.add_argument("--release-url", required=True, help="base download URL for the published release assets")
    args = parser.parse_args()
    if args.action == "prepare":
        prepare_release(args.audit, args.native_commit, args.output)
    else:
        verify_downloads(args.manifest, args.release_url)


if __name__ == "__main__":
    main()
