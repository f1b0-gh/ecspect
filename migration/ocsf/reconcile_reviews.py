#!/usr/bin/env python3
"""Check every mapping disposition against two sealed native audits of the same OCSF release."""
import argparse
import codecs
import csv
from collections import Counter
from dataclasses import dataclass, field
from decimal import Decimal
import hashlib
import json
from pathlib import Path
import subprocess
import tarfile

from check_routes import inspect


def digest_json(value):
    encoded = json.dumps(value, ensure_ascii=False, sort_keys=True, allow_nan=False, separators=(",", ":"))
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
    inventory_sha256: str = ""
    groups_sha256: str = ""
    classes_sha256: str = ""
    group_count: int = 0
    class_count: int = 0
    row_fingerprints: dict = field(default_factory=dict)


STRUCTURAL_COLUMNS = (
    "row_kind", "mapping_row_id", "ocsf_canonical", "ocsf_source_path", "ecspect_target", "target_type",
    "nickel_definitions_json", "group", "structural_status", "path_verified", "group_verified", "in_scope",
    "legacy_pin_status", "source_resolution_json", "target_context_json", "diagnostics_json",
    "semantic_equivalence", "source_attribute_json", "origin", "provenance_json", "delivery_in_scope",
    "exclusion_reason",
)
GROUP_COLUMNS = ("group", "audit", "pointer", "legacy_pin_status", "declaration_json", "ancestor_context",
                 "delivery_in_scope", "scope_status")
CLASS_COLUMNS = ("source_class", "target_definition", "target", "status", "source_activities",
                 "target_activities", "verified_declared_routes", "diagnostics", "conditions",
                 "complete_equivalence", "delivery_in_scope", "exclusion_reason")
CLASS_JSON = {"diagnostics", "conditions"}


def csv_rows(stream, columns):
    reader = csv.DictReader(codecs.getreader("utf-8")(stream), strict=True)
    require(reader.fieldnames and sorted(reader.fieldnames) == sorted(columns), "Unexpected CSV columns")
    for row in reader:
        require(None not in row and None not in row.values(), "Invalid CSV row width")
        yield row


def strict_record(pairs):
    record = dict(pairs)
    require(len(record) == len(pairs), "Duplicate JSON object key in audit")
    return record


def finite_float(token):
    value = float(token)
    require(Decimal(token) == Decimal(str(value)), f"Lossy JSON number in audit: {token}")
    return value


def hash_row(digest, row, columns, snapshot_pins):
    values = []
    for name in columns:
        cell = row[name]
        if name.endswith("_json") or name in CLASS_JSON:
            if not cell:
                values.append([])
                continue
            value = json.loads(cell, object_pairs_hook=strict_record, parse_float=finite_float)
            if name == "provenance_json" and isinstance(value, dict):
                # Native receipts bind the entire checkout, which may change between historical replays.
                for owner in (value, value.get("identity")):
                    if isinstance(owner, dict) and "catalogue_sha256" in owner:
                        pin = owner["catalogue_sha256"]
                        require(isinstance(pin, str), "Invalid native provenance snapshot pin")
                        snapshot_pins.add(pin)
                        owner["catalogue_sha256"] = "<authenticated input snapshot>"
            values.append([value])
        else:
            values.append(cell)
    encoded = json.dumps(values, ensure_ascii=False, sort_keys=True, allow_nan=False, separators=(",", ":")).encode()
    digest.update(encoded)
    digest.update(b"\n")
    return hashlib.sha256(encoded).digest()


def hash_table(stream, columns, snapshot_pins, fingerprints):
    digest = hashlib.sha256()
    for row in csv_rows(stream, columns):
        label = row[columns[0]]
        fingerprints.append((label, hash_row(digest, row, columns, snapshot_pins)))
    return digest.hexdigest()


def read_fields(stream, snapshot_pins, fingerprints, proof_targets):
    fields = {}
    structural = hashlib.sha256()
    exceptions = {"unlinked": set(), "excluded": set()}
    for row in csv_rows(stream, STRUCTURAL_COLUMNS):
        kind = row["row_kind"]
        label = f"{kind} {row['mapping_row_id'] or row['ocsf_canonical']}"
        fingerprints.append((label, hash_row(structural, row, STRUCTURAL_COLUMNS, snapshot_pins)))
        if kind == "mapping":
            ident = int(row["mapping_row_id"])
            require(ident not in fields, f"Duplicate audited mapping {ident}")
            status = "review_required"
            if row["delivery_in_scope"] == "false":
                status = "excluded"
            elif all(row[key] == "true" for key in ("in_scope", "group_verified", "path_verified")):
                status = "paths_verified"
            require(status == row["structural_status"], f"CSV proof flags disagree for mapping {ident}")
            fields[ident] = {"id": ident, "source": row["ocsf_source_path"], "target": row["ecspect_target"],
                             "group": row["group"], "status": status}
            if status == "paths_verified" and (row["group"], row["ecspect_target"]) in proof_targets:
                fields[ident]["proof"] = {key: json.loads(row[key]) for key in ("target_context_json", "provenance_json")}
        else:
            status = row["structural_status"]
            require(status in exceptions and kind == "source_" + status, f"Unknown CSV row kind: {kind}")
            path = row["ocsf_canonical"]
            require(path not in exceptions[status], f"Duplicate {kind} CSV row: {path}")
            exceptions[status].add(path)
    return fields, exceptions, structural.hexdigest()


def read_audit(path, expected_digest, version, proof_targets=()):
    """Stream the CSV and selected JSON members. Never unpack the full archive."""
    json_names = {"audit/inputs.json", "audit/summary.json", "audit/source_inventory.json",
                  "csv-verification.json", "seal.json"}
    members = {}
    csv_tables = {"audit/field-correspondences.csv": STRUCTURAL_COLUMNS,
                  "audit/correspondence-groups.csv": GROUP_COLUMNS, "audit/class-correspondences.csv": CLASS_COLUMNS}
    snapshot_pins = set()
    tables = {}
    fingerprints = {table: [] for table in csv_tables}
    fields, exceptions, structural_sha256 = {}, {}, ""
    with path.open("rb") as stream:
        require(hashlib.file_digest(stream, "sha256").hexdigest() == expected_digest,
                f"Archive hash differs: {path}")
        stream.seek(0)
        with tarfile.open(fileobj=stream, mode="r|gz") as archive:
            for member in archive:
                if member.name not in json_names | csv_tables.keys():
                    continue
                require(member.isfile() and member.name not in members,
                        f"Invalid or duplicate audit member: {member.name}")
                raw = archive.extractfile(member)
                if member.name in json_names:
                    members[member.name] = json.load(raw, object_pairs_hook=strict_record, parse_float=finite_float)
                else:
                    members[member.name] = True
                    previous = csv.field_size_limit(member.size)
                    try:
                        if member.name == "audit/field-correspondences.csv":
                            fields, exceptions, structural_sha256 = read_fields(raw, snapshot_pins, fingerprints[member.name], proof_targets)
                        else:
                            tables[member.name] = hash_table(raw, csv_tables[member.name], snapshot_pins, fingerprints[member.name])
                    finally:
                        csv.field_size_limit(previous)
    require(set(members) == json_names | csv_tables.keys(), "Incomplete audit archive")
    summary = members["audit/summary.json"]
    verified_csv = members["csv-verification.json"]
    source_hash = members["audit/inputs.json"]["sha256"]
    seal = members["seal.json"]["metadata"]
    require(snapshot_pins <= {source_hash}, "Native CSV provenance names a different input snapshot")
    require(seal["ocsf_version"] == summary["ocsf_version"] == verified_csv["ocsf_version"] == version
            and source_hash == verified_csv["input_snapshot_sha256"] == seal["catalogue_sha256"]
            and summary["ocsf_source"] == verified_csv["ocsf_source"]
            and verified_csv["all_cells_match"] is True, "Inconsistent audit, CSV or seal identity")
    inventory = index(members["audit/source_inventory.json"], "canonical")
    fingerprints["audit/source_inventory.json"] = [(name, bytes.fromhex(digest_json(row)))
                                                    for name, row in sorted(inventory.items())]
    audit = Audit(
        links={name: row["mapping_rows"] for name, row in inventory.items()},
        unlinked={name for name, row in inventory.items() if row["status"] == "unlinked"},
        excluded={name for name, row in inventory.items() if row["status"] == "excluded"},
        review={i: row for i, row in fields.items() if row["status"] == "review_required"},
        verified={i: row for i, row in fields.items() if row["status"] == "paths_verified"},
        source_commit=seal["source_commit"],
        structural_sha256=structural_sha256, inventory_sha256=digest_json(inventory),
        groups_sha256=tables["audit/correspondence-groups.csv"],
        classes_sha256=tables["audit/class-correspondences.csv"],
        group_count=len(fingerprints["audit/correspondence-groups.csv"]),
        class_count=len(fingerprints["audit/class-correspondences.csv"]), row_fingerprints=fingerprints,
    )
    counts = {"mapping_rows": len(fields), "source_attributes": len(inventory),
              "review_rows": len(audit.review), "verified_rows": len(audit.verified),
              "unlinked_attributes": len(audit.unlinked), "excluded_attributes": len(audit.excluded)}
    require(all(summary[key] == count for key, count in counts.items()), "Audit populations differ")
    require(verified_csv["groups"] == summary["groups"] == audit.group_count and
            verified_csv["class_routes"] == audit.class_count, "Class or group CSV population differs")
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


def amend_history(original, amendments, expected_digest):
    require(isinstance(amendments, list) and amendments, "Expected a nonempty historical decision amendment")
    require(digest_json(amendments) == expected_digest, "Evaluated amendment differs from its pinned digest")
    rows = index(original, "id")
    for ident, decision in index(amendments, "id").items():
        require(ident in rows and all(rows[ident][key] == decision[key] for key in ("source", "target", "group")),
                f"Amendment changes original historical identity: {ident}")
        rows[ident] = decision
    return list(rows.values())


def matches_proof(actual, required):
    if isinstance(required, dict):
        return bool(required) and isinstance(actual, dict) and all(
            key in actual and matches_proof(actual[key], value) for key, value in required.items())
    # JSON equality keeps booleans distinct from numbers and preserves exact array order.
    return digest_json(actual) == digest_json(required)


def target_rows(audit, canonical, target, declaration=None, proof=None):
    rows = (audit.verified.get(ident) for ident in audit.links.get(canonical, ()))
    return sorted(row["id"] for row in rows if row and row["target"] == target
                  and (declaration is None or row["group"] == "native:" + declaration)
                  and (proof is None or matches_proof(row.get("proof"), proof)))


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
                if "proof" in item:
                    proof = item["proof"]
                    require(isinstance(proof, dict) and isinstance(proof.get("target_context_json"), dict)
                            and proof.keys() <= {"target_context_json", "provenance_json"},
                            f"Invalid native row proof for historical row {ident}")
                matches = target_rows(after, item["canonical"], item["target"], item["declaration"], item.get("proof"))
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
    parser.add_argument("--amendments", type=Path, help="Nickel module of subsequently reviewed historical decisions")
    parser.add_argument("--amendments-sha256", help="SHA-256 of the canonically encoded evaluated amendments")
    args = parser.parse_args()
    require(bool(args.amendments) == bool(args.amendments_sha256), "Supply both amendment arguments together")
    root = args.root.resolve(strict=True)
    before, _, initial_reference = read_audit(args.baseline, args.baseline_sha256, args.version)
    snapshot = json.loads(subprocess.check_output([args.collector, "snapshot", root]))
    module = args.decisions.resolve(strict=True)
    require(module.relative_to(root).as_posix() in snapshot["files"], "Review module outside the audited catalogue")
    review = inspect(args.binary, module)
    history = review["historical"]
    amendment_receipt = None
    if args.amendments:
        path = args.amendments.resolve(strict=True)
        relative = path.relative_to(root).as_posix()
        amendments = inspect(args.binary, path)
        original = index(history, "id")
        history = amend_history(history, amendments, args.amendments_sha256)
        amendment_receipt = {"module": relative, "module_sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                             "evaluated_sha256": args.amendments_sha256, "original_decisions": [
                                 {"id": row["id"], "disposition": original[row["id"]]["disposition"],
                                  "decision_sha256": digest_json(original[row["id"]])}
                                 for row in sorted(amendments, key=lambda x: x["id"])]}
    proof_targets = {("native:" + item["declaration"], item["target"]) for decision in history
                     for item in decision.get("replacements", []) if "proof" in item}
    after, snapshot_id, reference = read_audit(args.audit, args.audit_sha256, args.version, proof_targets)
    ref_path = reference["path"]
    require(snapshot["sha256"] == snapshot_id, "Current Nickel catalogue differs from the audited snapshot")
    require(reference == initial_reference and snapshot["files"][ref_path] == reference["sha256"],
            "OCSF reference differs between decisions and audit")
    schema = inspect(args.binary, root / ref_path)
    require(schema["version"] == review["version"] == args.version, "OCSF review version differs")
    result = reconcile(root, schema, before, after, review["attributes"], history)
    if amendment_receipt:
        result["historical_review_amendment"] = amendment_receipt
    result.update(ocsf_version=args.version, reference=reference, catalogue_sha256=snapshot_id,
                  initial_source_commit=before.source_commit, source_commit=after.source_commit,
                  baseline_audit_sha256=args.baseline_sha256, audit_sha256=args.audit_sha256)
    args.output.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({key: result[key] for key in ("attribute_counts", "historical_counts")}))


if __name__ == "__main__":
    main()
