"""Plan, run and reconcile package-qualified, locked Cargo selections in hosted CI."""
import argparse
import hashlib
from functools import cache
import json
import os
from pathlib import Path
import re
import shlex
import subprocess
import sys

HERE = Path(__file__).resolve().parent
from rustdoc_workspace_population import check_listed_population

LANES = {"debug": 8, "release": 2}
COMMON = ["--locked", "--offline", "--all-features"]
LIBRARIES = {"lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"}
CI_FILES = {".github/workflows/rust.yml", ".github/actions/rust-workspace/action.yml",
            ".github/scripts/workspace_tests.py", ".github/scripts/workspace_test_owner.py", ".github/scripts/workspace_times.json",
            ".github/scripts/test_workspace_tests.py", ".github/RUST-CI.md"}


def full_run(event, paths):
    if event == "workflow_dispatch" or not paths:
        return True
    native = [p for p in paths if not p.startswith("site/")]
    return bool(native) and (event != "pull_request" or not set(native) <= CI_FILES)


def names_from_listing(text):
    counts = re.findall(r"(?m)^(\d+) tests?, (\d+) benchmarks?$", text)
    names = sorted(re.findall(r"(?m)^(.+): test$", text))
    if (not counts or any(int(b) for _, b in counts) or
            sum(int(n) for n, _ in counts) != len(names) or len(names) != len(set(names))):
        raise ValueError("missing, duplicate or inconsistent Cargo listing")
    return names


def workspace_packages(metadata):
    members = set(metadata["workspace_members"])
    packages = [p for p in metadata["packages"] if p["id"] in members]
    if (not members or {p["id"] for p in packages} != members or len(packages) != len(members)
            or len({p["name"] for p in packages}) != len(packages)):
        raise ValueError("missing or duplicate Cargo workspace members")
    return sorted(packages, key=lambda p: p["name"])


def format_command(metadata):
    packages = [flag for p in workspace_packages(metadata) for flag in ("-p", p["name"])]
    return ["cargo", "fmt", *packages, "--", "--check"]


def make_plan(metadata, profile, source, count, weights, list_library):
    selected = {}
    for package in workspace_packages(metadata):
        for target in package["targets"]:
            kinds = set(target["kind"])
            library = bool(kinds & LIBRARIES)
            choices = []
            if target["test"]:
                if not library and (len(kinds) != 1 or not kinds <= {"bin", "test", "example", "bench"}):
                    raise ValueError(f"unsupported test target: {target}")
                choices.append("lib" if library else next(iter(kinds)))
            if library and target["doctest"]:
                choices.append("doc")
            for kind in choices:
                task = {"package": package["name"], "kind": kind, "target": target["name"]}
                key = "-".join(task.values())
                if kind == "lib":
                    names = names_from_listing(list_library(task))
                    tasks = [dict(task, id=f"{key}-{offset:04d}", tests=names[offset:offset+8])
                             for offset in range(0, max(1, len(names)), 8)]
                else:
                    tasks = [dict(task, id=key)]
                for item in tasks:
                    if item["id"] in selected:
                        raise ValueError(f"duplicate Cargo selection {item['id']}")
                    selected[item["id"]] = item
    if not selected or count < 1:
        raise ValueError("incomplete or empty workspace plan")
    column = ("debug", "release").index(profile)
    def cost(key):
        return weights.get(key, (10, 3))[column]
    lanes = [[] for _ in range(count)]
    seconds = [0] * count
    for key in sorted(selected, key=lambda k: (-cost(k), k)):
        index = min(range(count), key=lambda i: (seconds[i], len(lanes[i]), i))
        lanes[index].append(selected[key])
        seconds[index] += cost(key)
    return {"source": source, "profile": profile, "lanes": lanes, "estimated_seconds": seconds}


def cargo_args(item, profile):
    result = ["cargo", "test", "--workspace", *COMMON]
    if profile == "release":
        result.append("--release")
    result.append("--" + item["kind"])
    if item["kind"] not in {"lib", "doc"}:
        result.append(item["target"])
    return result


def cargo_metadata():
    return json.loads(subprocess.check_output(
        ["cargo", "metadata", *COMMON, "--no-deps", "--format-version", "1"]))


def member_manifests(metadata):
    root = Path(metadata["workspace_root"])
    return {p["name"]: Path(p["manifest_path"]).relative_to(root).as_posix() for p in workspace_packages(metadata)}


@cache
def host_runner_variable():
    version = subprocess.check_output(["rustc", "-vV"], text=True)
    host = re.search(r"(?m)^host: ([-\w]+)$", version)
    if not host:
        raise ValueError("rustc did not report its native target")
    return "CARGO_TARGET_" + host[1].replace("-", "_").upper() + "_RUNNER"


def owner_environment(item, metadata, trace):
    env = os.environ.copy()
    doc = item["kind"] == "doc"
    variable = "RUSTDOC" if doc else host_runner_variable()
    delegate = [env.get("RUSTDOC", "rustdoc")] if doc else shlex.split(env.get(variable, ""))
    env.update(ECSPECT_CI_OWNER_MODE="doc" if doc else "binary", ECSPECT_CI_OWNER=item["package"],
               ECSPECT_CI_WORKSPACE=metadata["workspace_root"], ECSPECT_CI_MEMBERS=json.dumps(member_manifests(metadata)),
               ECSPECT_CI_DELEGATE=json.dumps(delegate), ECSPECT_CI_OWNER_LOG=str(trace.resolve()),
               ECSPECT_CI_RESTORE=json.dumps([variable, env.get(variable)]))
    env[variable] = str(HERE / "workspace_test_owner.py")
    return env


def verify_owner(item, metadata, trace):
    members = member_manifests(metadata)
    seen = set()
    for line in trace.read_text().splitlines():
        row = json.loads(line)
        name = row["package"]
        if (name in seen or name not in members or row["manifest"] != members[name]
                or row["selected"] is not (name == item["package"])):
            raise ValueError(f"inconsistent Cargo owner receipt for {item['package']}")
        seen.add(name)
    if item["package"] not in seen:
        raise ValueError(f"Cargo did not invoke the selected owner {item['package']}")


def population(item, listing, actual):
    names = names_from_listing(listing)
    if "tests" in item and names != item["tests"]:
        raise ValueError("library shard differs from its unfiltered Cargo listing")
    if re.search(r"(?m)^test result: FAILED", actual):
        raise ValueError("Cargo reported a failing test suite")
    if names:
        # Libtest appends this status annotation only during execution.
        actual = re.sub(r"(?m)^test (.+) - should panic \.\.\. ok$",
                        lambda m: f"test {m[1]} ... ok" if m[1] in names else m[0], actual)
        return check_listed_population(listing, actual)
    summaries = re.findall(r"(?m)^test result: (.+)$", actual)
    if (not summaries or any(not s.startswith("ok. 0 passed; 0 failed; 0 ignored;") for s in summaries)
            or re.search(r"(?m)^test .+? \.\.\. ", actual)):
        raise ValueError("missing or inconsistent empty Cargo result")
    return {"passed": 0, "ignored": 0, "suites": len(summaries)}


def digest(plan):
    return hashlib.sha256(json.dumps(plan, sort_keys=True).encode()).hexdigest()


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2) + "\n")


def write_receipt(plan, lane, root):
    write_json(root / "receipt.json", {"plan_sha256": digest(plan), "lane": lane})


def aggregate(plan, root, metadata):
    passed = ignored = 0
    selections = set()
    cases = set()
    expected = {f"rust-{plan['profile']}-lane-{i}" for i in range(len(plan["lanes"]))}
    if {p.name for p in root.iterdir()} != expected:
        raise ValueError("missing or unexpected lane artifact")
    for i, lane in enumerate(plan["lanes"]):
        folder = root / f"rust-{plan['profile']}-lane-{i}"
        receipt = json.loads((folder / "receipt.json").read_text())
        if receipt != {"plan_sha256": digest(plan), "lane": i}:
            raise ValueError("stale or misplaced lane receipt")
        if {p.name for p in folder.iterdir() if p.is_dir()} != {item["id"] for item in lane}:
            raise ValueError("lane selections differ from plan")
        for item in lane:
            if item["id"] in selections:
                raise ValueError("duplicate selection across lanes")
            selections.add(item["id"])
            path = folder / item["id"]
            for phase in ("list", "tests"):
                verify_owner(item, metadata, path / (phase + ".owners.jsonl"))
            listing = (path / "list.log").read_text()
            result = population(item, listing, (path / "tests.log").read_text())
            for name in names_from_listing(listing):
                case = (item["package"], item["kind"], item["target"], name)
                if case in cases:
                    raise ValueError(f"duplicate named case across shards: {case}")
                cases.add(case)
            passed += result["passed"]
            ignored += result["ignored"]
    if not cases or passed + ignored != len(cases):
        raise ValueError("aggregate test counts differ from the unique named cases")
    return {"selections": len(selections), "passed": passed, "ignored": ignored}


def remove_integration(path, item, profile):
    # Cargo 1.99 links in deps; 1.100 places the unit under its package and fingerprint.
    name, separator, fingerprint = path.name.rpartition("-")
    expected_names = {item["target"], item["target"].replace("-", "_")}
    parents = {profile / "deps", profile / "build" / item["package"] / fingerprint / "out"}
    if (not separator or name not in expected_names or not re.fullmatch(r"[a-f0-9]{16}", fingerprint)
            or path.parent.resolve() not in parents or path.is_symlink() or not path.is_file()):
        raise ValueError(f"unexpected integration executable {path}")
    path.unlink()


def run_selection(item, profile, logs, metadata):
    path = logs / item["id"]
    path.mkdir()
    print(f"Running {item['id']}", flush=True)
    args = cargo_args(item, profile)
    filters = ["--exact", *item["tests"]] if item.get("tests") else []
    trace = path / "list.owners.jsonl"
    with (path / "list.log").open("w") as log:
        subprocess.run([*args, "--", *filters, "--list"], stdout=log, stderr=subprocess.STDOUT,
                       env=owner_environment(item, metadata, trace), check=True)
    verify_owner(item, metadata, trace)
    listing = (path / "list.log").read_text()
    names = names_from_listing(listing)
    if "tests" in item and names != item["tests"]:
        raise ValueError("library shard listing differs from plan")
    integration = item["kind"] == "test"
    output = [*args, *(["--message-format=json"] if integration else []), "--", *filters, "--test-threads=1"]
    packages = {p["id"]: p["name"] for p in workspace_packages(metadata)}
    executables = {}
    trace = path / "tests.owners.jsonl"
    with (path / "tests.log").open("w") as log, subprocess.Popen(
            output, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, env=owner_environment(item, metadata, trace)) as process:
        for line in process.stdout:
            if integration and line.startswith('{"reason":'):
                msg = json.loads(line)
                if (msg["reason"] == "compiler-artifact" and msg["target"]["kind"] == ["test"]
                        and msg["target"]["name"] == item["target"] and msg.get("executable")):
                    executables[packages[msg["package_id"]]] = Path(msg["executable"])
                if msg["reason"] != "compiler-message":
                    continue
                line = msg["message"]["rendered"] or line
            log.write(line)
        returncode = process.wait()
    if integration and not returncode and item["package"] not in executables:
        raise ValueError("Cargo did not identify the selected integration executable")
    profile_dir = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / profile
    for package, executable in executables.items():
        remove_integration(executable, dict(item, package=package), profile_dir)
    if returncode:
        raise subprocess.CalledProcessError(returncode, output)
    verify_owner(item, metadata, trace)
    population(item, listing, (path / "tests.log").read_text())


def run_lane(plan, lane, logs, metadata):
    failures = {}
    for item in plan["lanes"][lane]:
        try:
            run_selection(item, plan["profile"], logs, metadata)
        except (ValueError, subprocess.CalledProcessError) as error:
            failures[item["id"]] = str(error)
            print(f"{item['id']}: {error}", file=sys.stderr, flush=True)
    if failures:
        write_json(logs / "failures.json", failures)
        raise ValueError(f"failed Cargo selections: {', '.join(failures)}")
    write_receipt(plan, lane, logs)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["route", "format", "plan", "run", "verify"])
    parser.add_argument("--profile", choices=LANES)
    parser.add_argument("--plan", type=Path)
    parser.add_argument("--metadata", type=Path)
    parser.add_argument("--logs", type=Path)
    parser.add_argument("--lane", type=int)
    args = parser.parse_args()
    if args.command == "format":
        if not args.metadata:
            parser.error("--metadata is required")
        subprocess.run(format_command(json.loads(args.metadata.read_text())), check=True)
        return
    if args.command == "route":
        base = os.environ.get("CI_BASE", "")
        paths = []
        # A force-push can replace main with an unrelated root. If the
        # previous commit is absent, use the existing full-workspace route.
        if (base.strip("0") and subprocess.run(
                ["git", "cat-file", "-e", f"{base}^{{commit}}"], stderr=subprocess.DEVNULL).returncode == 0):
            changes = subprocess.check_output(["git", "diff", "--no-renames", "--name-only", "-z", base, "HEAD"])
            paths = [os.fsdecode(p) for p in changes.split(b"\0") if p]
        run = full_run(os.environ["GITHUB_EVENT_NAME"], paths)
        matrix = [{"profile": p, "lane": i} for p, count in LANES.items() for i in range(count)]
        with Path(os.environ["GITHUB_OUTPUT"]).open("a") as out:
            print(f"full={str(run).lower()}\nmatrix={json.dumps({'include': matrix})}", file=out)
        print(f"Full workspace required: {run} ({len(paths)} changed paths)")
        return
    if not args.profile or not args.plan:
        parser.error("--profile and --plan are required")
    source = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    census = args.plan.parent / (args.plan.stem + "-inputs")
    if args.command == "plan":
        census.mkdir(exist_ok=True)
        metadata = cargo_metadata()
        write_json(census / "metadata.json", metadata)
        def list_library(item):
            trace = census / (item["package"] + ".owners.jsonl")
            trace.write_text("")
            listing = subprocess.check_output([*cargo_args(item, args.profile), "--", "--list"],
                                           text=True, stderr=subprocess.STDOUT, env=owner_environment(item, metadata, trace))
            verify_owner(item, metadata, trace)
            (census / (item["package"] + ".list")).write_text(listing)
            return listing
        weights = json.loads((HERE / "workspace_times.json").read_text())
        plan = make_plan(metadata, args.profile, source, LANES[args.profile], weights, list_library)
        write_json(args.plan, plan)
        print(f"{args.profile}: estimated test seconds per lane {plan['estimated_seconds']}")
        return
    plan = json.loads(args.plan.read_text())
    if (plan["source"], plan["profile"], len(plan["lanes"])) != (source, args.profile, LANES[args.profile]):
        raise ValueError("plan source, profile or lane count differs from this checkout")
    if not args.logs:
        parser.error("--logs is required")
    if args.command == "verify":
        weights = json.loads((HERE / "workspace_times.json").read_text())
        metadata = json.loads((census / "metadata.json").read_text())
        def listed(item):
            verify_owner(item, metadata, census / (item["package"] + ".owners.jsonl"))
            return (census / (item["package"] + ".list")).read_text()
        rebuilt = make_plan(metadata, args.profile, source, LANES[args.profile], weights, listed)
        if plan != rebuilt:
            raise ValueError("stored plan differs from the original metadata and unfiltered library listings")
        print(json.dumps(aggregate(plan, args.logs, metadata)))
    elif args.lane is None or not 0 <= args.lane < len(plan["lanes"]):
        parser.error("invalid --lane")
    else:
        run_lane(plan, args.lane, args.logs, cargo_metadata())


if __name__ == "__main__":
    main()
