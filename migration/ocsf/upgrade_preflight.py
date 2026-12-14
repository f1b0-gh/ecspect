"""Verify the staged inputs for a registered OCSF upgrade before scheduling website builds."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tempfile

from compare_releases import file_hash, resolve_release
from deprecations import deprecation_report
from schema_diff import read_schema, unique_object, write_comparison


def load(path):
    return json.loads(path.read_bytes(), object_pairs_hook=unique_object)


def require(condition, message):
    if not condition:
        raise ValueError(message)


def checked_file(path, expected):
    digest = file_hash(path)
    require(digest == expected, f"SHA-256 differs for {path}")
    return digest


def verify_tree(expected, staged):
    names = {path.name for path in expected.iterdir()}
    actual = {path.name for path in staged.iterdir()}
    require(names == actual, f"{staged}: comparison inventory differs: {sorted(names ^ actual)}")
    for name in sorted(names):
        checked_file(staged / name, file_hash(expected / name))


def check_scope(schema, fixture, compiled_hash, policy_hash):
    require(fixture["compiled_sha256"] == compiled_hash and fixture["scope_policy_sha256"] == policy_hash,
            "Delivery scope fixture differs from the release or its policy")
    excluded = fixture["excluded_deprecated_owners"]
    for owner, witness in excluded.items():
        group, name = owner.split("/", 1)
        require(group in ("classes", "objects") and name in schema[group], f"Unknown scope owner {owner}")
        classes = witness["classes"]
        require(classes and sorted({schema["classes"][item]["category"] for item in classes})
                == sorted(witness["categories"]), f"Invalid scope categories for {owner}")
    return len(excluded)


def check_packages(report, versions):
    releases = report["maintained_regressions"]["releases"]
    result = {}
    for version in versions:
        row = releases[version]
        require(row["ocsf_version"] == version and row["event_validation_without_sources"] is True
                and row["acquisition_removed_before_replay"] is True and row["crossed_pin_refused"]
                and re.fullmatch(r"[a-f0-9]{64}", row["composition_fingerprint"]),
                f"Missing custom package verification for {version}")
        result[version] = row["composition_fingerprint"]
    return result


def check_observables(fixtures, version, report):
    pins = load(fixtures / "qualification.json")
    require(version == pins["ocsf_version"], "Observable fixtures belong to a different control release")
    for name, key in [("cases.json.gz", "input_sha256"), ("expected.ndjson.gz", "output_sha256")]:
        with gzip.open(fixtures / name, "rb") as stream:
            digest = hashlib.file_digest(stream, "sha256").hexdigest()
        require(digest == pins[key], f"Observable fixture differs: {name}")
    total = pins["total_records"]
    require(total > 0 and report["cases_per_release"] == total and report["differences"] == 0
            and report["diagnostics"] == 0 and pins["tested"] == pins["declared"] == report["registry_recipes"],
            "Observable replay counts or diagnostics differ")
    require(report["before"]["source_commit"] == pins["source"], "Different observable control commit")
    for side in ("before", "after"):
        arm = report[side]
        require(arm["cases"] == total and arm["equal_bytes"] is True and arm["differences"] == []
                and arm["input_sha256"] == pins["input_sha256"] and arm["output_sha256"] == pins["output_sha256"]
                and re.fullmatch(r"[0-9a-f]{40}", arm["source_commit"]), f"Observable {side} replay differs")
    return {"cases_per_release": total, "recipes": report["registry_recipes"], "output_sha256": pins["output_sha256"],
            "source_commits": [report[side]["source_commit"] for side in ("before", "after")]}


def check_comparison(schemas, directory, scratch):
    expected = scratch / "comparison"
    changes = write_comparison(*schemas, expected)
    verify_tree(expected, directory / "comparison")
    deprecations = deprecation_report(*schemas)
    require(load(directory / "deprecations.json") == deprecations, f"Deprecations differ in {directory}")
    return changes, deprecations


def check_extensions(run, receipt, base_schemas, scratch):
    if not any(receipt[side].get("extensions") for side in ("before", "after")):
        return None
    schemas = []
    inputs = []
    for side, base in zip(("before", "after"), base_schemas, strict=True):
        arm = receipt[side]
        inputs.append([ext["json_sha256"] for ext in arm.get("extensions", [])])
        schema = base
        if arm.get("extensions"):
            path = run / f"{side}.combined.json"
            checked_file(path, arm["combined_sha256"])
            schema = read_schema(path)
            require(schema["version"] == base["version"], f"Wrong {side} extension version")
            expected = scratch / side
            write_comparison(base, schema, expected)
            verify_tree(expected, run / f"{side}-extension-changes")
        schemas.append(schema)
    expected = scratch / "combined"
    manifest = write_comparison(*schemas, expected)
    verify_tree(expected, run / "combined-comparison")
    lifecycle = deprecation_report(*schemas)
    require(load(run / "combined-deprecations.json") == lifecycle and receipt["combined_deprecations"] == lifecycle["summary"]
            and receipt["combined_changes"] == manifest["total"], "Combined extension comparison differs")
    return {"input_digests_by_release": inputs, "changes": manifest["total"], "deprecations": lifecycle["summary"]}


def verify(args, scratch):
    versions = [args.before[0], args.after[0]]
    registry = load(args.root / "site/ocsf-comparisons.json")
    matches = [p for p in registry["pairs"] if [p["from_version"], p["to_version"]] == versions]
    require(registry["format_version"] == 1 and len(matches) == 1, f"Expected one registered release pair {versions}")
    pair = matches[0]
    require(re.fullmatch(r"[A-Za-z0-9][A-Za-z0-9._-]*", pair["directory"]), "Invalid pair directory")
    directory = args.root / "migration" / pair["directory"]
    run = args.upstream_evidence
    receipt = load(run / "receipt.json")
    require(receipt["format_version"] == 1 and receipt["status"] == "passed" and receipt["compatibility_exit"] == 0,
            "Upstream compatibility run is incomplete")
    pins = load(directory / "ocsf-versions.json")
    checked_file(run / "upstream-compatibility.log", pins["compatibility_log_sha256"])
    checked_file(run / "upstream.patch", receipt["patch_sha256"])
    scope_file = directory / "deprecation-scope.json"
    checked_file(scope_file, pair["deprecation_scope_sha256"])
    scope = load(scope_file)
    fixture_files = [scope_file, directory / "historical-compatibility.json"]
    schemas = []
    releases = []
    for side, (version, ref), audit_name in zip(("before", "after"), (args.before, args.after),
            ("historical-compatibility.json", "mapping-review.json"), strict=True):
        pin = pins["releases"][version]
        release = resolve_release(args.repo, version, ref)
        arm = receipt[side]
        require(arm["version"] == version and release["commit"] == arm["commit"] == pin["commit"],
                f"Wrong upstream commit for {version}")
        source = load(directory / audit_name)["reference"]
        require(source["path"] == f"reference/ocsf/{version}.ncl" and source["sha256"] == pin["nickel_sha256"],
                f"Native reference differs for {version}")
        checked_file(args.root / source["path"], pin["nickel_sha256"])
        policy = Path(source["scope_path"])
        require(policy.parent == Path("crates/ecspect-core/reference"), "Unexpected scope policy path")
        checked_file(args.root / policy, source["scope_sha256"])
        fixture_files.append(args.root / policy)
        compiled = run / f"{side}.compiled.json"
        checked_file(compiled, pin["compiled_sha256"])
        require(all(arm[key] == pin[key] for key in ("compiled_sha256", "nickel_sha256", "canonical_sha256")),
                f"Upstream receipt differs for {version}")
        schema = read_schema(compiled)
        require(schema["version"] == version, f"Compiled reference declares {schema['version']}, expected {version}")
        owners = check_scope(schema, scope[version], pin["compiled_sha256"], source["scope_sha256"])
        releases.append({**release, "reference": source, "excluded_deprecated_owners": owners})
        schemas.append(schema)
    changes, lifecycle = check_comparison(schemas, directory, scratch)
    for i, side in enumerate(("before", "after")):
        require(changes[side + "_sha256"] == pins["releases"][versions[i]]["canonical_sha256"],
                f"Canonical {side} schema differs")
    require(receipt["deprecations"] == lifecycle["summary"] and receipt["base_changes"] == changes["total"],
            "Upstream comparison receipt differs")
    checked_file(directory / "mapping-review.json", pair["mapping_review_sha256"])
    projected = scratch / "targets.json"
    subprocess.run(["node", args.root / "site/scripts/generate-deprecation-targets.mjs", run / "before.compiled.json",
                    run / "after.compiled.json", directory / "deprecations.json", directory / "ocsf-versions.json",
                    projected], check=True)
    require(load(projected) == load(directory / "deprecation-targets.json"), "Scoped successor definitions differ")
    custom = directory / "custom-package-replay.json"
    observables = directory / "observable-replay.json"
    checked_file(custom, pair["custom_package_replay_sha256"])
    checked_file(observables, pair["observable_replay_sha256"])
    fixtures = args.root / "migration" / ("ocsf-" + versions[0]) / "observables"
    inventory = json.loads(subprocess.check_output(["node", "scripts/upgrade-fixtures.mjs"], cwd=args.root / "site"))
    inventory.update({p.relative_to(args.root).as_posix(): file_hash(p) for p in fixture_files})
    return {"format_version": 1, "releases": releases, "website_fixtures": inventory,
            "schema_changes": changes["total"], "deprecations": lifecycle["summary"],
            "extension_comparison": check_extensions(run, receipt, schemas, scratch),
            "custom_package_compositions": check_packages(load(custom), versions),
            "observable_replay": check_observables(fixtures, versions[0], load(observables)),
            "evidence_sha256": {p.name: file_hash(p) for p in
                                (custom, observables, run / "receipt.json", directory / "deprecation-scope.json",
                                 directory / "deprecation-targets.json", fixtures / "qualification.json")}}


def check_stage(root, report_path, sha256):
    checked_file(report_path, sha256)
    report = load(report_path)
    require(report["format_version"] == 1 and report["status"] == "passed" and report["website_fixtures"],
            "Expected a passed preflight with website fixtures")
    for name, digest in report["website_fixtures"].items():
        path = (root / name).resolve()
        require(path.is_relative_to(root.resolve()), f"Fixture escapes staged checkout: {name}")
        checked_file(path, digest)
    return len(report["website_fixtures"])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    stage = commands.add_parser("check-stage", help="authenticate a renderer's staged fixture files")
    stage.add_argument("--root", type=Path, required=True, help="staged ECSpect checkout")
    stage.add_argument("--report", type=Path, required=True)
    stage.add_argument("--sha256", required=True, help="SHA-256 of the completed private preflight report")
    qualify = commands.add_parser("qualify", help="verify the release pair and write the preflight report")
    qualify.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2], help="staged ECSpect checkout")
    qualify.add_argument("--repo", type=Path, required=True, help="upstream OCSF Git checkout")
    qualify.add_argument("--from", dest="before", nargs=2, metavar=("VERSION", "TAG_OR_COMMIT"), required=True)
    qualify.add_argument("--to", dest="after", nargs=2, metavar=("VERSION", "TAG_OR_COMMIT"), required=True)
    qualify.add_argument("--upstream-evidence", type=Path, required=True, help="output of compare_releases.py")
    qualify.add_argument("--output", type=Path, required=True, help="new report file in a private evidence directory")
    args = parser.parse_args()
    if args.command == "check-stage":
        try:
            count = check_stage(args.root, args.report, args.sha256)
            print(f"Verified {count} staged website fixture files")
            return 0
        except (OSError, KeyError, ValueError, TypeError) as error:
            print(error, file=sys.stderr)
            return 1
    args.root = args.root.resolve()
    try:
        # Exclusive creation preserves earlier attempts, including failed receipts.
        with args.output.open("x") as output:
            try:
                with tempfile.TemporaryDirectory(prefix=".preflight-", dir=args.output.parent) as temp:
                    result = {"status": "passed", **verify(args, Path(temp))}
            except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError) as error:
                result = {"status": "failed", "error": str(error)}
                print(error, file=sys.stderr)
            json.dump(result, output, indent=2)
            output.write("\n")
        return int(result["status"] != "passed")
    except OSError as error:
        print(error, file=sys.stderr)
        return 1


if __name__ == "__main__":
    sys.exit(main())
