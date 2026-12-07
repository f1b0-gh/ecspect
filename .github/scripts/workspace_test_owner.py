#!/usr/bin/env python3
"""Cargo test runner and rustdoc delegate for one workspace member."""
import json
import os
from pathlib import Path
import sys


def main():
    args = sys.argv[1:]
    doc = os.environ["ECSPECT_CI_OWNER_MODE"] == "doc"
    command = [*json.loads(os.environ["ECSPECT_CI_DELEGATE"]), *args]
    if not doc or "--test" in args:
        name = os.environ["CARGO_PKG_NAME"]
        manifest = (Path(os.environ["CARGO_MANIFEST_DIR"]) / "Cargo.toml").resolve(strict=True)
        workspace = Path(os.environ["ECSPECT_CI_WORKSPACE"])
        relative = manifest.relative_to(workspace).as_posix()
        if json.loads(os.environ["ECSPECT_CI_MEMBERS"]).get(name) != relative:
            raise ValueError(f"unrecognized Cargo owner {name}: {relative}")
        selected = name == os.environ["ECSPECT_CI_OWNER"]
        with Path(os.environ["ECSPECT_CI_OWNER_LOG"]).open("a") as log:
            print(json.dumps({"package": name, "manifest": relative, "selected": selected}), file=log)
        if not selected:
            return
    variable, original = json.loads(os.environ["ECSPECT_CI_RESTORE"])
    env = os.environ.copy()
    for key in ("OWNER_MODE", "DELEGATE", "WORKSPACE", "MEMBERS", "OWNER", "OWNER_LOG", "RESTORE"):
        del env["ECSPECT_CI_" + key]
    if original is None:
        env.pop(variable)
    else:
        env[variable] = original
    os.execvpe(command[0], command, env)


if __name__ == "__main__":
    main()
