"""Rehearse a pair of OCSF source revisions with the operator's pinned toolchain."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import sys
import tarfile
import tempfile

from deprecations import write_deprecations
from schema_diff import encoded, read_schema, write_comparison

STRING_ESCAPES = {code: f"\\x{code:02x}" for code in range(32)}
STRING_ESCAPES.update(str.maketrans({'"': r'\"', "\\": r"\\", "\n": r"\n", "\r": r"\r", "\t": r"\t"}))


def nickel_literal(value):
    if isinstance(value, dict):
        fields = (nickel_literal(key) + "=" + nickel_literal(value[key]) for key in sorted(value))
        return "{" + ",".join(fields) + "}"
    if isinstance(value, list):
        return "[" + ",".join(nickel_literal(item) for item in value) + "]"
    if isinstance(value, str):
        return '"' + value.translate(STRING_ESCAPES).replace("%{", r"\%{") + '"'
    return json.dumps(value, allow_nan=False)


def git(repo, *parts):
    return subprocess.check_output(["git", "-C", repo, *parts], stderr=subprocess.PIPE)


def resolve_release(repo, version, ref):
    if re.fullmatch(r"[a-fA-F0-9]{40}", ref):
        spec = ref
    else:
        spec = f"refs/tags/{ref}"
        if subprocess.run(["git", "check-ref-format", spec], capture_output=True).returncode:
            raise ValueError(f"{ref!r} must be a tag or full commit")
    try:
        commit = git(repo, "rev-parse", "--verify", spec + "^{commit}").decode().strip()
    except subprocess.CalledProcessError as error:
        raise ValueError(f"{ref!r} must be a tag or full commit present in the checkout") from error
    declared = json.loads(git(repo, "show", f"{commit}:version.json"))["version"]
    if version != declared:
        raise ValueError(f"{ref!r} at {commit} declares {declared}, expected {version}")
    return {"ref": ref, "commit": commit, "version": version}


def source_tree(repo, release, directory):
    directory.mkdir()
    with tempfile.TemporaryFile(dir=directory.parent) as archive:
        subprocess.run(["git", "-C", repo, "archive", release["commit"]], stdout=archive, check=True)
        archive.seek(0)
        with tarfile.open(fileobj=archive) as source:
            source.extractall(directory, filter="data")


def compiled(compiler, source, extensions, result, version):
    args = [compiler]
    for path in extensions:
        args.extend(["-e", path])
    with result.open("wb") as out, result.with_suffix(".log").open("wb") as log:
        subprocess.run([*args, source], stdout=out, stderr=log, check=True)
    value = read_schema(result)
    if value["version"] != version:
        raise ValueError(f"{result.name} declares {value['version']}, expected {version}")
    return value


def file_hash(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def extension_inputs(roots):
    return [
        {"directory": str(root), "json_sha256": {file.relative_to(root).as_posix(): file_hash(file)
         for file in sorted(root.rglob("*.json"))}}
        for root in roots
    ]


def compare_pair(args, output, receipt):
    repo = args.repo.resolve(strict=True)
    before = resolve_release(repo, *args.before)
    receipt["before"] = before
    after = resolve_release(repo, *args.after)
    receipt["after"] = after
    receipt["compiler"] = subprocess.check_output([args.compiler, "--version"], text=True).strip()
    receipt["validator"] = subprocess.check_output(
        [args.validator_python, "-c", "from importlib.metadata import version; print(version('ocsf-lib'))"],
        text=True,
    ).strip()
    with (output / "upstream.patch").open("wb") as patch:
        subprocess.run(["git", "-C", repo, "diff", "--find-renames", before["commit"], after["commit"]],
                       stdout=patch, check=True)
    receipt["patch_sha256"] = file_hash(output / "upstream.patch")

    with tempfile.TemporaryDirectory(prefix="ocsf-upgrade-", dir=args.scratch_parent) as temp:
        scratch = Path(temp)
        documents = {}
        combined = {}
        for role, release, extensions in (("before", before, args.before_extensions),
                                          ("after", after, args.after_extensions)):
            source = scratch / role
            source_tree(repo, release, source)
            base_path = output / f"{role}.compiled.json"
            base = compiled(args.compiler, source, [], base_path, release["version"])
            release["compiled_sha256"] = file_hash(base_path)
            release["canonical_sha256"] = hashlib.sha256(encoded(base)).hexdigest()
            reference = output / f"{role}.ncl"
            reference.write_bytes((nickel_literal(base) + "\n").encode())
            release["nickel_sha256"] = file_hash(reference)
            documents[role] = base
            if extensions:
                roots = [path.resolve(strict=True) for path in extensions]
                if not all(path.is_dir() for path in roots):
                    raise ValueError("extension arguments must be parent directories")
                initial = extension_inputs(roots)
                combined_path = output / f"{role}.combined.json"
                combined[role] = compiled(args.compiler, source, roots, combined_path, release["version"])
                if extension_inputs(roots) != initial:
                    raise ValueError(f"{role} extension sources changed during compilation")
                release["extensions"] = initial
                release["combined_sha256"] = file_hash(combined_path)
                write_comparison(base, combined[role], output / f"{role}-extension-changes")
            else:
                combined[role] = base
        manifest = write_comparison(documents["before"], documents["after"], output / "comparison")
        receipt["base_changes"] = manifest["total"]
        receipt["deprecations"] = write_deprecations(documents["before"], documents["after"], output / "deprecations.json")
        if args.before_extensions or args.after_extensions:
            extended = write_comparison(combined["before"], combined["after"], output / "combined-comparison")
            receipt["combined_changes"] = extended["total"]
            receipt["combined_deprecations"] = write_deprecations(
                combined["before"], combined["after"], output / "combined-deprecations.json"
            )
        with (output / "upstream-compatibility.log").open("wb") as log:
            validation = subprocess.run(
                [args.validator_python, "-m", "ocsf.validate.compatibility", scratch / "before", scratch / "after"],
                stdout=log, stderr=subprocess.STDOUT,
            )
        receipt["compatibility_exit"] = validation.returncode
        if validation.returncode:
            raise ValueError("upstream compatibility checks failed; inspect upstream-compatibility.log")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, required=True, help="local upstream ocsf-schema Git checkout")
    parser.add_argument("--from", dest="before", nargs=2, metavar=("VERSION", "TAG_OR_COMMIT"), required=True)
    parser.add_argument("--to", dest="after", nargs=2, metavar=("VERSION", "TAG_OR_COMMIT"), required=True)
    parser.add_argument("--compiler", required=True, help="pinned ocsf-schema-compiler executable")
    parser.add_argument("--validator-python", required=True, help="Python with the pinned ocsf-lib installed")
    parser.add_argument("--from-extensions", dest="before_extensions", type=Path, action="append", default=[])
    parser.add_argument("--to-extensions", dest="after_extensions", type=Path, action="append", default=[])
    parser.add_argument("--scratch-parent", type=Path, help="existing directory for automatically removed source trees")
    parser.add_argument("--output", type=Path, required=True, help="new private evidence directory")
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(mode=0o700)
    receipt = {"format_version": 1, "status": "incomplete"}
    try:
        compare_pair(args, output, receipt)
        receipt["status"] = "passed"
    except (OSError, ValueError, KeyError, subprocess.SubprocessError, tarfile.TarError) as error:
        receipt.update(status="failed", error=str(error))
        print(error, file=sys.stderr)
    finally:
        (output / "receipt.json").write_text(json.dumps(receipt, indent=2) + "\n")
    print(output / "receipt.json")
    return 0 if receipt["status"] == "passed" else 1


if __name__ == "__main__":
    sys.exit(main())
