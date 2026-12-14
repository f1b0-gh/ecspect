#!/usr/bin/env python3
"""Check all original OCSF 1.9 historical decisions against a sealed native publication."""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import sys
import tarfile
from collections import Counter, defaultdict

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "ocsf"))
from check_routes import inspect
from reconcile_reviews import GROUP_COLUMNS, STRUCTURAL_COLUMNS, check_explanation, csv_rows, digest_json, read_audit, require

VERSION = "1.9.0"
REFERENCE = "b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee"
BASELINE = "6acec3c351bce798e605867edce3103a13b50ccc89eddd7f0f9fb6169ddff130"
BASELINE_COMMIT = "12276e4c3ba20dab9fe6f2188ae31ea0d8baa87f"
IDENTITY = ("id", "source", "target", "group")
FIELDS = ("canonical", "source", "target", "declaration")


def subset(actual, expected):
    if isinstance(expected, dict):
        return isinstance(actual, dict) and all(key in actual and subset(actual[key], value) for key, value in expected.items())
    return type(actual) is type(expected) and actual == expected


def reference_attribute(reference, canonical):
    kind, owner, member_key, field = canonical.split(".")
    require(kind in ("classes", "objects", "profiles") and member_key == "attributes", f"Unknown attribute {canonical}")
    return reference[kind][owner]["attributes"][field]


def native_row(cell):
    return {"id": int(cell["mapping_row_id"]), "canonical": cell["ocsf_canonical"],
            "source": cell["ocsf_source_path"], "target": cell["ecspect_target"], "group": cell["group"],
            "target_type": cell["target_type"], "target_context_json": json.loads(cell["target_context_json"]),
            "provenance_json": json.loads(cell["provenance_json"]), "source_resolution_json": json.loads(cell["source_resolution_json"])}


def check_native(row, proof, schema, registry, catalogue):
    identity = row["provenance_json"]["identity"]
    source = identity["source"]
    require(source["version"] == VERSION and source["nickel_sha256"] == REFERENCE and
            identity["catalogue_sha256"] == catalogue and identity["rule_sha256"] == proof["rule_sha256"],
            f"Wrong source or native rule for {row['id']}")
    require(row["group"] == "native:" + proof["declaration"] and identity["id"] == proof["declaration"] and
            row["provenance_json"]["declaration"] == "correspondences/native/" + registry[identity["id"]] and
            row["source"].split(".", 1)[0] == "class:" + source["class"] and
            schema["classes"][source["class"]]["uid"] == source["class_uid"], f"Wrong source owner for {row['id']}")
    require(row["source_resolution_json"]["canonical"] == row["canonical"] and
            digest_json(reference_attribute(schema, row["canonical"])) == proof["definition_sha256"] and
            row["target_type"] == proof["target_type"] and subset(row, proof.get("proof", {})),
            f"Wrong source definition, target type or branch for {row['id']}")
    return {"mapping_row_id": row["id"], "source": row["source"], "canonical": row["canonical"], "target": row["target"],
            "target_type": row["target_type"], "declaration": identity["id"], "rule_sha256": identity["rule_sha256"]}


def check_open_branches(source_path, target_path, row_id, missing):
    # Both dotted object members and array traversal use the same anchored OCSF ownership path.
    segments = source_path.replace("[]", "").split(".")
    for length in range(1, len(segments) + 1):
        owner = ".".join(segments[:length])
        for ident, gap in missing.get(owner, []):
            if gap["target"] == "*" or gap["target"] == target_path and length == len(segments):
                raise ValueError(f"Native row {row_id} now addresses the open branch of {ident}; review it")


def table(archive, name, columns):
    member = archive.getmember("audit/" + name)
    previous = csv.field_size_limit(member.size)
    try:
        with archive.extractfile(member) as stream:
            yield from csv_rows(stream, columns)
    finally:
        csv.field_size_limit(previous)


def check_target_definitions(binary, root, decisions):
    authority = inspect(binary, HERE / "open-targets.ncl")
    paths = {path for decision in decisions for gap in decision["missing"] for path in gap["target_paths"]}
    require(paths == set(authority), "Open target authority coverage differs from the policy")
    reference = root / "reference/ecs/9.5.0.ncl"
    require(hashlib.sha256(reference.read_bytes()).hexdigest() ==
            "fe250de0f87704194034424ba166e012ca523e5f6b4752f71e330bbc53161019", "Wrong ECS reference")
    ecs = inspect(binary, reference)["fields"]
    modules = {}
    for path, target in authority.items():
        kind = target["authority"]
        if kind == "native_audit_container":
            require(path in ("entity.target", "user") and target["type"] == "object", f"Unexpected native container {path}")
            continue
        name = Path(target["module"])
        require(not name.is_absolute() and ".." not in name.parts and name.parts[:2] == ("catalogue", "objects"),
                f"Invalid target definition location for {path}")
        if name not in modules:
            modules[name] = inspect(binary, root / name)
        obj = modules[name]
        if kind == "ecs_field":
            require(path in obj["ecs_fields"]["target"], f"Missing target role for {path}")
            item = ecs[path]
            type_name = item["kind"]
        else:
            require(kind == "nickel_object", f"Unknown target authority for {path}")
            fields = [field for field in obj["fields"] if field["path"] == path]
            require(len(fields) == 1, f"Missing or ambiguous target member {path}")
            item = fields[0]
            type_name = item["type"]
        require(digest_json(item) == target["definition_sha256"] and type_name == target["type"],
                f"Target definition or type changed for {path}")
    return authority


def historical_extracts(directory):
    originals = json.loads((directory / "1.9.0.json").read_text())
    with (directory / "1.9.0.csv").open("rb") as stream:
        cells = {int(row["mapping_row_id"]): row for row in csv_rows(stream, STRUCTURAL_COLUMNS)}
    seen = set()
    for row in originals:
        ident = row["id"]
        require(ident not in seen and ident in cells, f"Original row duplicated or missing: {ident}")
        seen.add(ident)
        cell = cells[ident]
        require((row["source"], row["target"], row["group"], row["target_type"] or "", row["canonical"]) ==
                (cell["ocsf_source_path"], cell["ecspect_target"], cell["group"], cell["target_type"], cell["ocsf_canonical"])
                and row["origin"] == cell["origin"] == "legacy_import"
                and row["legacy_pin_status"] == cell["legacy_pin_status"] == "verified"
                and row["legacy_source_version"] == VERSION and row["semantic_equivalence"] == cell["semantic_equivalence"]
                and cell["structural_status"] == "review_required", f"Historical extracts disagree for {ident}")
        for key in ("path_verified", "group_verified", "in_scope", "delivery_in_scope"):
            require(cell[key] == str(row[key]).lower(), f"Historical scope flag differs for {ident}")
    require(seen == set(cells) == set(range(11855, 11897)), "Original CSV or field extract is incomplete")
    return cells


def validate_policy(decisions, historical, root):
    ids = [row["id"] for row in decisions]
    require(sorted(ids) == list(range(11855, 11897)) and set(ids) == set(historical), "Expected all 42 unique review rows")
    for record in decisions:
        ident = record["id"]
        require(all(record[key] == historical[ident][key] for key in IDENTITY), f"Historical identity differs for {ident}")
        check_explanation(root, record)
        disposition = record["disposition"]
        require(disposition in ("mapped", "accepted_historical_only", "missing_binding"), f"Invalid disposition for {ident}")
        require(disposition != "mapped" or bool(record["replacements"]), f"Mapped row lacks proof: {ident}")
        require(disposition != "missing_binding" or bool(record["missing"]), f"Missing binding lacks a source and owner: {ident}")
        require(disposition != "accepted_historical_only" or not record["missing"] and not record["replacements"],
                f"Historical-only row carries a known binding: {ident}")


def verify(path, expected, commit, policy, schema, registry, root, targets):
    audit, catalogue, source = read_audit(path, expected, VERSION)
    require(audit.source_commit == commit and source["sha256"] == REFERENCE and
            source["path"] == "reference/ocsf/1.9.0.ncl", "Wrong release publication")
    decisions = policy["decisions"]
    validate_policy(decisions, audit.review, root)
    groups = {r["group"]: r["group_sha256"] for r in decisions}
    wanted = defaultdict(list)
    missing = defaultdict(list)
    for decision in decisions:
        for index, proof in enumerate(decision["replacements"]):
            wanted[tuple(proof[key] for key in FIELDS)].append((decision["id"], index, proof))
        for gap in decision["missing"]:
            for canonical in gap["source_attributes"]:
                require(digest_json(reference_attribute(schema, canonical)) == gap["source_attributes"][canonical],
                        f"Missing source definition changed for {decision['id']}: {canonical}")
            missing[gap["source"]].append((decision["id"], gap))
    original_cells = historical_extracts(HERE)
    seen_originals = set()
    containers = {path for path, rule in targets.items() if rule["authority"] == "native_audit_container"}
    seen_containers = set()
    found = defaultdict(dict)
    seen_groups = set()
    with tarfile.open(path, "r:gz") as archive:
        for group in table(archive, "correspondence-groups.csv", GROUP_COLUMNS):
            name = group["group"]
            if name in groups:
                require(name not in seen_groups and digest_json(json.loads(group["declaration_json"])) == groups[name],
                        f"Original group declaration changed: {name}")
                seen_groups.add(name)
        for cell in table(archive, "field-correspondences.csv", STRUCTURAL_COLUMNS):
            if cell["origin"] == "legacy_import" and cell["mapping_row_id"]:
                ident = int(cell["mapping_row_id"])
                if ident in original_cells:
                    require(ident not in seen_originals and cell == original_cells[ident],
                            f"Original historical CSV row changed: {ident}")
                    seen_originals.add(ident)
            if cell["origin"] != "native_nickel" or cell["structural_status"] != "paths_verified":
                continue
            if cell["ecspect_target"] in containers and cell["target_type"] == "object":
                seen_containers.add(cell["ecspect_target"])
            path_key = cell["ocsf_source_path"]
            check_open_branches(path_key, cell["ecspect_target"], cell["mapping_row_id"], missing)
            key = (cell["ocsf_canonical"], path_key, cell["ecspect_target"], cell["group"].removeprefix("native:"))
            for ident, index, proof in wanted.get(key, []):
                row = native_row(cell)
                require(index not in found[ident] and row["id"] in audit.links[row["canonical"]],
                        f"Duplicate or inventory-unlinked mapping for {ident}")
                found[ident][index] = check_native(row, proof, schema, registry, catalogue)
    require(seen_containers == containers, "Open target container is absent from the audited native objects")
    require(seen_originals == set(original_cells), "Original historical CSV rows missing from publication")
    require(set(groups) == seen_groups, "Original group evidence incomplete")
    result = []
    for decision in decisions:
        ident = decision["id"]
        require(len(found[ident]) == len(decision["replacements"]), f"Missing alternate evidence for {ident}")
        result.append({**{k: decision[k] for k in IDENTITY}, "disposition": decision["disposition"],
                       "native": [found[ident][i] for i in sorted(found[ident])],
                       "open_branches": [{"source": g["source"], "target_paths": g["target_paths"]} for g in decision["missing"]]})
    return {"archive_sha256": expected, "source_commit": audit.source_commit, "catalogue_sha256": catalogue,
            "reference_sha256": REFERENCE, "historical_groups": len(groups), "decisions": result,
            "counts": dict(sorted(Counter(r["disposition"] for r in result).items())),
            "native_structural_sha256": audit.structural_sha256}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", required=True, type=Path)
    parser.add_argument("--root", type=Path, default=HERE.parents[2])
    parser.add_argument("--baseline", required=True, type=Path)
    parser.add_argument("--candidate", type=Path)
    parser.add_argument("--candidate-sha256")
    parser.add_argument("--candidate-commit")
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    require(bool(args.candidate) == bool(args.candidate_sha256) == bool(args.candidate_commit),
            "Candidate requires both a trusted archive SHA-256 and source commit")
    root = args.root.resolve()
    reference = root / "reference/ocsf/1.9.0.ncl"
    require(hashlib.sha256(reference.read_bytes()).hexdigest() == REFERENCE, "Wrong 1.9 reference on disk")
    schema = inspect(args.binary, reference)
    registry = {r["id"]: r["file"] for r in inspect(args.binary, root / "correspondences/native/manifest.ncl")["entries"]}
    policy = inspect(args.binary, HERE / "policy.ncl")
    require(policy["version"] == schema["version"] == VERSION and policy["reference_sha256"] == REFERENCE, "Wrong review version")
    targets = check_target_definitions(args.binary, root, policy["decisions"])
    output = {"version": VERSION, "open_target_authorities": targets, "policy_sha256": hashlib.sha256((HERE / "policy.ncl").read_bytes()).hexdigest(),
              "baseline": verify(args.baseline, BASELINE, BASELINE_COMMIT, policy, schema, registry, root, targets)}
    if args.candidate:
        output["candidate"] = verify(args.candidate, args.candidate_sha256, args.candidate_commit, policy, schema, registry, root, targets)
    args.output.write_text(json.dumps(output, indent=2, ensure_ascii=False) + "\n")


if __name__ == "__main__":
    main()
