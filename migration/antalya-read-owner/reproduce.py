"""Export a source-bound query, run the pinned ClickHouse image and encode its verified response."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile

IMAGE = "altinity/clickhouse-server@sha256:aec9534624af9142abe87aab1b51ff5bcca9e74ca3b7e58fead2c1ec5e157cdf"
IMAGE_ID = "sha256:f54afc69b02969f2f5ff65f67ac57be457e784e678e2cec5d99082db2158e96d"
SUITE = Path(__file__).resolve().parent


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, sort_keys=True) + "\n")


def query(request, response):
    case = json.loads(request.read_bytes())
    if case["name"] != "exact":
        raise ValueError("the read-owner generator requires the exact two-row case")
    image_id = subprocess.check_output(
        ["docker", "image", "inspect", "--format", "{{.Id}}", IMAGE], text=True
    ).strip()
    if image_id != IMAGE_ID:
        raise ValueError("ClickHouse image identity changed")
    command = [
        "docker", "run", "--rm", "--pull=never", "--network", "none",
        "--memory", "1g", "--cpus", "1", "--entrypoint", "clickhouse", IMAGE,
        "local", "--max_threads", "1", "--max_memory_usage", "300000000",
        "--max_execution_time", "30", "--output_format_json_quote_64bit_integers", "0",
        "--output_format_json_named_tuples_as_objects", "0",
    ]
    for key, value in case["parameters"].items():
        command.extend(["--param_" + key, value])
    sql = case["ddl"] + ";\n" + case["command"] + "\n;\n" + case["sql"] + " FORMAT JSONEachRow;"
    data = subprocess.check_output([*command, "--query", sql], timeout=90)
    if len(data.splitlines()) != 2:
        raise ValueError("ClickHouse returned an unexpected row count")
    response.write_bytes(data)


def compile_program(args, root, name, libraries, env):
    binary = root / name
    template = SUITE / (name + ".rs")
    source = root / template.name
    shutil.copyfile(template, source)
    command = [args.rustc, "--edition=2024", "-D", "warnings", "-C", "strip=symbols"]
    for directory in args.deps:
        command.extend(["-L", "dependency=" + str(directory)])
    for name in libraries:
        # The SDK reexports ecspect-core. This uses exactly its Cargo-selected core
        # when the target cache contains multiple core feature sets.
        package = "ecspect_sdk_core" if name == "ecspect_core" else name
        for directory in args.deps:
            choices = list(directory.glob("lib" + package + "-*.rlib"))
            if choices:
                break
        if len(choices) != 1:
            raise ValueError(f"expected one {package} library in the selected Cargo profile")
        command.extend(["--extern", name + "=" + str(choices[0])])
    subprocess.run([*command, source, "-o", binary], env=env, check=True)
    return binary


def sdk_phase(args):
    toolchain = subprocess.check_output([args.rustc, "--version"], text=True).split()
    if toolchain[:2] != ["rustc", "1.99.1"]:
        raise ValueError("Rust 1.99.1 is required")
    sdk = args.source.resolve() / "crates/ecspect-sdk-core"
    args.deps = [directory.resolve() for directory in args.deps]
    with tempfile.TemporaryDirectory(prefix="ecspect-read-owner-") as directory:
        root = Path(directory)
        shutil.copyfile(sdk / "tests/native_observation_fixtures/query.rs", root / "query.rs")
        env = dict(os.environ, ECSPECT_TEST_RUN=directory, TMPDIR=directory, CARGO_MANIFEST_DIR=str(sdk))
        engine = compile_program(args, root, "engine", ["ecspect_core", "ecspect_sdk_core", "serde_json"], env)
        if args.phase == "export":
            cases = json.loads(subprocess.check_output([engine], env=env))
            case, = [case for case in cases if case["name"] == "exact"]
            write_json(args.request, case)
            return
        verdict = json.loads(subprocess.check_output([engine, "exact", args.response.resolve()], env=env))
        if verdict != {"accepted": True, "case": "exact", "excess": 0, "physical": 2}:
            raise ValueError("the source SDK did not verify both physical rows")
        generator = compile_program(args, root, "fixtures", ["arrow_array", "arrow_schema", "arrow_ipc", "serde_json"], env)
        args.output.mkdir()
        metadata = json.loads(subprocess.check_output([generator, args.response.resolve(), args.output.resolve()], env=env))
        old = json.loads((sdk / "tests/native_observation_fixtures/read_owner/manifest.json").read_bytes())
        for new, before in zip(metadata, old, strict=True):
            if new != {key: value for key, value in before.items() if key != "sha256"}:
                raise ValueError("IPC framing or row population changed")
            new["sha256"] = sha(args.output / (new["name"] + ".arrow"))
        (args.output / "manifest.json").write_text(json.dumps(metadata, indent=2) + "\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    phases = parser.add_subparsers(dest="phase", required=True)
    for name in ("export", "query", "encode"):
        phase = phases.add_parser(name)
        if name != "query":
            phase.add_argument("--source", type=Path, required=True)
            phase.add_argument("--deps", type=Path, action="append", required=True)
            phase.add_argument("--rustc", default="rustc")
        if name != "encode":
            phase.add_argument("--request", type=Path, required=True)
        if name != "export":
            phase.add_argument("--response", type=Path, required=True)
        if name == "encode":
            phase.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    if args.phase == "query":
        query(args.request, args.response)
    else:
        sdk_phase(args)


if __name__ == "__main__":
    main()
