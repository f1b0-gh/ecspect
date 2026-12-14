"""Generate compile-time Rust test inputs from the selected Nickel checkout."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import re
from subprocess import run


TEST_INPUTS = {
    "ocsf-1.9.0": ("reference/ocsf/1.9.0.ncl", (
        "DHCP_RELAY_CSV_REFERENCE", "SENSOR_CSV_SOURCE", "SMB_RPC_REFERENCE",
        "TUNNEL_PORT_REFERENCE",
    )),
    "reported-dhcp-relay": ("correspondences/native/reported-dhcp-relay.ncl", ("DHCP_RELAY_RULE",)),
    "reported-interface-open-ports": ("correspondences/native/reported-interface-open-ports.ncl", ("PORT_RULE",)),
    "dhcp-relay-registry": ("correspondences/native/dhcp-relay-registry.ncl", ("DHCP_RELAY_CSV_RULE",)),
    "analytic-sensor-owner": ("correspondences/native/reported-analytic-sensor-owner.ncl", ("SENSOR_CSV_RULE",)),
    "smb-dce-rpc-registry": ("correspondences/native/reported-smb-dce-rpc-registry.ncl", ("SMB_RPC_RULE",)),
    "tunnel-interface-registry": ("correspondences/native/tunnel-interface-open-ports-registry.ncl", ("TUNNEL_PORT_RULE",)),
}
TEST_ENV = re.compile(r'\benv!\(\s*"(ECSPECT_TEST_[A-Z0-9_]+)"')


def prepare_test_inputs(view, directory, binary, env):
    source_files = (view / "crates").rglob("*.rs")
    required = {key for path in source_files for key in TEST_ENV.findall(path.read_text())}
    known = {f"ECSPECT_TEST_{key}" for _, keys in TEST_INPUTS.values() for key in keys}
    if unknown := required - known:
        raise ValueError(f"No Nickel source declared for {sorted(unknown)}")
    variables, receipts = {}, {}
    for name, (source, keys) in TEST_INPUTS.items():
        selected = {f"ECSPECT_TEST_{key}" for key in keys} & required
        if not selected:
            continue
        path = directory / f"{name}.json"
        with path.open("xb") as stream:
            run([binary, "inspect", view / source], cwd=view, env=env, stdout=stream, check=True)
        data = path.read_bytes()
        if not isinstance(json.loads(data), dict):
            raise ValueError(f"Expected a Nickel record from {source}")
        receipts[name] = {"source": source, "bytes": len(data), "sha256": sha256(data).hexdigest()}
        variables.update(dict.fromkeys(selected, str(path)))
    return variables, receipts


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("root", "binary", "output", "github-env"):
        parser.add_argument(f"--{name}", type=Path, required=True)
    options = parser.parse_args()
    directory = options.output.resolve()
    if any(char in str(directory) for char in "\r\n"):
        parser.error("output path must fit on one GitHub environment line")
    directory.mkdir()
    variables, receipts = prepare_test_inputs(
        options.root.resolve(strict=True), directory, options.binary.resolve(strict=True), os.environ,
    )
    with options.github_env.open("a", encoding="utf-8") as file:
        for key, value in sorted(variables.items()):
            file.write(f"{key}={value}\n")
    print(json.dumps({"generated_inputs": receipts, "test_environment_keys": sorted(variables)}))


if __name__ == "__main__":
    main()
