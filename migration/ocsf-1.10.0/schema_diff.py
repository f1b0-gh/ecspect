"""Generate reviewable, reversible changes between two compiled OCSF schemas."""

import argparse
import hashlib
import json
from pathlib import Path
from tempfile import TemporaryDirectory


def encoded(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"), allow_nan=False).encode()


def unique_object(items):
    result = {}
    for key, value in items:
        if key in result:
            raise ValueError(f"duplicate JSON key {key!r}")
        result[key] = value
    return result


def read_schema(path):
    value = json.loads(path.read_bytes(), object_pairs_hook=unique_object)
    if not isinstance(value, dict) or not isinstance(value.get("version"), str):
        raise ValueError(f"missing compiled schema version in {path}")
    return value


def difference(operation, parts, **values):
    pointer = "/" + "/".join(part.replace("~", "~0").replace("/", "~1") for part in parts)
    prose = parts[-1] in {"caption", "description"} and all(isinstance(v, str) for v in values.values())
    return {"op": operation, "path": pointer, "kind": "editorial" if prose else "schema", **values}


def compare(old, new, parts=()):
    if isinstance(old, dict) and isinstance(new, dict):
        for key in sorted(old.keys() | new.keys()):
            path = (*parts, key)
            if key not in old:
                yield difference("add", path, after=new[key])
            elif key not in new:
                yield difference("remove", path, before=old[key])
            else:
                yield from compare(old[key], new[key], path)
    elif type(old) is not type(new) or encoded(old) != encoded(new):
        yield difference("replace", parts, before=old, after=new)


def section_for(pointer):
    parts = pointer.split("/")[1:]
    if parts[:2] == ["objects", "observable"] or (parts[-1] == "observable" and "attributes" in parts):
        return "observables"
    return parts[0] if parts[0] in {"categories", "classes", "dictionary", "extensions", "objects", "profiles"} else "metadata"


def write_comparison(old, new, output):
    if output.exists():
        raise FileExistsError(output)
    with TemporaryDirectory(prefix=".ocsf-diff-", dir=output.parent) as scratch:
        pages = Path(scratch) / "comparison"
        pages.mkdir()
        manifest = write_pages(old, new, pages)
        pages.rename(output)
    return manifest


def write_pages(old, new, output):
    manifest = {"format_version": 1, "from_version": old["version"], "to_version": new["version"],
                "before_sha256": hashlib.sha256(encoded(old)).hexdigest(),
                "after_sha256": hashlib.sha256(encoded(new)).hexdigest(), "total": 0, "sections": {}}
    sections = {}
    for change in compare(old, new):
        sections.setdefault(section_for(change["path"]), []).append(change)
    for name, changes in sorted(sections.items()):
        section = {"total": len(changes), "ops": {"add": 0, "remove": 0, "replace": 0},
                   "kinds": {"editorial": 0, "schema": 0}, "files": []}
        for change in changes:
            section["ops"][change["op"]] += 1
            section["kinds"][change["kind"]] += 1
        for offset in range(0, len(changes), 100):
            filename = f"{name}-{offset // 100 + 1:04d}.json"
            (output / filename).write_bytes(encoded(changes[offset:offset + 100]) + b"\n")
            section["files"].append(filename)
        manifest["sections"][name] = section
        manifest["total"] += len(changes)
    (output / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before", type=Path)
    parser.add_argument("after", type=Path)
    parser.add_argument("output", type=Path, help="a new output directory")
    args = parser.parse_args()
    manifest = write_comparison(read_schema(args.before), read_schema(args.after), args.output)
    print(f'{manifest["total"]} changes in {args.output / "manifest.json"}')


if __name__ == "__main__":
    main()
