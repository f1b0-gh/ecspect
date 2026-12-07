# Upgrade ECSpect to a new OCSF release

Run this procedure for each upstream OCSF release. It covers the upstream comparison, changes to ECSpect, verification with real consumers, cutover and rollback. Use a private rehearsal environment first. Keep both versions available until historical reads and rollback have been exercised.

## 1. Capture the working release

Record the deployed ECSpect commit, CLI and catalogue SHA-256, OCSF and ECS versions, custom package digests, consumer contract pins, site export fingerprint and destination receipt or snapshot IDs. Keep the matching binaries, catalogue and previous site where they can be restored. Replay one known accepted event and one intentional refusal. Save their receipts with the inputs.

Choose the candidate from the upstream release record. Record its published tag, the full commit ID and the version in the tree. For example, the published OCSF **1.10.0** tag is **`1.10`**. The similarly named tag `v1.10.0` contains a tree declaring 1.11.0-dev. [Published 1.10 release](https://github.com/ocsf/ocsf-schema/releases/tag/1.10)

## 2. Compare the upstream releases

Run from the ECSpect checkout with Bash, Git, Python 3.12 or newer and uv. Set `EVIDENCE` to a new directory on persistent private storage. Use the same shell for the commands below. The helper accepts a tag or full commit for each endpoint, verifies the version inside the tree, and records the resolved commits and tool versions. For the next upgrade, change the four version and ref values. Review compiler compatibility when upstream changes its tool requirements.

```bash
set -euo pipefail
export EVIDENCE="${EVIDENCE:?set the path of a new private evidence directory}"
mkdir -m 700 "$EVIDENCE"
mkdir -p /tmp/ecspect
scratch=$(mktemp -d /tmp/ecspect/ocsf-operator.XXXXXXXX)
trap 'python3 -c "import shutil,sys; shutil.rmtree(sys.argv[1])" "$scratch"' EXIT
FROM_VERSION=1.9.0
FROM_REF=1.9.0
TO_VERSION=1.10.0
TO_REF=1.10
git clone --quiet https://github.com/ocsf/ocsf-schema.git "$scratch/upstream"
uv venv --python 3.14 "$scratch/compiler"
uv pip install --python "$scratch/compiler/bin/python" 'ocsf-schema-compiler==1.1.1'
uv venv --python 3.13 "$scratch/validator"
uv pip install --python "$scratch/validator/bin/python" 'ocsf-lib==0.10.4'
compare=(python3 migration/ocsf/compare_releases.py --repo "$scratch/upstream"
  --from "$FROM_VERSION" "$FROM_REF" --to "$TO_VERSION" "$TO_REF"
  --compiler "$scratch/compiler/bin/ocsf-schema-compiler"
  --validator-python "$scratch/validator/bin/python" --scratch-parent "$scratch")
"${compare[@]}" --output "$EVIDENCE/upstream"
```

Open `upstream/receipt.json`. Check the resolved commits against the published release and require `status: passed`. Use the recorded full commit IDs when repeating the run. Review `comparison/manifest.json` and the referenced pages for additions, removals and changed meanings under existing names or UIDs. The output also includes the full Git patch, both compiled schemas, the generated `before.ncl` and `after.ncl` references, and the upstream compatibility log. A nonzero exit keeps a failed receipt and available diagnostics. Use a fresh output directory for a corrected run. [Worked 1.9.0 → 1.10.0 diff](migration/ocsf-1.10.0/comparison/manifest.json)

## 3. Check custom schemas

For **private OCSF source extensions**, pass the before and after extension directories to the same command. Each argument is a parent whose children contain an `extension.json`. Use the same parent twice when checking whether an unchanged extension still works. Use distinct parents when testing an extension revision.

```bash
"${compare[@]}" --from-extensions "${OLD_EXTENSIONS:?}" \
  --to-extensions "${NEW_EXTENSIONS:?}" --output "$EVIDENCE/private"
```

Review `before-extension-changes/`, `after-extension-changes/` and `combined-comparison/`. Match the namespace and UID, field types, requiredness, arrays and owning objects to the customer's fixtures. If a custom name becomes native, decide whether its meaning and ownership still match, then explicitly rename, convert or keep a separately named field. Test old-only, new-only and conflicting values and preserve the original reader. In the worked upgrade a synthetic private `physical_site` object compiled on 1.9.0 and collided with the native object on 1.10.0. Two private extensions sharing UID 850 were refused on both releases. [Worked extension](migration/ocsf-1.10.0/ocsf-extension-example.json) · [Collision results](migration/ocsf-1.10.0/ocsf-extension-collisions.json)

For an **ECSpect Nickel package**, update its declared catalogue, ECS and OCSF compatibility, recompute its payload hashes, and prepare the package against the candidate base fingerprint. Save the new composition and dataset contract identities. Test a valid event, a refused event, duplicate ownership, stale pins and historical readback. The upstream extension comparison and native package admission exercise different contracts. [Native package contract](crates/ecspect-core/src/packages/contract.rs)

## 4. Register the candidate in ECSpect

1. Add the compiled release as a pinned Nickel reference and record its upstream commit, decoded source SHA-256 and Nickel file SHA-256. Keep the previous reference, provenance and release record. Add the version to the SDK selector and register the scope policy for that exact version.
2. Add a candidate catalogue release and its dataset configurations. Prepare every native registration against the candidate class, activities, source fields and target. Record renames, changed constraints, unsupported data and exclusions explicitly. Recheck historical path receipts as well as additions. Keep the audit's structural and semantic outcomes distinct.
3. Review observables on both sides. Check simple values, composite field roles, repeated occurrences and source provenance. Include a negative query assembled from two different occurrences. Track changed recipes and any downstream reindexing or descriptor retention.
4. Submit these as stacked PRs. Pin the exact head used for qualification and rerun affected gates after a fix. The 1.10 example uses catalogue release ID `release/ocsf_1_10_0`, catalogue version `V20261206` and dataset IDs under `datasets/ocsf_1_10_0/`. The prior release keeps its original IDs. [1.10 registrations](https://github.com/f1b0-gh/ecspect/pull/21)

The worked upgrade touches these maintained files. The next release needs a new versioned entry in each applicable location.

| Change | Maintained location |
| --- | --- |
| Reference, raw publisher pin and SDK release selection | [OCSF source references](reference/ocsf/) · [SDK version selector](crates/ecspect-core/src/conversion/release.rs) · [SDK release-pin validation](crates/ecspect-core/src/dataset/release.rs) |
| Delivery scope, shared exclusions and standalone objects | [Versioned scope selectors](crates/ecspect-core/src/crosswalk/scope.rs) · [Scope policies](crates/ecspect-core/reference/) · [Standalone registrations](correspondences/) |
| Native rule registrations and explicit routes | [Native registries](correspondences/native/) · [Worked release adapter](correspondences/native/1.10.0/upgrade-source.ncl) |
| Release and dataset IDs and correspondence ownership | [Release records](catalogue/release/) · [Dataset configurations](catalogue/datasets/) · [Catalogue manifest](catalogue/manifest.ncl) · [Correspondence owners](correspondences/catalogue_manifest.ncl) |
| Distributed audit and readable site evidence | [Worked fleet procedure](migration/ocsf-1.10.0/ordered-crosswalk.md) · [Site build and checks](site/README.md) |

Use `migration/ocsf/check_routes.py` for both registries. It reports missing upstream activity IDs, unexpected IDs, duplicate routes and incorrect release pins per declaration. For 1.10 the new API Activity `List` requires ID 5 in all 33 API Activity declarations. Review the event target and independently required context for that activity.

Install the generated reference in the candidate checkout. Compare any existing file before reusing it. When the publisher provides a versioned v2 export, verify it against the locally compiled schema and record its raw SHA-256 for the release's decoded-source pin.

```bash
candidate_ref="${CANDIDATE_ROOT:?}/reference/ocsf/$TO_VERSION.ncl"
if [[ -e $candidate_ref ]]; then
  cmp "$EVIDENCE/upstream/after.ncl" "$candidate_ref"
else
  install -m 644 "$EVIDENCE/upstream/after.ncl" "$candidate_ref"
fi
curl --fail --silent --show-error --location \
  "https://schema.ocsf.io/$TO_VERSION/export/v2/schema" \
  --output "$EVIDENCE/upstream/after.published.json"
python3 - "$EVIDENCE/upstream" <<'PYTHON'
import hashlib, json, sys
from pathlib import Path
directory = Path(sys.argv[1])
raw = (directory / "after.published.json").read_bytes()
if json.loads(raw) != json.loads((directory / "after.compiled.json").read_bytes()):
    raise SystemExit("Published schema differs from the pinned compilation")
print("Published source SHA-256", hashlib.sha256(raw).hexdigest())
PYTHON
```

## 5. Exercise the exact packages

Build the old and candidate locked workspaces in separate checkouts using their pinned toolchains and `cargo build --release --workspace --locked --all-features`. Verify and retain the binary hashes. Supply the absolute checkout and executable paths below. Set the release, dataset and selection IDs to those registered for this deployment. The example uses a three-record canary that must accept one record and refuse two with known diagnostics. Run it from the checkout containing this guide with `jq` available.

```bash
: "${CONTROL_ROOT:?}" "${CONTROL_CLI:?}" "${CANDIDATE_ROOT:?}" "${CANDIDATE_CLI:?}"
events="$PWD/migration/ocsf-1.10.0/process-access-canary.ndjson"
for arm in control candidate; do
  if [[ $arm == control ]]; then
    root=$CONTROL_ROOT cli=$CONTROL_CLI release=release
    config=datasets/pipeline/sysmon_process_access
  else
    root=$CANDIDATE_ROOT cli=$CANDIDATE_CLI release=release/ocsf_1_10_0
    config=datasets/ocsf_1_10_0/pipeline/sysmon_process_access
  fi
  sha256sum "$cli" > "$EVIDENCE/$arm.cli.sha256"
  git -C "$root" rev-parse HEAD > "$EVIDENCE/$arm.commit"
  "$cli" catalogue-get "$root" "$release" > "$EVIDENCE/$arm.release.json"
  rc=0
  "$cli" check-data "$root" "$release" "$config" process_access "$events" \
    > "$EVIDENCE/$arm.canary.ndjson" || rc=$?
  test "$rc" -eq 1
  jq -es --arg release "$release" --arg config "$config" '
    length == 4 and .[0].valid == true
    and (.[1].report.diagnostics | any(.diagnostic.code == "dataset" and .diagnostic.path == "/event/dataset"))
    and (.[2].report.diagnostics | any(.diagnostic.code == "required_alternative"))
    and (.[3] | .complete and .accepted == 1 and .refused == 2
         and .release.id == $release and .configuration.id == $config)
  ' "$EVIDENCE/$arm.canary.ndjson"
done
```

Repeat with each deployed selection and customer package. Match the event's `metadata.version` to the source version supplied to `ConversionPlan::load_for_release`. Test wrong pins and wrong versions, and check projected values and omissions with independent expectations.

Check all activity IDs on both releases before running the native audit. Set each registry path to the exact directory the SDK selects for that release.

```bash
python3 migration/ocsf/check_routes.py --cli "$CONTROL_CLI" \
  --reference "$CONTROL_ROOT/reference/ocsf/$FROM_VERSION.ncl" \
  --registry "$CONTROL_ROOT/correspondences/native" > "$EVIDENCE/control.routes.json"
python3 migration/ocsf/check_routes.py --cli "$CANDIDATE_CLI" \
  --reference "$CANDIDATE_ROOT/reference/ocsf/$TO_VERSION.ncl" \
  --registry "$CANDIDATE_ROOT/correspondences/native/$TO_VERSION" > "$EVIDENCE/candidate.routes.json"
```

Generate the candidate audit and site input using the same source version. Review every row that gained, lost or changed its resolution. Run the website build from its matching checkout with Node 24, then test direct links, version diffs, field and observable pages, downloads and search at the deployed base path. Use the full audit for the browser timings. [Site build and preview commands](site/README.md)

```bash
"$CANDIDATE_CLI" crosswalk-audit "$CANDIDATE_ROOT" "$EVIDENCE/candidate.audit" \
  --ocsf-version "$TO_VERSION" --parallel-native
"$CANDIDATE_CLI" site-export "$CANDIDATE_ROOT" "$EVIDENCE/candidate.audit" \
  "$EVIDENCE/candidate.site-input" --ocsf-version "$TO_VERSION"
```

## 6. Switch one consumer, verify, then promote

Install the candidate CLI, SDK and catalogue beside the working versions. Select the candidate release and dataset contract for one isolated producer. Publish the same canary, retain its operation ID and receipt, restart the reader and read it back from each enabled destination. Exercise an interrupted acknowledgement. Verify one logical publication, timestamp precision, tenant boundaries, observable tuple ownership and historical reads with their original descriptors. Then switch the remaining consumers in rehearsal and repeat. [Eight-node lab and destination acceptance criteria](upgradeplan.md)

Promote the exact tested artefacts after CI, dependency review, migration exceptions, site timing, consumer readback and rollback have been accepted. Change the release and contract pins together and record the time, previous and new digests, reader versions and destination snapshots.

## 7. Roll back and close the record

Rehearse the CLI and catalogue switch with the installed packages. The helper selects the control, selects the candidate, then restores the control even if the candidate refuses unexpectedly. It checks the exact diagnostics for every input and compares the two control receipts byte for byte. Its selection file lives inside the new evidence directory. Supply the actual release and dataset IDs for the installation being rehearsed.

```bash
fixtures="$PWD/migration/ocsf-1.10.0"
python3 migration/ocsf/rehearse_rollback.py \
  --control "$CONTROL_CLI" "$CONTROL_ROOT" release datasets/pipeline/sysmon_process_access process_access \
  --candidate "$CANDIDATE_CLI" "$CANDIDATE_ROOT" release/ocsf_1_10_0 datasets/ocsf_1_10_0/pipeline/sysmon_process_access process_access \
  --events "$fixtures/process-access-canary.ndjson" --expect "$fixtures/process-access-expectations.json" \
  --output "$EVIDENCE/cli-rollback"
jq -e '.status == "passed"' "$EVIDENCE/cli-rollback/receipt.json"
```

If a required check fails after the switch, stop new candidate submissions, reconcile any in-flight operation by its original receipt, and restore the old CLI, catalogue, consumer pins and website as one release. Run the control canary again. Read a record written before the upgrade and read the candidate canary with its matching descriptor. Compare values, counts, diagnostics and observable tuples to the saved control results. Preserve committed candidate data and both sets of receipts through the retention window.

Archive the two release identities, machine-readable diffs, custom package decisions, conversion and destination results, browser measurements and the rollback result. Use that record as the control for the next upgrade.
