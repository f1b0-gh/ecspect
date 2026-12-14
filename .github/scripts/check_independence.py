#!/usr/bin/env python3
"""Build graph gate. Historical evidence is data, never a runtime fallback.

Pass the output of `cargo metadata --locked --format-version 1` explicitly.
This is a migration/CI tool, not a Rust runtime dependency or Nickel sandbox.
"""
import argparse
import json
import re
from pathlib import Path


def check(root, metadata):
    root = root.resolve()
    problems = []
    for package in metadata["packages"]:
        if package["source"] is None:
            manifest = Path(package["manifest_path"]).resolve()
            if not manifest.is_relative_to(root):
                problems.append(f"external path dependency: {package['name']}: {manifest}")
    for area in ("crates", "catalogue", "correspondences", "reference", "site"):
        directory = root / area
        if not directory.exists():
            continue
        for path in directory.rglob("*"):
            if any(part in {"node_modules", "dist", ".astro", ".generated"} for part in path.relative_to(root).parts):
                continue
            if path.is_symlink():
                problems.append(f"source symlink: {path.relative_to(root)}")
            if path.suffix not in {".rs", ".toml", ".ncl", ".mjs", ".ts", ".astro"} or not path.is_file():
                continue
            text = path.read_text()
            patterns = []
            if path.suffix == ".ncl":
                patterns = [r'\bimport\s+"([^"\n]+)"']
            elif path.suffix == ".rs":
                patterns = [r'\binclude(?:_str|_bytes)?!\s*\(\s*"([^"\n]+)"', r'#\[path\s*=\s*"([^"\n]+)"\]']
            for pattern in patterns:
                for match in re.finditer(pattern, text):
                    target = (path.parent / match.group(1)).resolve()
                    if not target.is_relative_to(root) or not target.is_file():
                        problems.append(f"external or missing literal source: {path.relative_to(root)}: {match.group(1)}")
            # Historical audit narratives in Nickel may mention old paths;
            # only imports of them are executable dependencies.
            for number, line in enumerate(text.splitlines(), 1):
                is_reference = path.suffix != ".ncl" or "import " in line
                if is_reference and any(term in line for term in ("ecspect-old/", "ecspect-nickel-sdk/", "../../../ecspect/", "/home/fimbault/")):
                    problems.append(f"legacy/local path in source: {path.relative_to(root)}:{number}")
    return problems


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--metadata", type=Path, required=True)
    args = parser.parse_args()
    problems = check(args.root, json.loads(args.metadata.read_text()))
    print(json.dumps({"independent_source_graph": not problems, "diagnostics": problems}, indent=2))
    raise SystemExit(bool(problems))


if __name__ == "__main__":
    main()
