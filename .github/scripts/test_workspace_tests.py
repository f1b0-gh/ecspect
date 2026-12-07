"""Contract tests for the hosted Cargo inventory, its shards and their evidence."""
import copy
from pathlib import Path
import tempfile
import unittest

import workspace_tests as work


def target(name, kind, doctest=False):
    return {"name": name, "kind": [kind], "test": True, "doctest": doctest}


def package(name, targets):
    return {"id": f"path+{name}", "name": name, "targets": targets, "manifest_path": f"/fixture/{name}/Cargo.toml"}


def inventory():
    packages = [package("a", [target("a", "lib", True), target("shared", "test")]),
                package("b", [target("b", "bin"), target("shared", "test")])]
    return {"workspace_members": [p["id"] for p in packages], "packages": packages, "workspace_root": "/fixture"}


def listing(names):
    return ("     Running src/lib.rs (/target/debug/deps/a-abcd)\n"
            + "".join(f"{name}: test\n" for name in names) + f"{len(names)} tests, 0 benchmarks\n")


def results(outcomes):
    passed = sum(status == "ok" for _, status in outcomes)
    return ("     Running src/lib.rs (/target/debug/deps/a-abcd)\n"
            + "".join(f"test {name} ... {status}\n" for name, status in outcomes)
            + f"test result: ok. {passed} passed; 0 failed; {len(outcomes)-passed} ignored;\n")


def record_owner(folder, package):
    import json
    row = json.dumps({"package": package, "manifest": f"{package}/Cargo.toml", "selected": True}) + "\n"
    for phase in ("list", "tests"):
        (folder / (phase + ".owners.jsonl")).write_text(row)


class InventoryTests(unittest.TestCase):
    def plan(self, data=None, names=None):
        names = names if names is not None else [f"a_{i:02}" for i in range(19)]
        return work.make_plan(data or inventory(), "debug", "sha1", 2, {"b-test-shared": [90, 12]},
                              lambda _: listing(names))

    def test_exact_library_partition_and_unique_package_targets(self):
        plan = self.plan()
        selections = [s for lane in plan["lanes"] for s in lane]
        batches = [s["tests"] for s in selections if s["kind"] == "lib"]
        self.assertEqual(sorted(len(batch) for batch in batches), [3, 8, 8])
        self.assertEqual(sorted(t for batch in batches for t in batch), [f"a_{i:02}" for i in range(19)])
        self.assertEqual({s["package"] for s in selections if s["target"] == "shared"}, {"a", "b"})
        self.assertEqual({s["kind"] for s in selections}, {"test", "doc", "bin", "lib"})
        data = inventory()
        data["packages"].reverse()
        self.assertEqual(self.plan(data), plan)
        self.assertIn("b-test-shared", {s["id"] for s in plan["lanes"][0]})

    def test_empty_and_duplicate_inventory(self):
        data = inventory()
        data["packages"][0]["targets"].append(target("shared", "test"))
        with self.assertRaises(ValueError):
            self.plan(data)
        with self.assertRaises(ValueError):
            self.plan(names=["repeat", "repeat"])
        with self.assertRaises(ValueError):
            self.plan({"packages": [], "workspace_members": []})
        plan = self.plan(names=[])
        self.assertEqual([s["tests"] for lane in plan["lanes"] for s in lane if s["kind"] == "lib"], [[]])

    def test_raw_results_and_filters(self):
        selection = {"kind": "lib", "tests": ["aaa", "bbb"]}
        raw = listing(["aaa", "bbb"])
        self.assertEqual(work.population(selection, raw, results([("aaa", "ok"), ("bbb", "ignored")]))["ignored"], 1)
        for text in [results([("aaa", "ok")]), results([("aaa", "ok"), ("aaa", "ok")]),
                     results([("aaa", "ok"), ("bbb", "ignored")]) + "test result: FAILED. 1 failed;\n", ""]:
            with self.assertRaises(ValueError):
                work.population(selection, raw, text)
        with self.assertRaises(ValueError):
            work.population({"kind": "lib", "tests": ["ccc"]}, raw, results([]))
        self.assertEqual(work.population({}, listing([]), results([]))["passed"], 0)
        for raw, actual in [("", results([])), (listing([]), ""), (listing([]), results([("extra", "ok")])),
                            (listing([]), results([]) + "test result: FAILED. 0 passed; 1 failed;")]:
            with self.assertRaises(ValueError):
                work.population({}, raw, actual)

    def test_aggregate_requires_every_lane_and_selection_from_same_plan(self):
        plan = self.plan(names=["unique"])
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for i, lane in enumerate(plan["lanes"]):
                path = root / f"rust-debug-lane-{i}"
                path.mkdir()
                for s in lane:
                    folder = path / s["id"]
                    folder.mkdir()
                    record_owner(folder, s["package"])
                    names = s.get("tests", [])
                    (folder / "list.log").write_text(listing(names))
                    (folder / "tests.log").write_text(results([(n, "ok") for n in names]))
                work.write_receipt(plan, i, path)
            self.assertEqual(work.aggregate(plan, root, inventory())["selections"], 5)
            changed = copy.deepcopy(plan)
            changed["source"] = "another"
            with self.assertRaises(ValueError):
                work.aggregate(changed, root, inventory())
            (root / "rust-debug-lane-1" / "receipt.json").unlink()
            with self.assertRaises((ValueError, FileNotFoundError)):
                work.aggregate(plan, root, inventory())

    def test_duplicate_named_case_across_distinct_library_shards(self):
        plan = self.plan(names=["same"])
        group = next(s for lane in plan["lanes"] for s in lane if s["kind"] == "lib")
        repeated = dict(group, id=group["id"]+"-another")
        plan["lanes"][1].append(repeated)
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            for i, lane in enumerate(plan["lanes"]):
                path = root / f"rust-debug-lane-{i}"
                path.mkdir()
                for s in lane:
                    folder = path / s["id"]
                    folder.mkdir()
                    record_owner(folder, s["package"])
                    names = s.get("tests", [])
                    (folder / "list.log").write_text(listing(names))
                    (folder / "tests.log").write_text(results([(n, "ok") for n in names]))
                work.write_receipt(plan, i, path)
            with self.assertRaisesRegex(ValueError, "duplicate named"):
                work.aggregate(plan, root, inventory())

    def test_failed_selection_still_runs_its_lane_siblings(self):
        import subprocess
        from unittest.mock import patch

        lane = [{"id": name} for name in ("red", "green")]
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            plan = {"lanes": [lane], "profile": "debug"}
            with patch.object(work, "run_selection", create=True,
                              side_effect=[subprocess.CalledProcessError(101, "cargo"), None]) as run:
                with self.assertRaisesRegex(ValueError, "red"):
                    work.run_lane(plan, 0, root, inventory())
                self.assertEqual([c.args[0]["id"] for c in run.call_args_list], ["red", "green"])
                self.assertFalse((root / "receipt.json").exists())

    def test_cleanup_confined_to_cargo_reported_target_in_both_layouts(self):
        item = {"package": "fixture-pkg", "target": "one-test"}
        fingerprint = "0123456789abcdef"
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            profile = root / "debug"
            build = profile / "build" / item["package"] / fingerprint / "out"
            for folder in (profile / "deps", build):
                folder.mkdir(parents=True)
                executable = folder / ("one_test-" + fingerprint)
                executable.touch()
                work.remove_integration(executable, item, profile)
                self.assertFalse(executable.exists())
            for path in (root / ("one_test-" + fingerprint), build / "unrelated",
                         profile / "build" / "other" / fingerprint / "out" / ("one_test-" + fingerprint)):
                path.parent.mkdir(parents=True, exist_ok=True)
                path.touch()
                with self.assertRaises(ValueError):
                    work.remove_integration(path, item, profile)
                self.assertTrue(path.exists())
            link = build / ("one_test-" + fingerprint)
            link.symlink_to(root / ("one_test-" + fingerprint))
            with self.assertRaises(ValueError):
                work.remove_integration(link, item, profile)
            self.assertTrue(link.is_symlink())

    def test_format_uses_explicit_workspace_members_including_new_crate(self):
        data = inventory()
        added = package("new-owner", [])
        data["packages"].extend([added, package("external", [])])
        data["workspace_members"].append(added["id"])
        self.assertEqual(work.format_command(data),
                         ["cargo", "fmt", "-p", "a", "-p", "b", "-p", "new-owner", "--", "--check"])

    def test_compute_routing(self):
        for event in ("push", "pull_request"):
            self.assertFalse(work.full_run(event, ["site/src/view.astro"]))
            self.assertTrue(work.full_run(event, ["site/a", "crates/new/build.rs"]))
            self.assertTrue(work.full_run(event, ["knowledge/sources.json"]))
            self.assertTrue(work.full_run(event, []))
        self.assertFalse(work.full_run("pull_request", [".github/workflows/rust.yml"]))
        self.assertTrue(work.full_run("push", [".github/workflows/rust.yml"]))
        self.assertTrue(work.full_run("workflow_dispatch", ["site/LICENSE"]))


class CargoFixtureTests(unittest.TestCase):
    def test_commands_in_two_profiles_and_detect_damaged_evidence(self):
        import json
        import os
        import subprocess
        import sys

        script = str(Path(work.__file__).resolve())
        with tempfile.TemporaryDirectory() as d:
            root = Path(d)
            env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"), CARGO_TERM_COLOR="never")
            def run(args, **options):
                result = subprocess.run(args, cwd=root, env=env, capture_output=True, text=True)
                if options.get("check", True) and result.returncode:
                    diagnostics = [result.stdout, result.stderr]
                    if "--logs" in args:
                        logs = Path(args[args.index("--logs") + 1])
                        for file in sorted(logs.glob("*/*.log")):
                            diagnostics.extend([str(file.relative_to(root)), file.read_text()[-4000:]])
                    self.fail(f"{args} returned {result.returncode}\n" + "\n".join(diagnostics))
                return result
            (root / "Cargo.toml").write_text('[package]\nname="hosted-fixture"\nversion="0.1.0"\nedition="2021"\n[workspace]\nmembers=["empty","bridge"]\n[dependencies]\nbridge={path="bridge"}\n')
            (root / "bridge/src").mkdir(parents=True)
            (root / "bridge/Cargo.toml").write_text(
                '[package]\nname="bridge"\nversion="0.1.0"\nedition="2021"\n'
                '[dependencies]\nrenamed={package="empty",path="../empty"}\n')
            (root / "bridge/src/lib.rs").write_text("pub fn active()->bool {renamed::active()}\n")
            (root / "empty/src").mkdir(parents=True)
            (root / "empty/tests").mkdir()
            (root / "empty/Cargo.toml").write_text('[package]\nname="empty"\nversion="0.1.0"\nedition="2021"\n[features]\nextra=[]\n')
            (root / "empty/src/lib.rs").write_text('pub fn active()->bool {cfg!(feature="extra")}\n')
            (root / "empty/tests/inventory.rs").write_text("#[test] fn declared() {}\n")
            (root / "src").mkdir()
            (root / "src/main.rs").write_text("fn main() {}\n")
            (root / "src/lib.rs").write_text(
                "/// ```\n/// assert!(bridge::active());\n/// ```\n/// ```should_panic\n/// panic!(\"fixture\");\n/// ```\npub fn documented() {}\n"
                + '#[test] #[should_panic] fn panics_as_declared(){panic!("fixture");}\n'
                + "".join(f"#[test] fn unit_{i:02}() {{}}\n" for i in range(10)))
            (root / "tests").mkdir()
            (root / "tests/inventory.rs").write_text('#[test] fn declared() {assert!(bridge::active()); assert!(std::env::var("ECSPECT_CI_OWNER_MODE").is_err());}\n#[test] #[ignore] fn deferred() {}\n')
            run(["cargo", "generate-lockfile", "--offline"])
            metadata = root / "metadata.json"
            metadata.write_text(run(["cargo", "metadata", "--locked", "--offline", "--no-deps",
                                     "--format-version", "1"]).stdout)
            fmt = [sys.executable, "-B", script, "format", "--metadata", str(metadata)]
            run(["cargo", "fmt", "-p", "hosted-fixture", "-p", "empty", "-p", "bridge"])
            run(fmt)
            source = root / "empty/src/lib.rs"
            formatted = source.read_text()
            source.write_text("pub fn empty(     )      {}\n")
            self.assertNotEqual(run(fmt, check=False).returncode, 0)
            source.write_text(formatted)
            run(["git", "init", "-q"])
            run(["git", "add", "empty", "bridge", "src", "tests", "Cargo.toml", "Cargo.lock"])
            run(["git", "-c", "user.name=CI", "-c", "user.email=ci@localhost",
                 "-c", "commit.gpgsign=false", "commit", "-qm", "fixture"])
            for profile in work.LANES:
                plan = root / (profile + ".json")
                command = [sys.executable, "-B", script]
                args = ["--profile", profile, "--plan", str(plan)]
                run([*command, "plan", *args])
                log = root / profile
                log.mkdir()
                for index in range(work.LANES[profile]):
                    lane = log / f"rust-{profile}-lane-{index}"
                    lane.mkdir()
                    run([*command, "run", *args, "--lane", str(index), "--logs", str(lane)])
                verify = [*command, "verify", *args, "--logs", str(log)]
                self.assertEqual(json.loads(run(verify).stdout), {"selections": 10, "passed": 15, "ignored": 1})
                self.assertFalse(any(p.is_file() and os.access(p, os.X_OK) for p in
                                     (root / "target" / profile).rglob("inventory-*")))
                empty_receipt = next(log.glob("*/empty-lib-empty-0000/tests.owners.jsonl"))
                recorded = empty_receipt.read_text()
                empty_receipt.write_text("")
                self.assertIn("did not invoke the selected owner", run(verify, check=False).stderr)
                empty_receipt.write_text(recorded + recorded)
                self.assertIn("inconsistent Cargo owner receipt", run(verify, check=False).stderr)
                empty_receipt.write_text(recorded.replace("empty/Cargo.toml", "wrong/Cargo.toml"))
                self.assertIn("inconsistent Cargo owner receipt", run(verify, check=False).stderr)
                empty_receipt.write_text(recorded)
                census = root / (profile + "-inputs") / "hosted-fixture.list"
                original = census.read_text()
                census.write_text(original.replace("unit_00: test", "added_in_future: test"))
                self.assertIn("unfiltered library listings", run(verify, check=False).stderr)
                census.write_text(original)
                result = next(log.glob("*/hosted-fixture-test-inventory/tests.log"))
                result.write_text(result.read_text().replace("... ok", "... FAILED"))
                self.assertNotEqual(run(verify, check=False).returncode, 0)
