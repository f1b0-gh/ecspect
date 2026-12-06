"""Verify retained explicit-test envelopes and emit a portable release receipt."""
import argparse
import gzip
import hashlib
import json
from pathlib import Path
import tarfile

from package_replay import verify as verify_package_replay
from run_case import digest, jobs, write_json


def json_digest(value):
    encoded = json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()
    return hashlib.sha256(encoded).hexdigest()


def verify_executable(evidence, target, inventory):
    directory = evidence / "bins"
    meta = json.loads((directory / (target + ".json")).read_bytes())
    compressed = directory / (target + ".gz")
    rows = [r for r in inventory["tests"] if r["target_name"] == target]
    expected_tests = sorted(r["exact_test_name"] for r in rows)
    if (meta["target"] != target or meta["profile"] != "release"
            or meta["source_archive_sha256"] != inventory["source_archive_sha256"]
            or meta["ignored"] != expected_tests or digest(compressed) != meta["compressed_sha256"]):
        raise ValueError(f"{target} source, release profile, ignored population or archive identity differs")
    with gzip.open(compressed, "rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != meta["sha256"] or stream.tell() != meta["bytes"]:
            raise ValueError(f"{target} decompressed executable identity differs")
    row = rows[0]
    kind, package = row["target_kind"], row["package"]
    argv = meta["command"]
    required = ["test", "--locked", "--offline", "--all-features", "--release", "-p", package, "--" + kind]
    if Path(argv[0]).name != "cargo" or argv[1:9] != required:
        raise ValueError(f"{target} locked release Cargo invocation differs")
    if "artifact" in meta:
        artifact = meta["artifact"]
        source = Path(artifact["manifest_path"]).parent
        target_path = source / ("src/lib.rs" if kind == "lib" else f"tests/{target}.rs")
        if (artifact["reason"] != "compiler-artifact" or artifact["target"]["name"] != target
                or artifact["target"]["kind"] != [kind] or source.name != package
                or artifact["target"]["src_path"] != str(target_path)
                or argv[9:] != ([target] if kind == "test" else []) + ["--no-run", "--message-format=json"]):
            raise ValueError(f"{target} Cargo compiler artifact differs")
    else:
        listing = directory / (target + ".cargo-list")
        if (kind != "lib" or argv[9:] != ["--", "--list"] or digest(listing) != meta["cargo_list_sha256"]
                or f'Running unittests src/lib.rs ({meta["observed_cargo_executable"]})' not in listing.read_text()):
            raise ValueError(f"{target} original Cargo-listed libtest evidence differs")
    return meta


def read_case(job, folder, executable, inventory):
    ident = job["job_id"]
    receipt = json.loads((folder / (ident + ".json")).read_bytes())
    archive = folder / (ident + ".tgz")
    if digest(archive) != receipt["archive_sha256"]:
        raise ValueError(f"{ident} archive identity mismatch")
    with tarfile.open(archive, "r:gz") as packed:
        raw = json.load(packed.extractfile("./result.json"))
        if any(receipt.get(k) != v for k, v in raw.items()):
            raise ValueError(f"{ident} stored result differs from the envelope")
        members = {m.name for m in packed if m.isfile()}
        if members != {"./result.json"} | {"./" + n for n in raw["sha256"]}:
            raise ValueError(f"{ident} archive members differ from receipt")
        for name, expected in raw["sha256"].items():
            stream = packed.extractfile("./" + name)
            if hashlib.file_digest(stream, "sha256").hexdigest() != expected:
                raise ValueError(f"{ident} digest mismatch at {name}")
        log = packed.extractfile("./test.log").read().decode(errors="replace")
        listed = packed.extractfile("./list.log").read().decode().splitlines()
    entry = next(row for row in inventory["tests"] if
                 row["exact_test_name"] == job["test_name"] and row["target_name"] == job["target_name"])
    required = {name: inventory["supplemental_members"][name]
                for name in entry.get("required_fixture_environment", {}).values()}
    if required != raw.get("supplemental_fixtures", {}):
        raise ValueError(f"{ident} missing independently required helper fixture")
    expected_inputs = {k: inventory["fixture_members"][k] for k in job["fixture_members"]}
    if (raw["job"] != job or raw["source_commit"] != inventory["source_commit"]
            or raw["source_nickel_sha256"] != inventory["source_nickel_sha256"]
            or raw["fixture_members"] != expected_inputs
            or raw["test_executable_sha256"] != executable["sha256"]):
        raise ValueError(f"{ident} differs from its frozen inputs or test identity")
    if ([line for line in listed if line.endswith(": test")] != [job["test_name"] + ": test"]
            or job["test_name"] not in executable["ignored"]):
        raise ValueError(f"{ident} missing exact ignored test")
    passed = (raw["libtest_exit"] == 0 and not raw["missing_outputs"]
              and any(line.startswith("test result: ok. 1 passed; 0 failed; 0 ignored;")
                      for line in log.splitlines()))
    if passed != raw["passed"]:
        raise ValueError(f"{ident} terminal status disagrees with libtest")
    return {"job_id": ident, "passed": passed, "archive_sha256": receipt["archive_sha256"],
            "witness_files": len(raw["sha256"]) - 2, "exit": raw["libtest_exit"]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--evidence", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    base = Path(__file__).resolve().parent
    inv = json.loads((base / "inventory.json").read_bytes())
    tasks = json.loads((args.evidence / "tasks.json").read_bytes())
    frozen = jobs(inv, Path("{source}"), Path("{fixtures}"), Path("{output}"))
    plan = {j["job_id"]: j for j in tasks["jobs"]}
    if (len(plan) != len(tasks["jobs"]) or plan.keys() != frozen.keys()
            or tasks["source_commit"] != inv["source_commit"]
            or tasks["fixture_sha256"] != inv["fixture_archive_sha256"]):
        raise ValueError("execution plan population or fixture identity mismatch")
    groups, cases, binaries = {}, [], {}
    for key, original in frozen.items():
        job = plan[key]
        for field in ("job_id", "package", "target_kind", "target_name", "test_name", "fixture_members"):
            if job[field] != original[field]:
                raise ValueError(f"{key} changed {field}")
        root = next((v for k, v in job["env"].items() if k.endswith("_ROOT")), "")
        paths = {"source": root, "fixtures": tasks["fixture_root"], "output": str(Path(job["output"]).parent)}
        if {k: v.format(**paths) for k, v in original["env"].items()} != job["env"]:
            raise ValueError(f"{key} changed environment or selector")
        target = job["target_name"]
        if target not in binaries:
            binaries[target] = verify_executable(args.evidence, target, inv)
        case = read_case(job, args.evidence / "results", binaries[target], inv)
        cases.append(case)
        group = groups.setdefault(job["test_name"], {"scheduled": 0, "passed": 0, "witness_files": 0})
        group["scheduled"] += 1
        group["passed"] += int(case["passed"])
        group["witness_files"] += case["witness_files"]
    live_name = "native_antalya_live"
    live = json.loads((args.evidence / "antalya.json").read_bytes())
    live_bin = verify_executable(args.evidence, live_name, inv)
    live_log = args.evidence / "antalya.log"
    if (live["source_commit"] != inv["source_commit"] or digest(live_log) != live["log_sha256"]
            or live["test_executable_sha256"] != live_bin["sha256"]
            or live["test"] not in live_bin["ignored"]):
        raise ValueError("authenticated live case identity mismatch")
    live_passed = (live["exit"] == 0 and
                   any(line.startswith("test result: ok. 1 passed; 0 failed; 0 ignored;")
                       for line in live_log.read_text().splitlines()))
    if live_passed != live["passed"]:
        raise ValueError("authenticated live test status disagrees with libtest")
    binaries[live_name] = live_bin
    archive_pins = {x["source_archive_sha256"] for x in binaries.values()}
    if len(archive_pins) != 1:
        raise ValueError("test binaries have different source archives")
    receipts = {r["job_id"]: r["archive_sha256"] for r in cases}
    result = {
        "format": "ecspect.explicit-test-replay.v1", "source_commit": inv["source_commit"],
        "source_archive_sha256": archive_pins.pop(),
        "source_nickel_sha256": inv["source_nickel_sha256"],
        "fixture_archive_sha256": inv["fixture_archive_sha256"],
        "supplemental_fixtures": inv.get("supplemental_members", {}),
        "ignored_test_names": len(inv["tests"]), "excluded_domain_tests": sum(
            t["disposition"] == "excluded_aviation_unmanned" for t in inv["tests"]),
        "scheduled_corpus_jobs": len(cases), "passed_corpus_jobs": sum(c["passed"] for c in cases),
        "failed_jobs": [c["job_id"] for c in cases if not c["passed"]],
        "test_executable_sha256": {k: v["sha256"] for k, v in sorted(binaries.items())},
        "tests": groups, "case_archives_sha256": receipts,
        "case_archive_manifest_sha256": json_digest(receipts),
        "authenticated_antalya": live,
    }
    separate_passes = {}
    amendment_dir = args.evidence / "amended-dns"
    if amendment_dir.is_dir():
        amendment_path = base / "amendments/dns-activity-6.json"
        amendment = json.loads(amendment_path.read_bytes())
        amended_inventory = json.loads((amendment_dir / "inventory.json").read_bytes())
        expected_pins = inv["fixture_members"] | {
            name: member["amended_sha256"] for name, member in amendment["members"].items()
        }
        if (amended_inventory["fixture_members"] != expected_pins
                or digest(amendment_dir / "witnesses.tar.gz") != amended_inventory["fixture_archive_sha256"]):
            raise ValueError("amended DNS fixtures differ from the separately pinned scope")
        affected = [j for j in plan.values() if set(j["fixture_members"]).intersection(amendment["members"])
                    and any("ocsf.dns_activity." in v for k, v in j["env"].items()
                            if k.endswith(("_BINDING", "_BINDINGS")))]
        checked = []
        for original in affected:
            ident = original["job_id"]
            amended = json.loads((amendment_dir / "results" / (ident + ".json")).read_bytes())
            actual_job = amended["job"]
            context_file = next(v for k, v in actual_job["env"].items() if k.endswith("_CONTEXTS"))
            source = next(v for k, v in actual_job["env"].items() if k.endswith("_ROOT"))
            derived = jobs(amended_inventory, Path(source), Path(context_file).parent,
                           Path(actual_job["output"]).parent)[ident]
            if amended["amendment_sha256"] != digest(amendment_path):
                raise ValueError(f"{ident} missing DNS amendment identity")
            checked.append(read_case(derived, amendment_dir / "results",
                                     binaries[derived["target_name"]], amended_inventory))
        separate_passes.update({r["job_id"]: "amended_dns_context"
                                for r in checked if r["passed"]})
        result["separately_amended_dns_cases"] = {
            "amendment_sha256": digest(amendment_path),
            "fixture_archive_sha256": amended_inventory["fixture_archive_sha256"],
            "cases": checked,
        }
    result["separately_repaired_package"] = verify_package_replay(
        args.evidence / "package-correction", result["source_archive_sha256"])
    for ident, job in plan.items():
        if job["test_name"] == result["separately_repaired_package"]["checks"]["corrected-3"]["test"]:
            separate_passes[ident] = "repaired_package_admission"
    result["original_failures_with_separate_passing_replay"] = {
        ident: separate_passes[ident] for ident in result["failed_jobs"] if ident in separate_passes}
    result["original_failures_without_separate_passing_replay"] = [
        ident for ident in result["failed_jobs"] if ident not in separate_passes]
    write_json(args.output, result)
    return 0 if all(case["passed"] for case in cases) and live_passed else 1


if __name__ == "__main__":
    raise SystemExit(main())
