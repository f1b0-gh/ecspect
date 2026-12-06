#!/usr/bin/env python3
"""Check that the previous OCSF selector reproduces its structural mapping decisions after an upgrade."""
import argparse
import json
from pathlib import Path

from reconcile_reviews import STRUCTURAL_COLUMNS, read_audit, require


def compare(before, before_reference, after, after_reference):
    require(before_reference == after_reference, "Historical OCSF reference changed")
    require(before.links == after.links, "Historical canonical-to-row identities changed")
    require(before.unlinked == after.unlinked and before.excluded == after.excluded,
            "Historical delivery scope or source coverage changed")
    require(before.review == after.review and before.verified == after.verified,
            "Historical structural status, source, target or group changed")
    require(before.structural_sha256 == after.structural_sha256, "Historical mapping CSV columns changed")
    return {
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
