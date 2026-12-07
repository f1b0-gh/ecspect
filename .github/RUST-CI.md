# Hosted Rust workspace checks

GitHub runs the two required checks, `Rust debug` and `Rust release`, on pull requests and on pushes to main. Native inputs, dependency changes and unknown paths select the full workspace. A change confined to `site/` runs the planner and its small Cargo fixture. On a pull request, changes confined to the hosted Rust harness and its documentation also use that fixture. Merging a harness change into main runs the full matrix. An open pull request receives one run per revision. To check a branch without a pull request, or repeat the full matrix explicitly, use `gh workflow run rust.yml --ref <branch>`. For a failing job on an existing run, use GitHub’s **Re-run failed jobs**.

## How the matrix is built

Both profiles run the pinned toolchain, locked dependencies, all features, native input generator, examples, explicit formatting for every current workspace member, source-independence checks and all-target Clippy. Each profile reads its own Cargo metadata and unfiltered library listings. Libraries run in groups of at most eight exact names. Every test invocation uses Cargo’s `--workspace --all-features`, including for transitive and renamed dependencies. Cargo’s native runner or rustdoc delegate checks the package and manifest before executing the selected owner. Other packages with the same target name are recorded as unselected. The aggregate requires exactly one invocation of the selected owner for both listing and execution, even for an empty suite. Each lane uses one Cargo build job and one libtest thread. It reconciles the complete listing with the actual results, including ignored tests. Each Cargo invocation selects one integration target name. After it returns, the lane removes the verified executable for each package that provided that name.

For the frozen e4c4576e rehearsal, each profile had 292 integration targets, 73 library groups, one binary and two doctest targets. These 368 test selections account for all 2,017 listed names, including 55 ignored. The 369th archived selection is the separate workspace-wide all-target Clippy command. Normal, compile-only, compile-fail and empty doctest suites retain their Cargo outcomes. A new named registration or target is discovered from the checkout even when it has no recorded duration.

The scheduler places the longest estimated selection on the lightest lane, breaking ties by selection ID and lane index. Eight debug lanes were estimated at 4 h 49 min each and two release lanes at 4 h 05 min each. These estimates cover tests. Fresh runner setup, linking, queuing and variation in hosted CPU speed add time. The previous single debug job hit GitHub’s six-hour limit.

`.github/scripts/workspace_times.json` stores pairs of rounded-up debug and release seconds derived from the exact e4c4576e qualification. Selections reaching 30 seconds in either profile have an entry. Other and newly discovered selections use 10 and 3 seconds. The OSINT estimate uses the maintained 89-group harness and removes its documented debug suspension. Test counts and results always come from Cargo. [Frozen workspace qualification](https://github.com/f1b0-gh/ecspect/blob/1d0440376a521df8f85f44d785f80fb7716b7f69/migration/ocsf-1.10.0/workspace/README.md)

A profile plan records the exact checkout commit. Each receipt records its lane and the digest of that plan. The aggregate rebuilds the plan from its raw Cargo metadata and unfiltered library listings, reads every lane listing and terminal output again and checks each named identity once per package and target. Missing lanes, extra selections, stale receipts and unexpected test outcomes fail verification. Both required check names also propagate failed or cancelled matrix jobs. Successful artifact names are stable within one workflow run. Failed jobs retain attempt-numbered diagnostics. A successful retry can reuse its siblings’ receipts. After the seven-day artifact retention period, use **Re-run all jobs** to regenerate the complete evidence.

## Reproduce a selection

Run the fast fixture contracts from the repository root with `python3 -B -m unittest discover -s .github/scripts -p test_workspace_tests.py -v`. The fixture creates a three-package Cargo workspace with local dependencies, executes both profiles, and checks that corrupted evidence fails aggregation.

For a real selection, check out the workflow’s exact commit (the merge commit for a pull request). Download the corresponding `rust-debug-plan` or `rust-release-plan` artifact, or run the preparation below on a machine with the pinned Rust toolchain. The temporary directory stays owned by the reproduction shell until exit.

```bash
set -euo pipefail
export CI_PROFILE=debug # or release
lane=0
scratch=$(mktemp -d)
trap 'rm -rf -- "$scratch"' EXIT
export CARGO_TARGET_DIR="$scratch/target" ECSPECT_TEST_RUN="$scratch/tests"
export ECSPECT_SCRATCH_ROOT="$ECSPECT_TEST_RUN" TMPDIR="$ECSPECT_TEST_RUN"
export CARGO_BUILD_JOBS=1 CARGO_TERM_COLOR=never ECSPECT_NATIVE_CATALOGUE="$PWD"
mkdir -p "$ECSPECT_TEST_RUN" "$scratch/logs"
profile=()
if [[ "$CI_PROFILE" == release ]]; then profile=(--release); fi
cargo fetch --locked
cargo build --workspace --locked --offline --all-features "${profile[@]}"
envfile="$scratch/native.env"
python3 -B .github/scripts/native_test_inputs.py --root . \
  --binary "$CARGO_TARGET_DIR/$CI_PROFILE/ecspect" \
  --output "$ECSPECT_TEST_RUN/native-test-inputs" --github-env "$envfile"
while IFS= read -r setting; do export "$setting"; done < "$envfile"
script=.github/scripts/workspace_tests.py
python3 -B "$script" plan --profile "$CI_PROFILE" --plan "$scratch/plan.json"
python3 -Bu "$script" run --profile "$CI_PROFILE" --plan "$scratch/plan.json" \
  --lane "$lane" --logs "$scratch/logs"
```

To audit a completed run, extract its full preparation artifact (including `plan.json` and `plan-inputs/`) separately from the directory that contains just its extracted `rust-<profile>-lane-<number>/` artifacts. On the recorded checkout, run `python3 -B .github/scripts/workspace_tests.py verify --profile debug --plan /path/to/plan.json --logs /path/to/lanes`. Substitute `release` for the release artifacts.
