"""Summarize whole-owner exclusions from qualified field correspondence CSVs."""
import argparse
from collections import Counter, defaultdict
import csv
import gzip
import hashlib
import io
import json
from pathlib import Path
import sys


def summarize(directory, asset):
    name = asset["name"]
    path = directory / name
    opener = open
    if not path.is_file():
        path = directory / (name + ".gz")
        opener = gzip.open
    with opener(path, "rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    if digest != asset["sha256"]:
        raise ValueError(f"{name} differs from its release manifest")

    owners = defaultdict(set)
    mapped = defaultdict(set)
    examples = []
    kinds = Counter()
    with opener(path, "rb") as source, io.TextIOWrapper(source, encoding="utf-8", newline="") as stream:
        reader = csv.DictReader(stream, strict=True)
        for row in reader:
            kinds[row["row_kind"]] += 1
            if row["row_kind"] == "mapping" and row["delivery_in_scope"] == "true" and row["ecspect_target"]:
                if (row["ocsf_source_path"] == "class:authentication.src_endpoint.ip"
                        and row["ecspect_target"] == "source.ip" and row["structural_status"] == "paths_verified"
                        and row["path_verified"] == "true" and row["semantic_equivalence"] == "not_certified"):
                    examples.append(int(row["mapping_row_id"]))
                owner, separator, attribute = row["ocsf_canonical"].partition(".attributes.")
                group, _, name = owner.partition(".")
                if separator and attribute and name and group in {"classes", "objects"}:
                    mapped[f"{group}/{name}"].add(attribute)
            if row["exclusion_reason"] != "unmanned_systems_class_or_exclusive_object":
                continue
            if row["row_kind"] != "source_excluded":
                # Historical mapping and declaration rows have independent provenance.
                continue
            owner, separator, field = row["ocsf_canonical"].partition(".attributes.")
            group, _, owner_name = owner.partition(".")
            if (not separator or not field or group not in {"classes", "objects"} or not owner_name
                    or row["delivery_in_scope"] != "false" or row["ecspect_target"]):
                raise ValueError(f"Invalid whole-owner exclusion {row['ocsf_canonical']}")
            fields = owners[f"{group}/{owner_name}"]
            if field in fields:
                raise ValueError(f"Repeated source exclusion {row['ocsf_canonical']}")
            fields.add(field)
    if sum(kinds.values()) != asset["rows"] or dict(kinds) != asset["row_kinds"]:
        raise ValueError(f"CSV populations differ for {path.name}")
    return {"authentication_ip_example": min(examples, default=None), "field_csv_sha256": digest, "owners": {key: len(rows) for key, rows in sorted(owners.items())},
            "mapped_attributes": {key: len(fields) for key, fields in sorted(mapped.items())}}


def main():
    csv.field_size_limit(sys.maxsize)
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--manifest", type=Path, required=True)
    parser.add_argument("--exports", type=Path, required=True)
    parser.add_argument("--versions", nargs=2, required=True)
    args = parser.parse_args()
    manifest = json.loads(args.manifest.read_bytes())
    releases = {}
    for version in args.versions:
        asset, = (item for item in manifest["exports"] if item["version"] == version
                  and item["name"] == version + "-field-correspondences.csv")
        releases[version] = summarize(args.exports, asset)
    print(json.dumps({"format_version": 2, "native_commit": manifest["native_commit"],
                      "releases": releases}, indent=2, sort_keys=True))


if __name__ == "__main__":
    main()
