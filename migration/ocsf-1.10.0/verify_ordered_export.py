#!/usr/bin/env python3
"""Read native audit CSV with Python's independent CSV parser and compare all cells."""
import argparse
from contextlib import contextmanager
import csv
import json
from pathlib import Path
import subprocess


@contextmanager
def open_csv_rows(path):
    """Read trusted audit exports whose structured cells can exceed 128 KiB."""
    limit = csv.field_size_limit()
    with path.open(encoding="utf-8", newline="") as stream:
        try:
            csv.field_size_limit(max(limit, path.stat().st_size))
            yield csv.DictReader(stream, strict=True)
        finally:
            csv.field_size_limit(limit)


def read_csv(path):
    with open_csv_rows(path) as reader:
        rows = list(reader)
    if any(None in row or any(v is None for v in row.values()) for row in rows):
        raise ValueError("CSV row width mismatch")
    return rows


def scalar(value):
    if value is None:
        return ""
    if isinstance(value, str):
        return value
    return json.dumps(value, ensure_ascii=False, separators=(",", ":"), sort_keys=True)


def same_cell(actual, expected):
    value = json.loads(actual) if isinstance(expected, (dict, list)) else actual
    wanted = expected if isinstance(expected, (dict, list)) else scalar(expected)
    if value != wanted:
        raise ValueError("CSV value differs from audited source")


FIELD_COLUMNS = {
    "mapping_row_id": "id", "ocsf_canonical": "canonical", "ocsf_source_path": "source",
    "ecspect_target": "target", "target_type": "target_type", "nickel_definitions_json": "nickel_definitions",
    "group": "group", "path_verified": "path_verified", "group_verified": "group_verified",
    "in_scope": "in_scope", "legacy_pin_status": "legacy_pin_status", "source_resolution_json": "source_resolution",
    "target_context_json": "target_context", "diagnostics_json": "diagnostics", "origin": "origin",
    "provenance_json": "provenance", "delivery_in_scope": "delivery_in_scope", "exclusion_reason": "exclusion_reason",
}
CLASS_COLUMNS = (
    "source_class", "target_definition", "target", "status", "source_activities", "target_activities",
    "verified_declared_routes", "diagnostics", "conditions", "complete_equivalence",
    "delivery_in_scope", "exclusion_reason",
)


def check_row(actual, expected):
    if set(actual) != set(expected):
        raise ValueError(f"CSV columns differ: {sorted(set(actual) ^ set(expected))}")
    for column, value in expected.items():
        try:
            same_cell(actual[column], value)
        except ValueError as error:
            raise ValueError(f"CSV cell differs from source in {column}") from error


def check_scoped_exports(audit, nickel):
    """Reconcile the current scope-aware CSVs with their source reports and declarations."""
    def load(name):
        return json.loads((audit / f"{name}.json").read_bytes())

    source = load("fields")
    exceptions = [row for row in load("source_inventory") if row["status"] in {"unlinked", "excluded"}]
    fields = read_csv(audit / "field-correspondences.csv")
    if len(fields) != len(source) + len(exceptions):
        raise ValueError("Field CSV population differs from the mapping and source reports")
    scope = {}
    for row, actual in zip(source, fields):
        retained = row["delivery_in_scope"]
        scope[row["group"]] = scope.get(row["group"], False) or retained
        if not retained:
            status = "excluded"
        elif all(row.get(key) is True for key in ("path_verified", "group_verified", "in_scope")):
            status = "paths_verified"
        else:
            status = "review_required"
        expected = {column: row.get(key) for column, key in FIELD_COLUMNS.items()}
        expected.update(row_kind="mapping", structural_status=status, semantic_equivalence="not_certified",
                        source_attribute_json=None)
        check_row(actual, expected)
    for row, actual in zip(exceptions, fields[len(source):], strict=True):
        expected = dict.fromkeys(FIELD_COLUMNS)
        expected.update(
            row_kind=f"source_{row['status']}", ocsf_canonical=row["canonical"], structural_status=row["status"],
            semantic_equivalence="not_certified", source_attribute_json=row,
            delivery_in_scope=row["delivery_in_scope"], exclusion_reason=row.get("exclusion_reason"),
        )
        check_row(actual, expected)

    routes = load("class_routes")["rows"]
    for row, actual in zip(routes, read_csv(audit / "class-correspondences.csv"), strict=True):
        check_row(actual, {column: row.get(column) for column in CLASS_COLUMNS})

    index, audits = nickel("groups"), nickel("audits")
    native = load("native_correspondences")
    declared = {}
    for name, row in sorted(index.items()):
        pointer = row["pointer"]
        if pointer and not pointer.startswith("/"):
            raise ValueError(f"Invalid Nickel audit pointer for {name}")
        declaration = audits[row["audit"]]
        for token in pointer.split("/")[1:]:
            key = token.replace("~1", "/").replace("~0", "~")
            declaration = declaration[int(key)] if isinstance(declaration, list) else declaration[key]
        declared[name] = dict(audit=row["audit"], pointer=pointer, legacy_pin_status=row["pin_status"],
                              declaration_json=declaration,
                              ancestor_context="consult full audit in correspondences/audits.ncl")
    for row in native:
        name = row["id"]
        if name in declared:
            raise ValueError(f"Duplicate CSV declaration for {name}")
        declared[name] = dict(audit=row["path"], pointer="", legacy_pin_status="not_applicable_native",
                              declaration_json=row["declaration"], ancestor_context="standalone native Nickel declaration")
    statuses = {None: "unreferenced", True: "retained", False: "excluded"}
    group_rows = read_csv(audit / "correspondence-groups.csv")
    for (name, declaration), actual in zip(declared.items(), group_rows, strict=True):
        retained = scope.get(name)
        check_row(actual, dict(declaration, group=name, delivery_in_scope=retained, scope_status=statuses[retained]))
    summary = load("summary")
    counts = {
        "mapping_rows": len(source), "groups": len(declared),
        "unlinked_attributes": sum(row["status"] == "unlinked" for row in exceptions),
        "excluded_attributes": sum(row["status"] == "excluded" for row in exceptions),
    }
    if counts != {key: summary[key] for key in counts}:
        raise ValueError("CSV population differs from the audit summary")
    return dict(counts, class_routes=len(routes), all_cells_match=True)


def reconcile_scope(path, summary):
    """Recount canonical source attributes from verified CSV rows and their inheritance chains."""
    linked, inherited, unlinked, excluded = set(), set(), set(), set()
    with open_csv_rows(path) as rows:
        for row in rows:
            canonical = row["ocsf_canonical"]
            state = (row["row_kind"], row["structural_status"], row["delivery_in_scope"])
            if state == ("mapping", "paths_verified", "true"):
                linked.add(canonical)
                resolution = json.loads(row["source_resolution_json"] or "{}") or {}
                inherited.update(attribute["canonical"] for attribute in resolution.get("inherited_attributes", []))
            elif state == ("source_unlinked", "unlinked", "true"):
                unlinked.add(canonical)
            elif state == ("source_excluded", "excluded", "false"):
                excluded.add(canonical)
    linked.update(inherited - excluded)
    if linked & unlinked or linked & excluded or unlinked & excluded:
        raise ValueError("CSV source attribute statuses overlap")
    counts = {
        "linked_attributes": len(linked), "unlinked_attributes": len(unlinked),
        "excluded_attributes": len(excluded), "in_scope_attributes": len(linked | unlinked),
        "source_attributes": len(linked | unlinked | excluded),
    }
    if counts != {key: summary[key] for key in counts}:
        raise ValueError(f"CSV scope counts differ from the CLI summary: {counts}")
    return sorted(unlinked)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("audit", "root", "binary", "collector"):
        parser.add_argument("--" + name, type=Path, required=True)
    args = parser.parse_args()
    root = args.root.resolve(strict=True)
    audit = args.audit.resolve(strict=True)
    source = json.loads((audit / "inputs.json").read_bytes())
    summary = json.loads((audit / "summary.json").read_bytes())

    def check_inputs():
        captured = json.loads(subprocess.check_output([args.collector, "snapshot", root]))
        if captured != source:
            raise ValueError("CSV audit differs from current Nickel snapshot")

    def nickel(name):
        return json.loads(subprocess.check_output([args.binary, "inspect", root / "correspondences" / (name + ".ncl")]))

    check_inputs()
    result = check_scoped_exports(audit, nickel)
    unlinked = reconcile_scope(audit / "field-correspondences.csv", summary)
    check_inputs()
    result.update(input_snapshot_sha256=source["sha256"], ocsf_version=summary["ocsf_version"],
                  ocsf_source=summary["ocsf_source"], unlinked=unlinked)
    print(json.dumps(result, sort_keys=True))


if __name__ == "__main__":
    main()
