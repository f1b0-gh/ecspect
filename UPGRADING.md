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

### Review deprecations before changing a writer

Open `upstream/deprecations.json`. It includes whole definitions, attributes and enum values from both compiled releases, with their original `since`, `message` and complete `superseded_by` lists. A successor pointer is scoped to the release and the containing definition. An unresolved pointer retains the upstream reference for manual review. An empty list means upstream declares no successor. A missing list leaves the successor unspecified. [Upstream deprecation conventions](https://github.com/ocsf/ocsf-schema/blob/2d209039d9c476ab76e83fb58b6f99374d40a994/CONTRIBUTING.md#deprecating-an-attribute-object-class-or-enum-value)

| Report status | Upgrade action |
| --- | --- |
| `newly_deprecated` or `changed` | Identify affected writers, conversions, custom packages, observable recipes and saved queries. Use the original release's reader during replay. Review the successor's type, unit, cardinality, ownership and meaning before migrating any values. |
| `added_occurrence` | Inspect the containing class, object, profile or enum. A new class may inherit an existing deprecated attribute. Preserve the upstream `since` value when documenting it. |
| `retained` | Keep historical reads and the current migration decision. Continue testing both spellings or enum codes where the contract admits them. |
| `annotation_lifted` | The path still exists. Review the publisher's reason for changing the annotation before changing writer policy. |
| `item_removed` | Determine which retained reader or version-specific compatibility path can decode existing records. Inventory remaining writers and queries before switching them. |

For a proposed conversion, replay old-only, successor-only, both equal, both conflicting, null, and relevant array occurrences. Keep the original value and its provenance. Reject or quarantine conflicting values under an explicit producer policy. A split or merge needs a separately reviewed conversion and a per-occurrence test. For a successor with a new enum code or field type, test the exact old and new representations. Require a reviewed conversion before rewriting stored records. Record which writer, reader and query changed and when the old writer can be retired.

Prefer the reviewed successor for new writes. Keep the historical name or UID and its descriptor available to readers for the retention period. Track old-field use by producer and schema version. Retire a writer path only after the remaining producers have moved, historical queries have been replayed, and rollback has passed. Keep the versioned documentation and raw audit history after retirement.

In the 1.10 rehearsal all 191 existing annotation occurrences were retained. The new DNS Zone Transfer class exposes one additional occurrence of `proxy`. Its deprecation dates to **1.1.0**, and its successor is `proxy_endpoint`. The real data also includes `coordinates` with two successors, `lat` and `long`. Both registered releases accepted legacy coordinates, successors alone and matching pairs with exact numeric precision. Each refused conflicting axes and an explicit null legacy pair. A synthetic extension also flagged its own newly deprecated field separately from the native changes. [Worked deprecation inventory](migration/ocsf-1.10.0/deprecations.json) · [Verification and custom fixture](migration/ocsf-1.10.0/deprecations-verification.json)

On DNS Zone Transfer, the `proxy_connection_info` writer uses a supplied `/proxy` as an identity check against the original proxy context. A matching legacy object and a different `/proxy_endpoint` can coexist. A contradictory legacy witness causes refusal even if the successor matches the context. The source retains both objects at their original paths. The 1.10 test covers legacy-only, successor-only, equal and conflicting pairs. [Proxy migration regression](crates/ecspect-core/tests/dns_zone_transfer.rs)

## 3. Check custom schemas

For **private OCSF source extensions**, pass the before and after extension directories to the same command. Each argument is a parent whose children contain an `extension.json`. Use the same parent twice when checking whether an unchanged extension still works. Use distinct parents when testing an extension revision.

```bash
"${compare[@]}" --from-extensions "${OLD_EXTENSIONS:?}" \
  --to-extensions "${NEW_EXTENSIONS:?}" --output "$EVIDENCE/private"
```

Review `before-extension-changes/`, `after-extension-changes/` and `combined-comparison/`. Match the namespace and UID, field types, requiredness, arrays and owning objects to the customer's fixtures. If a custom name becomes native, decide whether its meaning and ownership still match, then explicitly rename, convert or keep a separately named field. Test old-only, new-only and conflicting values and preserve the original reader. In the worked upgrade a synthetic private `physical_site` object compiled on 1.9.0 and collided with the native object on 1.10.0. Two private extensions sharing UID 850 were refused on both releases. [Worked extension](migration/ocsf-1.10.0/ocsf-extension-example.json) · [Collision results](migration/ocsf-1.10.0/ocsf-extension-collisions.json)

For extended OCSF schemas, review `private/combined-deprecations.json` against the base inventory. Preserve private namespaces and raw successor references. If an extension refers to a removed native field, keep the old descriptor and exercise its historical reader before registering the new extension.

For a **deprecated custom Nickel field**, declare its replacement, `since`, reason and migration kind in the package manifest. Run `DeprecationAudit` over fixtures, review conflicts and array boundaries, then compile and exercise a `TransitionPlan` only for approved transformations. Keep cleanup as a separate step with the original event, evidence and previous descriptor retained. A package with several possible successors or no successor needs manual handling until the native contract can express the intended conversion. The native package rehearsal exercised six retirement checks, thirteen transition checks and ten cleanup checks. [Package verification receipt](migration/ocsf-1.10.0/deprecations-verification.json) · [Deprecation audit](crates/ecspect-core/src/packages/retirement.rs) · [Transition plan](crates/ecspect-core/src/packages/transition.rs)

For an **ECSpect Nickel package**, update its declared catalogue, ECS and OCSF compatibility, recompute its payload hashes, and prepare the package against the candidate base fingerprint. Save the new composition and dataset contract identities. Test a valid event, a refused event, duplicate ownership, stale pins and historical readback. The upstream extension comparison and native package admission exercise different contracts. [Native package contract](crates/ecspect-core/src/packages/contract.rs)

Exercise the custom Nickel package on each registered base. Pin the package manifest's `compatibility.ocsf_version` and `compatibility.catalogue_version` to that base. For 1.10.0, the composition selects `base_release="release/ocsf_1_10_0"`, `base_catalogue_version="V20261206"` and the derived `catalogue_version="V20261206.1"`. Use the original release ID and catalogue version for the 1.9.0 arm. In the candidate checkout run both whole-catalogue tests explicitly.

```bash
for case in whole_catalogue_composition_replay_and_dataset \
            whole_catalogue_ocsf_1_10_composition_replay_and_dataset
do
  cargo test --release --locked --offline --all-features -p ecspect-core \
    --test packages -- "full_catalogue::$case" --exact --ignored --nocapture --test-threads=1
done
```

Check that each pin admits its own package and refuses the other version. Verify and relocate the composed package, remove acquisition inputs, then replay an accepted and a refused event using the installed package alone. Save the two composition fingerprints and case logs. [Worked two-release package replay](migration/ocsf-1.10.0/custom-package-replay.json)

## 4. Register the candidate in ECSpect

1. Add the compiled release as a pinned Nickel reference and record its upstream commit, decoded source SHA-256 and Nickel file SHA-256. Keep the previous reference, provenance and release record. Add the version to the SDK selector and register the scope policy for that exact version.
2. Add a candidate catalogue release and its dataset configurations. Prepare every native registration against the candidate class, activities, source fields and target. Record renames, changed constraints, unsupported data and exclusions explicitly. Recheck historical path receipts as well as additions. Keep the audit's structural and semantic outcomes distinct.
3. Review observables on both sides. Check simple values, composite field roles, repeated occurrences and source provenance. Include a negative query assembled from two different occurrences. Track changed recipes and any downstream reindexing or descriptor retention. The worked replay checks all 268 original recipes and compares 664 full extraction results. [Replay commands and fixtures](migration/ocsf-1.9.0/observables/README.md)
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

### Reconcile mapping decisions against the native audits

Before dispatching either version to the lab, run both ownership tests from the frozen candidate checkout. They compare the complete native catalogue with its correspondence index, including modules introduced by the upgrade.

```bash
cargo test --release --locked --offline --all-features -p ecspect-core \
  --test correspondence_ownership --test maintained_correspondence_ownership
```

If they report missing owners, register each corresponding module and alias in `correspondences/catalogue_manifest.ncl`, freeze the corrected source and rerun the tests. The 1.10 migration needed entries for both `objects/extensions/physical_site` and `records/physical_site`. Rebuild both release audits from that source. [Worked ownership correction](migration/ocsf-1.10.0/catalogue-ownership.json)

Exercise every added conversion member through the audit as well as the writer. Compare the prepared source description with the pinned class or object attribute at the same path. For nested fields, repeat this check on every supported owner. Run it on the prior release to verify which paths it exposes. For the 1.10 Process container, the check covers `process.container.is_privileged` and `process.parent_process.container.is_privileged`.

```bash
cargo test --release --locked --offline --all-features -p ecspect-core \
  --test versioned_container_privilege
```

If collection stops after all batches pass, retain the first error, the ledger and the bound source and executable hashes. After correcting the declaration or its exporter, freeze the new revision. Prepare all batches again under both selectors, collect both audits, and verify every exported CSV cell before publishing the comparison.

Freeze the first complete audit of the new OCSF version before repairing its mappings. Keep the ordered audit archive and its independently recorded SHA-256. After the repairs, run the same release selector again and retain the second archive. Both archives include the sealed registration run, native inventory, field CSV and independent all-cell CSV verification. Use the same upstream OCSF reference and delivery scope for this comparison.

For each initially unlinked canonical attribute, record the exact OCSF attribute descriptor digest and a decision in Nickel. A mapped attribute names its target and the evidence for the source occurrence. A source-only exception describes what the source reports, why emitting a target would lose or change its meaning, and the supported action for the consumer. For every historical review row, identify the original source, target and audit group. Retain the original assertion when directing readers to a verified replacement.

Run the reconciler in the repaired checkout with the CLI and collector built from that checkout. It checks every decision against both audit archives. It also refuses new unresolved identities, stale definitions, changed scope and replacements with the wrong source, target or declaration. The output keeps structural evidence and exceptions separately countable.

```bash
python3 -B migration/ocsf/reconcile_reviews.py \
  --root "$PWD" --binary "$CLI" --collector "$COLLECTOR" --version "$TO_VERSION" \
  --baseline "$INITIAL_CANDIDATE_AUDIT" --baseline-sha256 "$INITIAL_AUDIT_SHA256" \
  --audit "$REPAIRED_CANDIDATE_AUDIT" --audit-sha256 "$REPAIRED_AUDIT_SHA256" \
  --decisions "$REVIEW_MODULE" --output "$EVIDENCE/mapping-review.json"
```

If an audited compound conversion changes a historical decision, preserve the original reviewed Nickel module. Put the amended records in a release-specific Nickel module under `migration/`. Each record keeps its original source, target and audit group. For a compound replacement, provide its actual container row, canonical source and declaration, then specify the required fields under `proof.target_context_json` and `proof.provenance_json`. Include the owner, member value, conditions, ordered arrays and rule identity needed to establish the claim. An independently verified container only covers the members its declaration actually writes.

Review and pin the amendment’s evaluated JSON before rerunning the command above with `--amendments "$AMENDMENTS" --amendments-sha256 "$AMENDMENT_SHA256"`. The report records both the module and evaluated-value hashes, and the previous disposition and digest of each amended decision. This command produces the evaluated-value hash used by the verifier.

```bash
"$CLI" inspect "$AMENDMENTS" | python3 -c 'import hashlib,json,sys; v=json.load(sys.stdin); print(hashlib.sha256(json.dumps(v,ensure_ascii=False,sort_keys=True,allow_nan=False,separators=(",",":")).encode()).hexdigest())'
```

To publish the decisions on the static comparison page, copy the output to the pair directory as `mapping-review.json` and set `mapping_review_sha256` in that pair’s `site/ocsf-comparisons.json` entry. Hash the exact file bytes with `sha256sum`. The website validates the digest and OCSF version before exposing the download.

Record semantic readbacks alongside the relevant decision. Exercise equal-looking values from different owners, repeated occurrences, numeric boundaries and refusals as applicable. A retained historical exception stays visible through the original audit row and its diagnostic.

Run the previous release selector against the same repaired checkout. Compare its sealed output with the archived control from before the upgrade. This checks the complete source inventory and every field, group and class-route CSV cell, including nested source owners, cardinality, profiles, typed target predicates, and delivery-scope decisions. When a row differs, the verifier identifies its mapping ID, source canonical, group or class. It authenticates each archive’s enclosing catalogue fingerprint before comparing version-specific provenance. The result includes the hashes of both independently verified archives.

```bash
python3 -B migration/ocsf/compare_control_audits.py --version "$FROM_VERSION" \
  --baseline "$ORIGINAL_CONTROL_AUDIT" --baseline-sha256 "$ORIGINAL_CONTROL_SHA256" \
  --audit "$REPLAYED_CONTROL_AUDIT" --audit-sha256 "$REPLAYED_CONTROL_SHA256" \
  --output "$EVIDENCE/historical-compatibility.json"
```

When publishing the website for a release pair, regenerate the mapping exclusion report from both qualified CSVs. The version browser uses it to explain the aviation exclusion on the affected class and object pages. [Refresh the website mapping scope](site/SCHEMA-BROWSER.md#refresh-mapping-scope-when-upgrading-ocsf)

## 5. Exercise the exact packages

Run the repository's Rust workflow for the original source and the candidate in both debug and release profiles. Each profile records source independence, formatting, the all-feature build, evaluated native test fixtures, listed and executed tests, and all-target Clippy. Retain the full Cargo listing and test log. Reconcile test identities and statuses by package and suite, including compile-only and compile-fail doctests. If a repair is required, retain the original failure, identify the exact correction commit, then repeat the affected target and profile. [Workspace commands and environment](.github/workflows/rust.yml)

Run the matched-indicator malware test in both profiles with `cargo test --locked --offline --all-features -p ecspect-core --test osint_profile_malware -- --nocapture`, adding `--release` before the package selector for the release run. The test compiles up to four registrations per child process because Nickel retains interned identifiers until the process exits. Keep the Cargo result and registration counts. For the 1.9 to 1.10 upgrade, a complete pass covers 89 registrations and 624 contexts, including their stale-input refusals.

On OCSF 1.10 candidate `e4c4576e`, the memory guard stopped the original single-process Cargo test in each profile. The debug and release replays each passed all 89 registrations and 624 indexed contexts across 23 processes. The evidence includes the original terminal, the Cargo-selected dependencies and every range log. [Candidate qualification receipts](migration/ocsf-1.10.0/workspace/osint-bounded-qualification.json)

The full ordinary workspace on `e4c4576e52ce` exercised all 297 Cargo targets in both profiles. Each profile retained 369 terminal selections, including the three original nonzero exits. The source-bound replays reconcile to 1,962 passes and 55 ignored test identities per profile. [Complete ordinary workspace verification](migration/ocsf-1.10.0/workspace/README.md)

For each ignored test, record its declared scope and required input or external service. Execute every applicable case by its full name with the release's authenticated fixtures. For provider tests, retain a readback from the actual destination. Keep the individual case results and the delivery-scope reason for each exclusion with the release evidence.

The original 1.9 corpus is a reproducible example. Its inventory binds each test to the Rust source digest, exact libtest name, inputs and selectors. It records all 565 maintained cases and the separate authenticated Antalya run. When reproducing a historical failure, run the original inputs first. Record a revised DNS context or repaired package as a separate replay, and link both results to the same original case. Four DNS cases and one package case in this corpus include that evidence. [Original 1.9 inventory, fixtures and replay commands](https://github.com/f1b0-gh/ecspect/blob/55ab688d0cc2038e550ad5da834af7b2ac10b24d/migration/ocsf-1.9.0/explicit-tests/README.md)

Build the old and candidate locked workspaces in separate checkouts using their pinned toolchains and `cargo build --release --workspace --locked --all-features`. Verify and retain the binary hashes. Supply the absolute checkout and executable paths below. Set the release, dataset and selection IDs to those registered for this deployment. The example uses a three-record canary that must accept one record and refuse two with known diagnostics. Run it from the checkout containing this guide with `jq` available.

```bash
: "${CONTROL_ROOT:?}" "${CONTROL_CLI:?}" "${CANDIDATE_ROOT:?}" "${CANDIDATE_CLI:?}"
# Deployment bindings for the worked 1.9.0 → 1.10.0 rehearsal.
CONTROL_RELEASE=release
CANDIDATE_RELEASE=release/ocsf_1_10_0
CONTROL_DATASET=datasets/pipeline/sysmon_process_access
CANDIDATE_DATASET=datasets/ocsf_1_10_0/pipeline/sysmon_process_access
CONTROL_REGISTRY=correspondences/native
CANDIDATE_REGISTRY="correspondences/native/$TO_VERSION"
SELECTION=process_access
events="$PWD/migration/ocsf-1.10.0/process-access-canary.ndjson"
for arm in control candidate; do
  if [[ $arm == control ]]; then
    root=$CONTROL_ROOT cli=$CONTROL_CLI release=$CONTROL_RELEASE config=$CONTROL_DATASET
  else
    root=$CANDIDATE_ROOT cli=$CANDIDATE_CLI release=$CANDIDATE_RELEASE config=$CANDIDATE_DATASET
  fi
  sha256sum "$cli" > "$EVIDENCE/$arm.cli.sha256"
  git -C "$root" rev-parse HEAD > "$EVIDENCE/$arm.commit"
  "$cli" catalogue-get "$root" "$release" > "$EVIDENCE/$arm.release.json"
  rc=0
  "$cli" check-data "$root" "$release" "$config" "$SELECTION" "$events" \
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

When 1.10.0 becomes the control in the next rehearsal, move its qualified release ID, dataset ID and `correspondences/native/1.10.0` registry into the control bindings. Repeat with each deployed selection and customer package. Match the event's `metadata.version` to the source version supplied to `ConversionPlan::load_for_release`. Test wrong pins and wrong versions, and check projected values and omissions with independent expectations.

Check all activity IDs on both releases before running the native audit. Set each registry path to the exact directory the SDK selects for that release.

```bash
python3 migration/ocsf/check_routes.py --cli "$CONTROL_CLI" \
  --reference "$CONTROL_ROOT/reference/ocsf/$FROM_VERSION.ncl" \
  --registry "$CONTROL_ROOT/$CONTROL_REGISTRY" > "$EVIDENCE/control.routes.json"
python3 migration/ocsf/check_routes.py --cli "$CANDIDATE_CLI" \
  --reference "$CANDIDATE_ROOT/reference/ocsf/$TO_VERSION.ncl" \
  --registry "$CANDIDATE_ROOT/$CANDIDATE_REGISTRY" > "$EVIDENCE/candidate.routes.json"
```

### Preflight the staged website inputs

Run this once from the candidate checkout after the native audits, package checks and observable replay. Use the same upstream checkout and comparison output as step 2. For a deployment with private extensions, set `PAIR_RUN` to the extended output from step 3. Use Node 24 and Python 3.12 or newer.

```bash
PAIR_RUN="${PAIR_RUN:-$EVIDENCE/upstream}"
preflight="$EVIDENCE/website-preflight.json"
python3 -B migration/ocsf/upgrade_preflight.py qualify \
  --repo "$scratch/upstream" --from "$FROM_VERSION" "$FROM_REF" --to "$TO_VERSION" "$TO_REF" \
  --upstream-evidence "$PAIR_RUN" --output "$preflight"
sha256sum "$preflight"
```

The report verifies each tag’s declared version, compiled schema and Nickel reference. For releases with mapping exclusions, it also records the exact scope report used by the website. The staging check rejects a changed or missing report. It regenerates the paged schema diff, the deprecation inventory and every scoped successor value. An extended comparison also verifies each side’s extension changes and the combined schema and lifecycle diff. Keep private extension digests and receipts with that customer’s release. Run the preflight once per distinct extension deployment.

The report checks the actual custom-package composition and crossed-pin refusal receipts for both releases. It authenticates the control observable vectors and expected output against the native replay receipts and records both ECSpect source commits. Run the native checks in steps 3–5 whenever those packages or recipes change. A changed observable output stops the unchanged-behavior check. Review the affected owner, role and occurrence against independent expected results before admitting a new behavior.

For the next pair, register its directory in `site/ocsf-comparisons.json`. Store the reviewed delivery-scope fixture as `deprecation-scope.json` in the pair directory and put its exact byte digest in the registry entry’s `deprecation_scope_sha256`. Each release entry contains the compiled schema digest, the SDK policy digest and the excluded deprecated owners with their owning classes and categories. Derive those exclusions from the corresponding native audit. Pin the reviewed custom-package and observable replay report bytes in the same entry under `custom_package_replay_sha256` and `observable_replay_sha256`. Stage the pair’s pinned reports and the control’s compressed observable inputs, expected output and qualification receipt as in the worked upgrade. [Worked scope fixture](migration/ocsf-1.10.0/deprecation-scope.json)

Distribute the files listed under `website_fixtures` at their checkout-relative paths. Send the report and its digest from the qualification job to each renderer. Run the following in the staged checkout before starting its build. A missing, changed or cross-release fixture exits nonzero. The same verified inputs serve both deployment bases for a release.

```bash
python3 -B migration/ocsf/upgrade_preflight.py check-stage \
  --root "$PWD" --report "$preflight" --sha256 "${PREFLIGHT_SHA256:?digest from the qualification job}"
```

Generate the candidate audit and site input using the same source version. Review every row that gained, lost or changed its resolution. Run the website build from its matching checkout with Node 24, then test direct links, version diffs, field and observable pages, downloads and search at the deployed base path. Use the full audit for the browser timings. [Site build and preview commands](site/README.md)

Benchmark the candidate against the official versioned OCSF Schema Browser. Open the same source class or object in both browsers, confirm the displayed release, and perform the same keyboard or pointer action. Run the prior ECSpect build alongside the candidate to attribute improvements. Record the exact URLs, hosting locations, browser, viewport, network and CPU settings, cache state, raw samples and p75 for desktop and mobile. Report LCP, CLS and measured interaction latency separately from the time until a query returns usable results. Label controlled browser timings as lab data. For a matched task, start on Authentication in each browser and find the meaning of `severity_id = 4`. Both should return **High** and “Action is required immediately.” Record completion and time to the visible answer. For an ECSpect correspondence search, record time to its audited target and evidence as a separate task. An OCSF attribute definition alone supplies no target-mapping evidence. [Official Authentication class](https://schema.ocsf.io/1.10.0/classes/authentication#severity_id-4)

Before collecting the timed visits, exercise the filter in the browser at both deployment bases. Confirm that a visible, nonmatching attribute disappears, a matching row stays visible and the expected answer is present after opening its link. Inspect each application script’s response content type and record the HTML response’s `Content-Encoding`, encoded body size and decoded body size. Repeat those checks on the largest HTML route from the full build. When comparing hosts, record the time to first byte separately so the reader can see how much time each browser spent waiting for the server.

For a worked comparison, the 1,300-visit rehearsal measured a mobile first mapping search of 1.69 s on the optimized OCSF 1.10 site and 3.99 s on its predecessor. The 1.10 severity lookup took 1.34 s from cold navigation on locally served ECSpect and 7.84 s on public schema.ocsf.io. From the first interaction on an open page, the official browser displayed the answer in 0.54 s and ECSpect in 0.63 s. The report retains the raw samples, browser settings, hosting and both deployment bases. [Matched browser report](https://github.com/f1b0-gh/ecspect/blob/a380d1cfeb1e16c4b145324f9eaf05390a21e63b/migration/website/matched-12276e4c/README.md)

```bash
"$CANDIDATE_CLI" crosswalk-audit "$CANDIDATE_ROOT" "$EVIDENCE/candidate.audit" \
  --ocsf-version "$TO_VERSION" --parallel-native
"$CANDIDATE_CLI" site-export "$CANDIDATE_ROOT" "$EVIDENCE/candidate.audit" \
  "$EVIDENCE/candidate.site-input" --ocsf-version "$TO_VERSION"
```

### Publish the correspondence CSV release

Keep both qualified native audits and their native Git commit. Stage the three CSVs for each version, compare class, group and field counts to their native summaries, and publish the original CSVs, deterministic gzip copies and checksum manifest together on GitHub Releases. Download every asset without credentials and verify its SHA-256. Share the GitHub release URL once those checks pass. When the website is next published, link directly to that release, record the website renderer revision and retain the previous deployment package for rollback. [CSV and GitHub Pages publication commands](https://github.com/f1b0-gh/ecspect/blob/main/site/PUBLISHING.md#publish-the-correspondence-downloads)

### Verify an installed conversion catalogue

For the authoring installation or an explicitly selected OCSF conversion feature, package the four input directories recorded by the native snapshot. Give this archive its own digest and retain the separate minimal production catalogue used by the validation canary. Extract the archive in an empty directory, compare its complete Nickel fingerprint with the candidate audit, then prepare a new or changed mapping through the installed registry. Set `REGISTERED_MAPPING` to an ID from the candidate’s versioned manifest.

```bash
candidate_commit=$(git -C "$CANDIDATE_ROOT" rev-parse HEAD)
git -C "$CANDIDATE_ROOT" archive --format=tar.gz "$candidate_commit" -- \
  catalogue correspondences reference crates/ecspect-core/reference \
  > "$EVIDENCE/conversion-catalogue.tar.gz"
sha256sum "$EVIDENCE/conversion-catalogue.tar.gz" > "$EVIDENCE/conversion-catalogue.sha256"
(
  set -eu
  scratch_parent=${ECSPECT_SCRATCH_ROOT:-/tmp/ecspect}
  mkdir -p -- "$scratch_parent"
  install_dir=$(mktemp -d "$scratch_parent/installed-conversion.XXXXXXXX")
  trap 'rm -rf -- "$install_dir"' EXIT
  tar -xzf "$EVIDENCE/conversion-catalogue.tar.gz" -C "$install_dir"
  "$COLLECTOR" snapshot "$install_dir" > "$EVIDENCE/installed-inputs.json"
  jq -e --arg sha "$(jq -er .sha256 "$EVIDENCE/candidate.audit/inputs.json")" \
    '.sha256 == $sha' "$EVIDENCE/installed-inputs.json"
  "$CANDIDATE_CLI" crosswalk-native-prepare-batch "$install_dir" \
    --ocsf-version "$TO_VERSION" "${REGISTERED_MAPPING:?}" > "$EVIDENCE/installed-mapping.json"
)
```

Check the prepared declaration’s ID, source version, target owner and expected fields. Repeat with a retained mapping on the previous selector. For a newly introduced declaration, exercise its refusal on the old selector. Archive the matching CLI and collector alongside these receipts.

Verify field documentation on the installed authoring package too. Use one custom field deployed by a consumer and one native ECS field. The 1.9 and 1.10 rehearsals looked up the File Inventory extension with the following command. Set `AUTHORING_ROOT` to the extracted authoring archive.

```bash
"$CANDIDATE_CLI" catalogue-field "$AUTHORING_ROOT" states/file_inventory ecspect.target.query.result \
  > "$EVIDENCE/custom-field-consultation.json"
jq -e '.documentation_status == "additive_definition_available" and .native == null and .additive != null' \
  "$EVIDENCE/custom-field-consultation.json"
```

This lookup uses `reference/ecs/9.5.0-documentation.ncl`. The minimal 1.9 validation package omits that file. An I/O error when consulting that package leaves the field definition unverified. The full authoring package returned the extension definition and identified the owning File Inventory state. [Worked installed-package result](migration/ocsf-1.10.0/custom-field-consultation.json)

Publish the deprecation inventory for the release pair alongside its exact successor definitions. Register both compiled SHA-256 values in the release pins. With Node 24, regenerate the website data from the same compiled snapshots used in step 2.

```bash
pair="migration/ocsf-$TO_VERSION"
node site/scripts/generate-deprecation-targets.mjs \
  "$EVIDENCE/upstream/before.compiled.json" "$EVIDENCE/upstream/after.compiled.json" \
  "$pair/deprecations.json" "$pair/ocsf-versions.json" "$pair/deprecation-targets.json"
```

Append the pair to `site/ocsf-comparisons.json` with its exact `from_version`, `to_version` and migration directory. Keep all earlier entries so historical links and downloads stay available. Open `versions/ocsf-VERSION/deprecations/` for both versions beneath the deployed base path. Follow one inherited annotation to its original release and every successor of a split field to its own scoped definition. Check the same URLs with JavaScript disabled. Verify the new pair’s raw report at `versions/ocsf-FROM-to-TO/deprecations.json`. [Register another OCSF comparison](site/README.md#register-another-ocsf-comparison)

## 6. Switch one consumer, verify, then promote

Install the candidate CLI, SDK and catalogue beside the working versions. Select the candidate release and dataset contract for one isolated producer. Publish the same canary, retain its operation ID and receipt, restart the reader and read it back from each enabled destination. Exercise an interrupted acknowledgement. Verify one logical publication, timestamp precision, tenant boundaries, observable tuple ownership and historical reads with their original descriptors. Then switch the remaining consumers in rehearsal and repeat. [Eight-node lab and destination acceptance criteria](upgradeplan.md)

Exercise observable queries across the switch using two answers from the same DNS event. Query each genuine name/address pair and each name combined with the other answer's address. Repeat with the historical and candidate physical selections after rollback. With the maintained `dns-record` observable, 16 genuine queries in Antalya each returned one match and all 18 crossed queries returned zero. [Consumer and observable rehearsal receipt](migration/ocsf-1.10.0/consumer-rehearsal.json)

For an Elasticsearch index that stores DNS answers as ordinary objects, term filters across the name and address fields can match two different answers in the same document. Use this read path for the existing mappings.

1. Open a point in time on the active alias. Use the field filters to select candidate documents and request their complete `_source`.
2. Page with `search_after` and the latest returned point-in-time ID until the terminal empty page. Check shard failures, timeouts and returned totals. Close the point in time.
3. Identify the physical index and its registered dataset, producer occurrence, observable registry and preparation plan. Run that release's native lookup over each returned event and emit the matching occurrence. Record both the candidate-document count and the authenticated observation count.

The two-release Elasticsearch rehearsal read 24 candidate hits over 36 pages. Six genuine queries each returned one authenticated observation, and all six crossed queries returned zero. For Iceberg, reopen every retained snapshot and compare nested nulls, list order and timestamp precision. The tested PyIceberg 0.12.0 `scan().to_arrow()` reader reconstructed an inactive null list as an empty list. DuckDB Iceberg SQL and direct PyArrow reads of manifest-selected Parquet files preserved the original value. [Per-reader results and evidence digests](migration/ocsf-1.10.0/consumer-rehearsal.json)

Promote the exact tested artefacts after CI, dependency review, migration exceptions, site timing, consumer readback and rollback have been accepted. Change the release and contract pins together and record the time, previous and new digests, reader versions and destination snapshots.

Check the dependency graph in each deploying Rust workspace. ECSpect pins the upstream Nickel vector repair in the workspace manifest. Cargo reads dependency patches from the build's top-level manifest. A consumer that embeds the SDK must carry the same pin until its lockfile resolves a published Nickel dependency with the fix. Run `cargo tree --locked -i imbl-sized-chunks` and the advisory audit in that consumer's checkout. The worked release resolves version 0.2.0. [Upstream Nickel fix](https://github.com/nickel-lang/nickel/commit/b81ebe3346971a2cab6d8c618732e65a08776c44) · [RustSec advisory](https://rustsec.org/advisories/RUSTSEC-2026-0292.html)

## 7. Roll back and close the record

Rehearse the CLI and catalogue switch with the installed packages. The helper selects the control, selects the candidate, then restores the control even if the candidate refuses unexpectedly. It checks the exact diagnostics for every input and compares the two control receipts byte for byte. Its selection file lives inside the new evidence directory. Supply the actual release and dataset IDs for the installation being rehearsed.

```bash
fixtures="$PWD/migration/ocsf-1.10.0"
python3 migration/ocsf/rehearse_rollback.py \
  --control "$CONTROL_CLI" "$CONTROL_ROOT" "$CONTROL_RELEASE" "$CONTROL_DATASET" "$SELECTION" \
  --candidate "$CANDIDATE_CLI" "$CANDIDATE_ROOT" "$CANDIDATE_RELEASE" "$CANDIDATE_DATASET" "$SELECTION" \
  --events "$fixtures/process-access-canary.ndjson" --expect "$fixtures/process-access-expectations.json" \
  --output "$EVIDENCE/cli-rollback"
jq -e '.status == "passed"' "$EVIDENCE/cli-rollback/receipt.json"
```

If a required check fails after the switch, stop new candidate submissions, reconcile any in-flight operation by its original receipt, and restore the old CLI, catalogue, consumer pins and website as one release. Run the control canary again. Read a record written before the upgrade and read the candidate canary with its matching descriptor. Compare values, counts, diagnostics and observable tuples to the saved control results. Preserve committed candidate data and both sets of receipts through the retention window.

The packaged 1.9 → 1.10 → 1.9 rehearsal ran on the private lab and on a second installation. Each arm accepted the same valid event and refused the same two invalid inputs. Restoring 1.9 reproduced the original receipt bytes in both environments. [Packaged rollback receipt and binary hashes](migration/ocsf-1.10.0/packaged-rollback.json)

Archive the two release identities, machine-readable diffs, custom package decisions, conversion and destination results, browser measurements and the rollback result. Use that record as the control for the next upgrade.
