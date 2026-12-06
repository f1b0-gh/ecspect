"""Reproduce an explicitly authorized release-specific context amendment."""
import argparse
import gzip
import hashlib
import io
import json
from pathlib import Path
import shutil
import tarfile


def apply(base, amendment, output):
    inventory = json.loads((base / "inventory.json").read_bytes())
    original = base / "witnesses.tar.gz"
    if (inventory["source_commit"] != amendment["source_commit"]
            or hashlib.sha256(original.read_bytes()).hexdigest() != inventory["fixture_archive_sha256"]):
        raise ValueError("amendment does not target this frozen fixture")
    output.mkdir(parents=True, exist_ok=False)
    archive = output / "witnesses.tar.gz"
    changed = set()
    with tarfile.open(original, "r:gz") as source, archive.open("wb") as stream:
        with gzip.GzipFile(fileobj=stream, mode="wb", mtime=0, filename="") as gz:
            with tarfile.open(fileobj=gz, mode="w|") as packed:
                for name, pin in sorted(inventory["fixture_members"].items()):
                    data = source.extractfile(name).read()
                    if hashlib.sha256(data).hexdigest() != pin:
                        raise ValueError(f"{name} source digest mismatch")
                    member = amendment["members"].get(name)
                    if member:
                        if pin != member["original_sha256"]:
                            raise ValueError(f"{name} original pin mismatch")
                        payload = json.loads(data)
                        selected = [route for family in payload["families"]
                                    if family["source"]["class"] == amendment["source_class"]
                                    and family["source"]["class_uid"] == amendment["source_class_uid"]
                                    for route in family["routes"] if route["activity"] == amendment["activity"]]
                        if len(selected) != 1 or selected[0]["context"] != amendment["original_context"]:
                            raise ValueError(f"{name} source-owned context changed")
                        selected[0]["context"] = amendment["replacement_context"]
                        data = (json.dumps(payload, indent=2, ensure_ascii=False) + "\n").encode()
                        pin = hashlib.sha256(data).hexdigest()
                        if pin != member["amended_sha256"]:
                            raise ValueError(f"{name} amended digest mismatch")
                        inventory["fixture_members"][name] = pin
                        changed.add(name)
                    entry = tarfile.TarInfo(name)
                    entry.size, entry.mode = len(data), 0o644
                    packed.addfile(entry, io.BytesIO(data))
    if changed != set(amendment["members"]):
        raise ValueError("unapplied fixture member amendments")
    inventory["fixture_archive_sha256"] = hashlib.sha256(archive.read_bytes()).hexdigest()
    (output / "inventory.json").write_text(json.dumps(inventory, indent=2, ensure_ascii=False) + "\n")
    shutil.copyfile(base / "run_case.py", output / "run_case.py")
    if inventory.get("supplemental_members"):
        shutil.copytree(base / "supplemental", output / "supplemental")
    return inventory


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--amendment", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    apply(Path(__file__).resolve().parent, json.loads(args.amendment.read_bytes()), args.output)
