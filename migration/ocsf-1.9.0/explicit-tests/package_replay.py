"""Verify the independently built 1.9 package admission repair and its original controls."""
import hashlib
import json
import tarfile

from run_case import digest


FOCUSED = (
    "composition::composition_scopes_retained_profile_names_by_domain",
    "composition::composition_reserves_package_profile_names_across_domains",
    "composition::composition_rejects_object_and_profile_name_collisions_with_distinct_ids",
)
WHOLE = "full_catalogue::whole_catalogue_composition_replay_and_dataset"
CORRECTED_FILES = {
    "crates/ecspect-core/src/packages/admission.rs",
    "crates/ecspect-core/tests/packages/composition.rs",
}


def verify(directory, original_archive_sha256):
    archive = directory / "terminal.tgz"
    with tarfile.open(archive, "r:gz") as packed:
        raw = json.load(packed.extractfile("result.json"))
        pins = json.load(packed.extractfile("pins.json"))
        stages = json.load(packed.extractfile("stages.json"))
        if (stages != raw["stages"] or pins["source"] != raw["source"]
                or pins["original_source_archive_sha256"] != original_archive_sha256
                or raw["original_f396_archive_sha256"] != original_archive_sha256
                or set(raw["source"]) != CORRECTED_FILES
                or raw["original_core_sha256"] != raw["locked_dependencies_sha256"]["ecspect_core"]
                or raw["repaired_core_sha256"] == raw["original_core_sha256"]):
            raise ValueError("package replay source or compile-stage identity differs")
        for path, hashes in raw["source"].items():
            if digest(directory / path) != hashes["corrected"] or hashes["corrected"] == hashes["original"]:
                raise ValueError(f"package replay correction differs at {path}")
        tests = {f"original-{i}": (name, 101 if i == 0 else 0) for i, name in enumerate(FOCUSED)}
        tests.update({f"corrected-{i}": (name, 0) for i, name in enumerate((*FOCUSED, WHOLE))})
        build = {"build-original-test", "build-corrected-core", "build-corrected-test"}
        if len(stages) != len(build) + len(tests) or {s["name"] for s in stages} != build | tests.keys():
            raise ValueError("package replay stage population differs")
        checks = {}
        for stage in stages:
            name = stage["name"]
            log = packed.extractfile(name + ".log").read()
            if hashlib.sha256(log).hexdigest() != stage["log_sha256"]:
                raise ValueError(f"{name} package replay log checksum differs")
            if name in build:
                if stage["exit"] != 0:
                    raise ValueError(f"{name} package compile failed")
                continue
            test, expected_exit = tests[name]
            command = stage["command"]
            flags = ["--ignored"] if test == WHOLE else []
            if command[1:] != flags + ["--exact", test, "--nocapture", "--test-threads=1"]:
                raise ValueError(f"{name} did not select the specified single test")
            lines = log.decode().splitlines()
            terminal = ("test result: ok. 1 passed; 0 failed; 0 ignored;" if expected_exit == 0
                        else "test result: FAILED. 0 passed; 1 failed; 0 ignored;")
            if stage["exit"] != expected_exit or sum(line.startswith(terminal) for line in lines) != 1:
                raise ValueError(f"{name} package single-test outcome differs")
            if expected_exit and 'profile ownership collision: aggregate_window' not in log.decode():
                raise ValueError("original regression control failed for a different reason")
            checks[name] = {"test": test, "exit": expected_exit, "log_sha256": stage["log_sha256"]}
            if test == WHOLE:
                prefix = "test " + WHOLE + " ... "
                [observation] = [json.loads(line[len(prefix):]) for line in lines if line.startswith(prefix)]
                if (observation["event_validation_without_sources"] is not True
                        or observation["acquisition_removed_before_replay"] is not True
                        or observation["maintained_nickel_files"] <= 0):
                    raise ValueError("whole-catalogue replay did not exercise the retained source boundary")
    return {
        "original_source_archive_sha256": original_archive_sha256, "source_files": raw["source"],
        "repair_patch_sha256": digest(directory / "original-to-corrected.patch"),
        "original_core_sha256": raw["original_core_sha256"], "repaired_core_sha256": raw["repaired_core_sha256"],
        "original_test_executable_sha256": raw["test_original_sha256"],
        "repaired_test_executable_sha256": raw["test_repaired_sha256"],
        "verified_terminal_archive_sha256": digest(archive), "checks": checks, "whole_catalogue": observation,
    }
