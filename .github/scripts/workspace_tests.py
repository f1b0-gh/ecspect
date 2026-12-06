"""List and run the complete CI workspace selection with bounded linked artifacts."""

from collections import defaultdict
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys


def integration_batches(metadata, width=4):
    members = set(metadata["workspace_members"])
    targets = defaultdict(set)
    for package in metadata["packages"]:
        if package["id"] in members:
            for target in package["targets"]:
                if target["test"] and target["kind"] == ["test"]:
                    targets[target["name"]].add(package["id"])
    names = sorted(targets)
    for start in range(0, len(names), width):
        batch = names[start:start + width]
        yield batch, {(package, name) for name in batch for package in targets[name]}


def cargo(args, log, selected=()):
    executables = {}
    with subprocess.Popen(["cargo", *args], stdout=subprocess.PIPE,
                          stderr=subprocess.STDOUT, text=True) as process:
        for line in process.stdout:
            if selected and line.startswith('{"reason":'):
                message = json.loads(line)
                if message["reason"] == "compiler-artifact":
                    target = message["target"]
                    key = (message["package_id"], target["name"])
                    if target["kind"] == ["test"] and key in selected:
                        executables[key] = Path(message["executable"])
                if message["reason"] != "compiler-message":
                    continue
                line = message["message"]["rendered"] or line
            log.write(line)
            sys.stdout.write(line)
        if process.wait():
            raise subprocess.CalledProcessError(process.returncode, process.args)
    if set(executables) != set(selected):
        raise ValueError("Cargo did not report every selected integration executable")
    return executables.values()


def run():
    target = Path(os.environ["CARGO_TARGET_DIR"]).resolve(strict=True)
    profile = os.environ["CI_PROFILE"]
    if profile not in ("debug", "release"):
        raise ValueError("expected debug or release")
    logs = Path(os.environ["CI_LOG_DIR"])
    common = ["--workspace", "--locked", "--offline", "--all-features"]
    if profile == "release":
        common.append("--release")
    metadata = json.loads(subprocess.check_output(
        ["cargo", "metadata", "--locked", "--offline", "--all-features", "--no-deps", "--format-version", "1"]))
    with (logs / "list.log").open("x") as listing, (logs / "tests.log").open("x") as results:
        # Cargo normally builds examples when no targets are specified.
        cargo(["build", *common, "--examples"], results)
        for names, selected in integration_batches(metadata):
            options = [flag for name in names for flag in ("--test", name)]
            print(f"Listing {names}, free bytes: {shutil.disk_usage(target).free}", flush=True)
            cargo(["test", *common, *options, "--", "--list"], listing)
            built = cargo(["test", *common, *options, "--message-format=json", "--", "--test-threads=1"],
                          results, selected)
            for path in built:
                if path.parent.resolve() != target / profile / "deps" or path.is_symlink() or not path.is_file():
                    raise ValueError(f"unexpected integration executable {path}")
                path.unlink()
        for options in (["--lib", "--bins"], ["--doc"]):
            cargo(["test", *common, *options, "--", "--list"], listing)
            cargo(["test", *common, *options, "--", "--test-threads=1"], results)


if __name__ == "__main__":
    run()
