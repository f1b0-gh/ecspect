"""List and replay the explicitly selected OCSF 1.9 release tests."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tarfile
import time


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def validate(source, inventory, archive, fixtures):
    pins = {"reference/ocsf/1.9.0.ncl": inventory["source_nickel_sha256"]}
    pins.update({row["source"]: row["source_sha256"] for row in inventory["tests"]})
    for name, expected in pins.items():
        if digest(source / name) != expected:
            raise ValueError(f"source digest mismatch at {name}")
    if digest(archive) != inventory["fixture_archive_sha256"]:
        raise ValueError("fixture archive digest mismatch")
    expected = inventory["fixture_members"]
    fixtures.mkdir(parents=True, exist_ok=True)
    with tarfile.open(archive, "r:gz") as packed:
        members = packed.getmembers()
        if sorted(m.name for m in members) != sorted(expected):
            raise ValueError("fixture members differ from inventory")
        for member in members:
            if not member.isfile() or Path(member.name).name != member.name:
                raise ValueError(f"invalid fixture member {member.name}")
            data = packed.extractfile(member).read()
            if hashlib.sha256(data).hexdigest() != expected[member.name]:
                raise ValueError(f"fixture digest mismatch at {member.name}")
            (fixtures / member.name).write_bytes(data)

    for name, expected in inventory.get("supplemental_members", {}).items():
        incoming = archive.parent / "supplemental" / name
        if digest(incoming) != expected:
            raise ValueError(f"supplemental fixture mismatch at {name}")
        (fixtures / name).write_bytes(incoming.read_bytes())


def jobs(inventory, source, fixtures, output):
    result = {}
    for test in inventory["tests"]:
        if test["disposition"] != "runnable":
            continue
        variables = test["selectors"]
        if len(variables) > 1:
            raise ValueError("unrecognized selector combination")
        choices = [{k: v} for k, values in variables.items() for v in values] or [{}]
        for index, selector in enumerate(choices):
            name = test["exact_test_name"]
            ident = f"{test['target_name']}-{name.split('::')[-1]}-{index:03d}"
            directory = output / ident
            paths = {"source": source, "fixtures": fixtures, "output": directory}
            env = {k: v.format(**paths) for k, v in test["env"].items()}
            if ident in result:
                raise ValueError(f"duplicate job {ident}")
            result[ident] = {
                "job_id": ident, "package": test["package"], "target_kind": test["target_kind"],
                "target_name": test["target_name"], "test_name": name, "env": env | selector,
                "output": str(directory), "fixture_members": test["input_files"],
            }
    return result


def execute(job, executable, source, inventory, fixtures):
    entry = next(row for row in inventory["tests"] if
                 row["exact_test_name"] == job["test_name"] and row["target_name"] == job["target_name"])
    if digest(source / entry["source"]) != entry["source_sha256"]:
        raise ValueError(f"source digest mismatch at {entry['source']}")
    for value in job["env"].values():
        file = Path(value)
        if file.name in job["fixture_members"] and digest(file) != inventory["fixture_members"][file.name]:
            raise ValueError(f"fixture digest mismatch at {file.name}")
    directory = Path(job["output"])
    directory.mkdir(parents=True)
    name = job["test_name"]
    env = os.environ | job["env"]
    additional = {}
    for key, member_name in entry.get("required_fixture_environment", {}).items():
        file = fixtures / member_name
        actual = digest(file)
        if actual != inventory["supplemental_members"][member_name]:
            raise ValueError(f"supplemental fixture mismatch at {member_name}")
        env[key] = str(file)
        additional[member_name] = actual
    command = [str(executable), "--ignored", "--exact", name]
    listing = subprocess.run(command + ["--list"], cwd=source, env=env, capture_output=True)
    listed = listing.stdout.decode().splitlines()
    (directory / "list.log").write_bytes(listing.stdout + listing.stderr)
    if listing.returncode or [line for line in listed if line.endswith(": test")] != [name + ": test"]:
        raise ValueError(f"missing exact ignored test {name}")
    started = time.monotonic()
    with (directory / "test.log").open("wb") as stream:
        completed = subprocess.run(command + ["--test-threads=1", "--nocapture"], cwd=source,
                                   env=env, stdout=stream, stderr=subprocess.STDOUT)
    log = (directory / "test.log").read_text(errors="replace")
    # Rust's libtest writes an optional timing notice on the same line as the test name.
    passed = re.search(r"^test result: ok\. 1 passed; 0 failed; 0 ignored;", log, re.M)
    required = [Path(p) for key, p in job["env"].items()
                if key.endswith(("_REPORT", "_WITNESS", "_OUTPUT"))]
    missing = [p.name for p in required if not p.exists() or
               (p.is_dir() and not any(k.is_file() for k in p.rglob("*")))]
    receipts = {str(f.relative_to(directory)): digest(f)
                for f in sorted(directory.rglob("*")) if f.is_file()}
    evidence = {
        "job": job, "source_commit": inventory["source_commit"],
        "source_nickel_sha256": inventory["source_nickel_sha256"],
        "test_executable_sha256": digest(executable),
        "fixture_members": {k: inventory["fixture_members"][k] for k in job["fixture_members"]},
        "elapsed_seconds": round(time.monotonic() - started, 3), "libtest_exit": completed.returncode,
        "supplemental_fixtures": additional, "missing_outputs": missing, "passed": completed.returncode == 0 and bool(passed) and not missing,
        "sha256": receipts,
    }
    write_json(directory / "result.json", evidence)
    return evidence


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--source", type=Path, required=True)
    parser.add_argument("--fixtures", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--job")
    parser.add_argument("--binary", type=Path)
    parser.add_argument("--validate", action="store_true")
    args = parser.parse_args()
    base = Path(__file__).resolve().parent
    inventory = json.loads((base / "inventory.json").read_bytes())
    source = args.source.absolute()
    fixtures, output = args.fixtures.resolve(), args.output.resolve()
    if args.validate:
        validate(source, inventory, base / "witnesses.tar.gz", fixtures)
    plan = jobs(inventory, source, fixtures, output)
    if not args.job:
        print(json.dumps(list(plan.values())))
        return 0
    if not args.binary:
        parser.error("--job requires --binary")
    result = execute(plan[args.job], args.binary.resolve(), source, inventory, fixtures)
    print(json.dumps(result))
    return 0 if result["passed"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
