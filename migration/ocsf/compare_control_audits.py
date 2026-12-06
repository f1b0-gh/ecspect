#!/usr/bin/env python3
"""Check that the previous OCSF selector reproduces its structural mapping decisions after an upgrade."""
import argparse
import json
from itertools import zip_longest
from pathlib import Path

from reconcile_reviews import CLASS_COLUMNS, GROUP_COLUMNS, STRUCTURAL_COLUMNS, read_audit, require


def compare(before, before_reference, after, after_reference):
    require(before_reference == after_reference, "Historical OCSF reference changed")
    for filename, attribute in (("field-correspondences.csv", "structural_sha256"),
                                ("source_inventory.json", "inventory_sha256"),
                                ("correspondence-groups.csv", "groups_sha256"),
                                ("class-correspondences.csv", "classes_sha256")):
        require(getattr(before, attribute) and getattr(after, attribute), f"Missing verified {filename} digest")
        if getattr(before, attribute) != getattr(after, attribute):
            table = f"audit/{filename}"
            for previous, candidate in zip_longest(before.row_fingerprints[table], after.row_fingerprints[table]):
                if previous != candidate:
                    old = previous[0] if previous else "<missing>"
                    new = candidate[0] if candidate else "<missing>"
                    label = old if old == new else f"{old} -> {new}"
                    raise ValueError(f"Historical {filename} differs at {label}")
            raise ValueError(f"Historical {filename} digest changed")
    return {
        "format": "ecspect.historical-control.v2",
        "reference": before_reference,
        "original_source_commit": before.source_commit,
        "repaired_source_commit": after.source_commit,
        "compared_source_attributes": len(after.links),
        "excluded_attributes": len(after.excluded),
        "unlinked_attributes": len(after.unlinked),
        "structurally_verified_mapping_rows": len(after.verified),
        "historical_review_rows": len(after.review),
        "mapping_csv_columns": list(STRUCTURAL_COLUMNS),
        "mapping_csv_columns_sha256": after.structural_sha256,
        "source_inventory_sha256": after.inventory_sha256,
        "compared_groups": after.group_count,
        "compared_class_routes": after.class_count,
        "group_csv_columns": list(GROUP_COLUMNS),
        "group_csv_columns_sha256": after.groups_sha256,
        "class_csv_columns": list(CLASS_COLUMNS),
        "class_csv_columns_sha256": after.classes_sha256,
        "encoding": ("Ordered CSV rows are compact UTF-8 JSON arrays followed by LF. A structured cell is "
                     "[] when blank and [value] when present. Objects use sorted keys. Arrays preserve order."),
        "snapshot_binding": ("provenance.catalogue_sha256 and provenance.identity.catalogue_sha256 "
                             "are verified against each sealed input before substitution."),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True)
    for name in ("baseline", "audit", "output"):
        parser.add_argument("--" + name, type=Path, required=True)
    for name in ("baseline-sha256", "audit-sha256"):
        parser.add_argument("--" + name, required=True)
    args = parser.parse_args()
    before, _, old_reference = read_audit(args.baseline, args.baseline_sha256, args.version)
    after, _, new_reference = read_audit(args.audit, args.audit_sha256, args.version)
    result = compare(before, old_reference, after, new_reference)
    result.update(ocsf_version=args.version, original_audit_sha256=args.baseline_sha256,
                  repaired_audit_sha256=args.audit_sha256)
    args.output.write_text(json.dumps(result, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
