"""Plan, run and reconcile package-qualified, locked Cargo selections in hosted CI."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "migration"))
from rustdoc_workspace_population import check_listed_population

LANES = {"debug": 8, "release": 2}
COMMON = ["--locked", "--offline", "--all-features"]
LIBRARIES = {"lib", "rlib", "dylib", "cdylib", "staticlib", "proc-macro"}
CI_FILES = {".github/workflows/rust.yml", ".github/actions/rust-workspace/action.yml",
            ".github/scripts/workspace_tests.py", ".github/scripts/workspace_times.json",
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


def make_plan(metadata, profile, source, count, weights, list_library):
    selected = {}
    members = set(metadata["workspace_members"])
    for package in metadata["packages"]:
        if package["id"] not in members:
            continue
        members.remove(package["id"])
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
    if members or not selected or count < 1:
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
    result = ["cargo", "test", "-p", item["package"], *COMMON]
    if profile == "release":
        result.append("--release")
    result.append("--" + item["kind"])
    if item["kind"] not in {"lib", "doc"}:
        result.append(item["target"])
    return result


def population(item, listing, actual):
    names = names_from_listing(listing)
    if "tests" in item and names != item["tests"]:
        raise ValueError("library shard differs from its unfiltered Cargo listing")
    if re.search(r"(?m)^test result: FAILED", actual):
        raise ValueError("Cargo reported a failing test suite")
    if names:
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


def aggregate(plan, root):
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


def run_selection(item, profile, logs):
    path = logs / item["id"]
    path.mkdir()
    print(f"Running {item['id']}", flush=True)
    args = cargo_args(item, profile)
    filters = ["--exact", *item["tests"]] if item.get("tests") else []
    with (path / "list.log").open("w") as log:
        subprocess.run([*args, "--", *filters, "--list"], stdout=log, stderr=subprocess.STDOUT, check=True)
    listing = (path / "list.log").read_text()
    names = names_from_listing(listing)
    if "tests" in item and names != item["tests"]:
        raise ValueError("library shard listing differs from plan")
    integration = item["kind"] == "test"
    output = [*args, *(["--message-format=json"] if integration else []), "--", *filters, "--test-threads=1"]
    executables = set()
    with (path / "tests.log").open("w") as log, subprocess.Popen(
            output, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True) as process:
        for line in process.stdout:
            if integration and line.startswith('{"reason":'):
                msg = json.loads(line)
                if (msg["reason"] == "compiler-artifact" and msg["target"]["kind"] == ["test"]
                        and msg["target"]["name"] == item["target"] and msg.get("executable")):
                    executables.add(Path(msg["executable"]))
                if msg["reason"] != "compiler-message":
                    continue
                line = msg["message"]["rendered"] or line
            log.write(line)
        returncode = process.wait()
    if len(executables) > 1 or (integration and not returncode and not executables):
        raise ValueError("Cargo did not identify one integration executable")
    if executables:
        executable = executables.pop()
        deps = Path(os.environ["CARGO_TARGET_DIR"]).resolve() / profile / "deps"
        if executable.parent.resolve() != deps or executable.is_symlink() or not executable.is_file():
            raise ValueError(f"unexpected integration executable {executable}")
        executable.unlink()
    if returncode:
        raise subprocess.CalledProcessError(returncode, output)
    population(item, listing, (path / "tests.log").read_text())


def run_lane(plan, lane, logs):
    failures = {}
    for item in plan["lanes"][lane]:
        try:
            run_selection(item, plan["profile"], logs)
        except (ValueError, subprocess.CalledProcessError) as error:
            failures[item["id"]] = str(error)
            print(f"{item['id']}: {error}", file=sys.stderr, flush=True)
    if failures:
        write_json(logs / "failures.json", failures)
        raise ValueError(f"failed Cargo selections: {', '.join(failures)}")
    write_receipt(plan, lane, logs)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command", choices=["route", "plan", "run", "verify"])
    parser.add_argument("--profile", choices=LANES)
    parser.add_argument("--plan", type=Path)
    parser.add_argument("--logs", type=Path)
    parser.add_argument("--lane", type=int)
    args = parser.parse_args()
    if args.command == "route":
        base = os.environ.get("CI_BASE", "")
        paths = []
        if base.strip("0"):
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
        metadata = json.loads(subprocess.check_output(
            ["cargo", "metadata", *COMMON, "--no-deps", "--format-version", "1"]))
        write_json(census / "metadata.json", metadata)
        def list_library(item):
            listing = subprocess.check_output([*cargo_args(item, args.profile), "--", "--list"],
                                           text=True, stderr=subprocess.STDOUT)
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
        rebuilt = make_plan(json.loads((census / "metadata.json").read_text()), args.profile, source,
                            LANES[args.profile], weights, lambda item: (census / (item["package"] + ".list")).read_text())
        if plan != rebuilt:
            raise ValueError("stored plan differs from the original metadata and unfiltered library listings")
        print(json.dumps(aggregate(plan, args.logs)))
    elif args.lane is None or not 0 <= args.lane < len(plan["lanes"]):
        parser.error("invalid --lane")
    else:
        run_lane(plan, args.lane, args.logs)


if __name__ == "__main__":
    main()
