#!/usr/bin/env python3
"""Check every mapping disposition against two sealed native audits of the same OCSF release."""
import argparse
import codecs
import csv
from collections import Counter
from dataclasses import dataclass
import hashlib
import json
from pathlib import Path
import subprocess
import tarfile

from check_routes import inspect


def digest_json(value):
    encoded = json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    return hashlib.sha256(encoded.encode()).hexdigest()


def require(condition, message):
    if not condition:
        raise ValueError(message)


def index(rows, key):
    result = {}
    for row in rows:
        identity = row[key]
        require(identity not in result, f"Duplicate {key}: {identity}")
        result[identity] = row
    return result


@dataclass
class Audit:
    links: dict
    unlinked: set
    excluded: set
    review: dict
    verified: dict
    source_commit: str = ""
    structural_sha256: str = ""


STRUCTURAL_COLUMNS = (
    "mapping_row_id", "ocsf_canonical", "ocsf_source_path", "ecspect_target", "target_type", "group",
    "structural_status", "path_verified", "group_verified", "in_scope", "delivery_in_scope",
    "legacy_pin_status", "origin", "exclusion_reason",
)


def read_fields(stream):
    fields = {}
    structural = hashlib.sha256()
    exceptions = {"unlinked": set(), "excluded": set()}
    for row in csv.DictReader(codecs.getreader("utf-8")(stream), strict=True):
        kind = row["row_kind"]
        if kind == "mapping":
            ident = int(row["mapping_row_id"])
            require(ident not in fields, f"Duplicate audited mapping {ident}")
            status = "review_required"
            if row["delivery_in_scope"] == "false":
                status = "excluded"
            elif all(row[key] == "true" for key in ("in_scope", "group_verified", "path_verified")):
                status = "paths_verified"
            require(status == row["structural_status"], f"CSV proof flags disagree for mapping {ident}")
            values = [row[name] for name in STRUCTURAL_COLUMNS]
            structural.update(json.dumps(values, ensure_ascii=False, separators=(",", ":")).encode())
            structural.update(b"\n")
            fields[ident] = {"id": ident, "source": row["ocsf_source_path"], "target": row["ecspect_target"],
                             "group": row["group"], "status": status}
        else:
            status = row["structural_status"]
            require(status in exceptions and kind == "source_" + status, f"Unknown CSV row kind: {kind}")
            path = row["ocsf_canonical"]
            require(path not in exceptions[status], f"Duplicate {kind} CSV row: {path}")
            exceptions[status].add(path)
    return fields, exceptions, structural.hexdigest()


def read_audit(path, expected_digest, version):
    """Stream the CSV and selected JSON members. Never unpack the full archive."""
    json_names = {"audit/inputs.json", "audit/summary.json", "audit/source_inventory.json",
                  "csv-verification.json", "seal.json"}
    members = {}
    fields, exceptions, structural_sha256 = {}, {}, ""
    with path.open("rb") as stream:
        require(hashlib.file_digest(stream, "sha256").hexdigest() == expected_digest,
                f"Archive hash differs: {path}")
        stream.seek(0)
        with tarfile.open(fileobj=stream, mode="r|gz") as archive:
            for member in archive:
                if member.name not in json_names | {"audit/field-correspondences.csv"}:
                    continue
                require(member.isfile() and member.name not in members,
                        f"Invalid or duplicate audit member: {member.name}")
                raw = archive.extractfile(member)
                if member.name in json_names:
                    members[member.name] = json.load(raw)
                else:
                    members[member.name] = True
                    previous = csv.field_size_limit(member.size)
                    try:
                        fields, exceptions, structural_sha256 = read_fields(raw)
                    finally:
                        csv.field_size_limit(previous)
    require(set(members) == json_names | {"audit/field-correspondences.csv"}, "Incomplete audit archive")
    summary = members["audit/summary.json"]
    verified_csv = members["csv-verification.json"]
    source_hash = members["audit/inputs.json"]["sha256"]
    seal = members["seal.json"]["metadata"]
    require(seal["ocsf_version"] == summary["ocsf_version"] == verified_csv["ocsf_version"] == version
            and source_hash == verified_csv["input_snapshot_sha256"] == seal["catalogue_sha256"]
            and verified_csv["all_cells_match"] is True, "Inconsistent audit, CSV or seal identity")
    inventory = index(members["audit/source_inventory.json"], "canonical")
    audit = Audit(
        links={name: row["mapping_rows"] for name, row in inventory.items()},
        unlinked={name for name, row in inventory.items() if row["status"] == "unlinked"},
        excluded={name for name, row in inventory.items() if row["status"] == "excluded"},
        review={i: row for i, row in fields.items() if row["status"] == "review_required"},
        verified={i: row for i, row in fields.items() if row["status"] == "paths_verified"},
        source_commit=seal["source_commit"],
        structural_sha256=structural_sha256,
    )
    counts = {"mapping_rows": len(fields), "source_attributes": len(inventory),
              "review_rows": len(audit.review), "verified_rows": len(audit.verified),
              "unlinked_attributes": len(audit.unlinked), "excluded_attributes": len(audit.excluded)}
    require(all(summary[key] == count for key, count in counts.items()), "Audit populations differ")
    require(set(verified_csv["unlinked"]) == audit.unlinked == exceptions["unlinked"]
            and audit.excluded == exceptions["excluded"], "CSV and inventory disagree on source exceptions")
    return audit, source_hash, summary["ocsf_source"]


def check_explanation(root, decision):
    for key in ("reason", "alternative"):
        require(isinstance(decision[key], str) and decision[key].strip(), f"Missing {key}: {decision}")
    evidence = decision["evidence"]
    require(isinstance(evidence, list) and evidence, f"Missing evidence: {decision}")
    for link in evidence:
        path = Path(link.split("#", 1)[0])
        require(not path.is_absolute() and ".." not in path.parts and (root / path).is_file(),
                f"Missing repo-relative evidence: {link}")


def target_rows(audit, canonical, target, declaration=None):
    rows = (audit.verified.get(ident) for ident in audit.links.get(canonical, ()))
    return sorted(row["id"] for row in rows if row and row["target"] == target
                  and (declaration is None or row["group"] == "native:" + declaration))


def reconcile(root, schema, before, after, attributes, historical):
    decisions = index(attributes, "canonical")
    old_rows = index(historical, "id")
    require(decisions.keys() == before.unlinked, "Decisions differ from initial unlinked population")
    require(old_rows.keys() == before.review.keys(), "Decisions differ from initial historical review population")
    require(after.review.keys() <= before.review.keys(), "New mapping row entered review")
    require(after.excluded == before.excluded and after.links.keys() == before.links.keys(),
            "Delivery scope or source population changed")
    checked = []
    for path, decision in sorted(decisions.items()):
        check_explanation(root, decision)
        kind, owner, section, field = path.split(".")
        require(kind in {"classes", "objects"} and section == "attributes", f"Invalid canonical {path}")
        descriptor = schema[kind][owner]["attributes"][field]
        require(digest_json(descriptor) == decision["definition_sha256"], f"OCSF definition differs: {path}")
        disposition = decision["disposition"]
        targets = decision["targets"]
        require(isinstance(targets, list) and len(targets) == len(set(targets)), f"Invalid targets: {path}")
        proofs = set()
        if disposition == "mapped":
            require(targets and path not in after.unlinked, f"Missing audited mapping: {path}")
            for target in targets:
                matches = target_rows(after, path, target)
                require(matches, f"No verified {path} → {target} row on this source occurrence")
                proofs.update(matches)
        else:
            require(disposition == "accepted_source_only" and not targets and path in after.unlinked,
                    f"Invalid source-only disposition: {path}")
        checked.append({**decision, "audited_status": "unlinked" if path in after.unlinked else "paths_verified",
                        "verified_row_ids": sorted(proofs)})
    require(after.unlinked == {d["canonical"] for d in checked if d["disposition"] == "accepted_source_only"},
            "Unreviewed source attributes remain")
    checked_history = []
    for ident, decision in sorted(old_rows.items()):
        check_explanation(root, decision)
        current = after.review.get(ident) or after.verified.get(ident)
        require(current and all(decision[k] == before.review[ident][k] == current[k]
                                for k in ("source", "target", "group")), f"Historical identity changed: {ident}")
        disposition = decision["disposition"]
        replacements = decision.get("replacements", [])
        proofs = set()
        if disposition == "mapped":
            require(replacements or ident in after.verified, f"No replacement or reverified row: {ident}")
            for item in replacements:
                matches = target_rows(after, item["canonical"], item["target"], item["declaration"])
                require(matches, f"Unsupported replacement for historical row {ident}: {item}")
                proofs.update(matches)
            if ident in after.verified:
                proofs.add(ident)
        else:
            require(disposition == "accepted_historical_only" and not replacements and ident in after.review,
                    f"Invalid historical-only disposition: {ident}")
        checked_history.append({**decision, "original_row_status": "review_required" if ident in after.review
                                else "paths_verified", "verified_row_ids": sorted(proofs)})
    coverage = {}
    for label, audit in (("initial", before), ("repaired", after)):
        in_scope = len(audit.links) - len(audit.excluded)
        coverage[label] = {"in_scope_attributes": in_scope, "linked_attributes": in_scope - len(audit.unlinked),
                           "unlinked_attributes": len(audit.unlinked), "excluded_attributes": len(audit.excluded),
                           "verified_mapping_rows": len(audit.verified), "review_rows": len(audit.review)}
    return {"coverage": coverage, "semantic_equivalence": "not_certified",
            "attribute_counts": dict(Counter(d["disposition"] for d in checked)),
            "historical_counts": dict(Counter(d["disposition"] for d in checked_history)),
            "attributes": checked, "historical": checked_history}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("root", "binary", "collector", "baseline", "audit", "decisions", "output"):
        parser.add_argument("--" + name, type=Path, required=True)
    for name in ("version", "baseline-sha256", "audit-sha256"):
        parser.add_argument("--" + name, required=True)
    args = parser.parse_args()
    root = args.root.resolve(strict=True)
    before, _, initial_reference = read_audit(args.baseline, args.baseline_sha256, args.version)
    after, snapshot_id, reference = read_audit(args.audit, args.audit_sha256, args.version)
    snapshot = json.loads(subprocess.check_output([args.collector, "snapshot", root]))
    ref_path = reference["path"]
    require(snapshot["sha256"] == snapshot_id, "Current Nickel catalogue differs from the audited snapshot")
    require(reference == initial_reference and snapshot["files"][ref_path] == reference["sha256"],
            "OCSF reference differs between decisions and audit")
    module = args.decisions.resolve(strict=True)
    require(module.relative_to(root).as_posix() in snapshot["files"], "Review module outside the audited catalogue")
    schema = inspect(args.binary, root / ref_path)
    review = inspect(args.binary, module)
    require(schema["version"] == review["version"] == args.version, "OCSF review version differs")
    result = reconcile(root, schema, before, after, review["attributes"], review["historical"])
    result.update(ocsf_version=args.version, reference=reference, catalogue_sha256=snapshot_id,
                  initial_source_commit=before.source_commit, source_commit=after.source_commit,
                  baseline_audit_sha256=args.baseline_sha256, audit_sha256=args.audit_sha256)
    args.output.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({key: result[key] for key in ("attribute_counts", "historical_counts")}))


if __name__ == "__main__":
    main()
