# ECSpect upgrade plan and operator runbook

For the repeatable procedure used on every release, follow [Upgrading ECSpect and OCSF](UPGRADING.md). Run the [release-pair preflight](UPGRADING.md#preflight-the-staged-website-inputs) before dispatching the four website builds. After verification, [publish the correspondence CSV release](UPGRADING.md#publish-the-correspondence-csv-release).

## Native qualification of the OCSF 1.10 migration

Eight dedicated Scaleway workers prepared both registries using commit `e4c4576e52ce6e043906ded328a30153d7dadf76`. The collector authenticated the source, independently checked every exported CSV cell and reconciled the release decisions against the initial audit. The first repair passed registration preparation but its collector refused two missing physical-site ownership entries. The subsequent candidate reproduced the 1.9 audit, then its 1.10 collector found that the Process container privilege projection lacked its source description. The final candidate describes the flag on both owners. Comparing the complete prepared registrations with those of the preceding candidate found identical bytes throughout 1.9. In 1.10 only the Process Activity registration changed, adding the two object-level descriptions. The final candidate passed both ownership tests, the complete collector, release Clippy, both package installations and the 664-case observable replay. The receipts identify the executable SHA-256 values for this run. [Verification receipts](migration/ocsf-1.10.0/mapping-verification.json)

| Result | OCSF 1.9.0 | OCSF 1.10.0 |
| --- | ---: | ---: |
| Native declarations | 2,588 | 2,606 |
| Completed preparation batches | 647 | 652 |
| In-scope OCSF attributes | 7,708 | 8,154 |
| Attributes with a verified structural link | 7,708 | 7,772 |
| Reviewed source-only attributes | 0 | 382 |
| Verified mapping rows | 74,774 | 75,163 |
| Historical rows retaining a review flag | 42 | 66 |
| Attributes outside delivery scope | 196 | 199 |

Each of the 454 initially unlinked source attributes has an explicit, definition-pinned decision. 72 now have a verified target on the relevant occurrence. The other 382 retain the reported OCSF fact without assigning it a misleading target. The eight previously linked risk attributes are restored on all four finding classes. [Field-level decisions and evidence](migration/ocsf-1.10.0/mapping-review.json)

All 66 historical assertions retain their original source, target and audit group. For 38, the report identifies the exact native scope and verified replacement rows. The other 28 remain historical-only. For example, the Compliance Finding remediation article preserves its individual timespan members, while the Patch State article has a distinct owner and lacks that conversion. [Historical review and amendments](migration/ocsf-1.10.0/historical-review/README.md)

The historical 1.9 selector reproduced all 7,904 source inventory entries, 74,816 mapping rows, 9,043 groups and 100 class routes from the previous sealed control. The separate original-release workspace and explicit corpus checks use the 1.9-only source. [Cross-build control](migration/ocsf-1.10.0/historical-compatibility.json) · [Original 1.9 historical assertions](https://github.com/f1b0-gh/ecspect/blob/67749e56e712f33b2d279057ece967eca353d7ca/migration/ocsf-1.9.0/historical-review/README.md)

## Initial rehearsal on 6 December 2026

The eight-node private rehearsal completed on native commit `12276e4c3ba20dab9fe6f2188ae31ea0d8baa87f`. Each release passed all 647 four-registration batches. Independent reconciliation checked every exported CSV cell. Production cutover remains open.

| Result | OCSF 1.9.0 | OCSF 1.10.0 |
| --- | ---: | ---: |
| Registrations prepared | 2,588 / 2,588 | 2,588 / 2,588 |
| In-scope source attributes linked | 7,708 / 7,708 | 7,700 / 8,154 |
| Mapping rows structurally verified | 74,774 / 74,816 | 74,750 / 74,816 |
| Mapping rows under review | 42 | 66 |
| Attributes excluded by scope | 196 | 199 |

Of the 454 unlinked 1.10 attributes, 446 entered scope with this release. The other eight are `risk_details` and `risk_score` on four finding classes where OCSF removed the `security_control` profile binding. The same change moved 24 historical mapping rows into review. These initial review items are resolved or explicitly retained in the native qualification above. Semantic equivalence requires independent event and readback evidence. [Named paths, affected rows and audit hashes](migration/ocsf-1.10.0/native-crosswalk-public.json)

The packaged CLI passed the 1.9 → 1.10 → 1.9 rehearsal and reproduced the original 1.9 output byte for byte. The consumer rehearsal exercised Normalizr, Pipelinr, Detectr and Ursus with Elasticsearch, Antalya and Iceberg. The receipt identifies the test-specific Detectr binding and Iceberg v3 projection, and the PyIceberg 0.12.0 null-list readback limitation. Recovery of the original production installation still requires its retained checkout or release archive. [Consumer and destination evidence](migration/ocsf-1.10.0/consumer-upgrade-public.json)

Website commit `60195fe2ff45f037961a7a8296dd6429fa808dfd` passed at both `/` and `/ecspect/` for both releases. Each 1.10 build contains 101,439 pages. The checks exercised every internal link, every correspondence row, all 268 observable recipes, and the version and deprecation pages. Across both browser environments the worst per-route p75 was 304 ms for largest contentful paint, 948 ms for the first search and 19.9 ms for repeat searches at 10 Mbit/s and 40 ms latency. The four static archives are staged for release. [Archive hashes, per-build browser results and package rollback](migration/ocsf-1.10.0/qualified-rehearsal.json)

The hosted debug and release jobs for the qualified commit ended before a runner started. Rerun both jobs once runner access is restored. Review the mapping dispositions and retained production recovery evidence before promoting the stack. [Hosted CI run](https://github.com/f1b0-gh/ecspect/actions/runs/47655151571)

## Release decision

Upgrade the OCSF source reference from **1.9.0 to the published 1.10.0 release**. Keep both versions addressable through qualification and rollback. ECSpect's maintained catalogue remains Nickel. The compiled upstream OCSF documents are reference inputs. Run deployment rehearsals against isolated destinations and retain the current consumer pins until the candidate passes the gates below.

| Input | Exact revision |
| --- | --- |
| ECSpect control | `f396bab22c5414689788dae177a6a06076e7a522` |
| OCSF 1.9.0 | Tag `1.9.0`, commit `856d462bd20dc46cc1ffed2dfffe3b91ef0fbeba` |
| OCSF 1.10.0 | Published tag **`1.10`**, commit `2d209039d9c476ab76e83fb58b6f99374d40a994` |
| Historical 1.10.0-dev | `9f5fd5408fc05c44ffa5826956c07e84b0ef8963`, the release commit's parent. Use for development-to-release comparisons. |
| Native toolchain and formats | Rust 1.99.1, Arrow/Parquet 59.3.3, ECS 9.5.0 |

Read each checkout's `version.json` before using it. Upstream `main` already declares `1.11.0-dev`. The differently named tag `v1.10.0` also resolves to source declaring `1.11.0-dev`. [Published release](https://github.com/ocsf/ocsf-schema/releases/tag/1.10) · [Release version file](https://github.com/ocsf/ocsf-schema/blob/2d209039d9c476ab76e83fb58b6f99374d40a994/version.json)

## ECSpect pull request stack

Open the runbook against `main`. Open each following PR against the branch in the preceding row so its Files changed tab shows one review unit. Record the parent PR and exact head tested in each description. After merging the parent, retarget the child to `main` and check its diff and CI at the new head. Merge from the bottom of the dependency chain upward, starting with the runbook.

| Order | ECSpect review unit | Evidence for review |
| --- | --- | --- |
| 1 | Upgrade runbook and lab procedure | Exact upstream revisions, operator commands, rollback and acceptance criteria |
| 2 | Reproduce and retain the release comparison | Both schema fingerprints, upstream validator result, scoped path inventory and worked custom extension |
| 3 | Resolve inherited source and target ownership during site export | Real control audit, inherited placement cases and refusal of forged references |
| 4 | Improve catalogue search and exercise observable pages | Full-index transfer and latency, assembled-site journeys, search correctness and accessibility |
| 5 | Register both OCSF references and select versions | Explicit per-version pins, historical replay and refusal of mixed versions |
| 6 | Produce typed diffs and qualify mappings, observables and custom packages | Disposition of existing and new paths, independently checked conversions, collision and rollback fixtures |
| 7 | Qualify the release package and consumer cutover | Exact binaries, locked dependencies, destination readbacks, duplicate protection and a rollback drill on the eight dedicated lab nodes |
| 8 | Finish ECSpect and publish the release record | Full website journeys and timing distributions, observables with historical readback, accepted conversion coverage, reproducible installation and restored previous release |

The 1.10.0 rehearsal recorded its first audit in [#41](https://github.com/f1b0-gh/ecspect/pull/41). The next four PRs add the review procedure, native field bindings, the cross-build 1.9 control and historical decision amendments. The website PR uses that stack for its native inputs. [Review procedure #42](https://github.com/f1b0-gh/ecspect/pull/42) · [Mappings #43](https://github.com/f1b0-gh/ecspect/pull/43) · [1.9 control #44](https://github.com/f1b0-gh/ecspect/pull/44) · [Amendments #45](https://github.com/f1b0-gh/ecspect/pull/45) · [Website #46](https://github.com/f1b0-gh/ecspect/pull/46)

The original 1.9 checks have their own repair branch from `main` so reviewers can reproduce the historical failures. The dual-release package PR incorporates that repair and uses the website branch as its parent. The final ownership and migration qualification PR builds on the dual-release package PR. [Original workspace #47](https://github.com/f1b0-gh/ecspect/pull/47) · [Original package repair and corpus #48](https://github.com/f1b0-gh/ecspect/pull/48) · [Dual-release packages #49](https://github.com/f1b0-gh/ecspect/pull/49) · [Corrected native qualification #50](https://github.com/f1b0-gh/ecspect/pull/50)

Keep infrastructure changes in Factory and ScaleOps. Link the reviewed infrastructure revision and node inventory from the ECSpect qualification PR. Keep deployment credentials and customer schema contents in their approved private stores.

## 1. Reproduce the upstream comparison

Run the following from the ECSpect checkout with Git, uv and Python available. It saves logs and the full source patch in a fresh evidence directory. The two compilers use separate Python environments because they support different interpreter versions. The temporary source trees are removed on exit.

```bash
set -euo pipefail
evidence_dir=$(mktemp -d "$PWD/ocsf-upgrade-evidence.XXXXXXXX")
mkdir -p /tmp/ecspect
scratch=$(mktemp -d /tmp/ecspect/ocsf-upgrade.XXXXXXXX)
trap 'python3 -c "import shutil,sys; shutil.rmtree(sys.argv[1])" "$scratch"' EXIT
old=856d462bd20dc46cc1ffed2dfffe3b91ef0fbeba
new=2d209039d9c476ab76e83fb58b6f99374d40a994
git clone --quiet --branch 1.10 --single-branch https://github.com/ocsf/ocsf-schema.git "$scratch/repo"
for pair in "1.9.0 $old" "1.10.0 $new"; do
  read -r version revision <<< "$pair"
  mkdir "$scratch/$version"
  git -C "$scratch/repo" archive "$revision" | tar -xf - -C "$scratch/$version"
  python3 -c 'import json,sys; assert json.load(open(sys.argv[1]))["version"] == sys.argv[2]' \
    "$scratch/$version/version.json" "$version"
done
git -C "$scratch/repo" diff --find-renames "$old" "$new" > "$evidence_dir/upstream.patch"
uv venv --python 3.13 "$scratch/validator"
uv pip install --python "$scratch/validator/bin/python" 'ocsf-lib==0.10.4'
uv venv --python 3.14 "$scratch/compiler"
uv pip install --python "$scratch/compiler/bin/python" 'ocsf-schema-compiler==1.1.1'
for version in 1.9.0 1.10.0; do
  "$scratch/compiler/bin/ocsf-schema-compiler" "$scratch/$version" \
    > "$evidence_dir/$version.compiled.json" 2> "$evidence_dir/$version.compiler.log"
done
"$scratch/validator/bin/python" -m ocsf.validate.compatibility \
  "$scratch/1.9.0" "$scratch/1.10.0" 2>&1 | tee "$evidence_dir/compatibility.log"
sha256sum "$evidence_dir"/*.compiled.json "$evidence_dir/upstream.patch" > "$evidence_dir/SHA256SUMS"
```

For comparison with the ECSpect reference, obtain the all-profile, all-platform documents from each release's `/export/v2/schema` endpoint. Preserve the URL, raw hash, canonical JSON hash and compiler version. The legacy export can reject an attribute supplied by multiple profiles. Preserve those profiles. [1.9.0 export](https://schema.ocsf.io/1.9.0/export/v2/schema) · [1.10.0 export](https://schema.ocsf.io/1.10.0/export/v2/schema)

**Verified starting point.** Both release commits compile. Their complete compiled JSON documents equal the corresponding upstream v2 exports. The decoded ECSpect 1.9.0 Nickel reference also matches the 1.9.0 export. The upstream compatibility validator passed all five checks for the two release commits. The run produced a downloadable source diff and retained both sets of hashes. [Full upstream source comparison](https://github.com/ocsf/ocsf-schema/compare/856d462bd20dc46cc1ffed2dfffe3b91ef0fbeba...2d209039d9c476ab76e83fb58b6f99374d40a994) · [Version and hash receipt](migration/ocsf-1.10.0/ocsf-versions.json) · [Validator output](migration/ocsf-1.10.0/ocsf-upstream-compatibility.log)

Run `python3 migration/ocsf/schema_diff.py "$evidence_dir/1.9.0.compiled.json" "$evidence_dir/1.10.0.compiled.json" "$evidence_dir/comparison"` to generate the typed diff. The last argument must be a new directory. Its manifest gives the version and canonical hash at both ends, with pages of up to 100 changes. Each change includes its JSON Pointer, operation, and previous or new value. The published pair has 1,369 changes. Applying them forward and backward reconstructed each complete release. [Comparison manifest](migration/ocsf-1.10.0/comparison/manifest.json)

The eight-node replay resolved every historical mapping source on both references. On 1.10.0, 74,637 previously verified rows retained the same source resolution and 137 changed. Of 42 existing review rows, eight still resolve structurally and 34 remain unresolved. All 2,588 registered declarations per release referenced valid classes and activities. Native conversion receipts separately check whether each target plan prepares and behaves as declared. [Sharded qualification receipt](migration/ocsf-1.10.0/lab-verification.json)

The complete upstream inventories include ECSpect's excluded scope.

| Compiled inventory | 1.9.0 | 1.10.0 |
| --- | ---: | ---: |
| Classes | 87 | 88 |
| Objects | 194 | 201 |
| Profiles | 15 | 16 |
| Class attribute occurrences | 5,811 | 6,110 |
| Object attribute occurrences | 2,093 | 2,243 |

The new class is `dns_zone_transfer_activity` (UID 4015). The new profile is `physical_site`. Changes also reach existing classes through shared objects and profiles. The 1.9.0 ECSpect audit linked all 7,708 in-scope attributes and independently reconciled 74,816 mapping rows. Of those rows, 74,774 have verified paths and 42 carry a review flag. The CSV also records 196 excluded source attributes. Carry these statuses forward individually. [1.9.0 audit](https://github.com/f1b0-gh/ecspect/pull/12) · [Scope policy](knowledge/ocsf-scope.okf.md)

Running ECSpect's scope policy on both compiled releases reproduced the control counts. **1.10.0 has 8,154 in-scope attribute paths, 86 classes and 617 class/activity pairs**. There are 446 added in-scope paths, zero retired paths and 199 excluded attributes. Give each new path a disposition. Also review changes to descriptors and behavior on retained paths. [Full list of added and retired paths](migration/ocsf-1.10.0/ocsf-scope-diff.json)

Both registries now pass a bidirectional route check over 2,588 declarations each. The 1.10 API Activity route explicitly handles the new List activity. All 137 historical rows with a changed structural resolution still resolve. In 36 the profile membership changed, in 84 firewall-rule rows the inheritance changed, and in 17 endpoint rows the domain inheritance changed. The 34 unresolved expressions already had the same diagnostic under 1.9. The review file identifies each row, source and target. [Control routes](migration/ocsf-1.10.0/control-route-coverage.json) · [Candidate routes](migration/ocsf-1.10.0/candidate-route-coverage.json) · [Changed and unresolved rows](migration/ocsf-1.10.0/historical-path-review.json)

## 2. Add version selection and generate the ECSpect migration diff

1. **Register the candidate alongside the control.** Pin the 1.10.0 reference and provenance, and add an explicit version selector to reference loading, conversion preparation, crosswalk audit and site export. Start with `catalogue/release/main.ncl`, both OCSF provenance copies, the compiled `SOURCE_SHA` in `crates/ecspect-core/src/conversion.rs`, conversion registration/preparation, the scope policy, and the audit/site readers. Record the upstream JSON and generated Nickel byte hashes separately. Existing callers and historical receipts must continue to resolve their original version. Test an event's reported schema version against the version selected for its source. Reject unknown versions, mismatched source hashes and mixed-version preparation batches.
2. **Diff complete definitions.** Produce machine-readable before/after values and a browsable, paginated summary. Cover classes and activity UIDs, objects, attributes, profiles, types, enums, constraints, requirements, cardinality, ownership, extension namespaces, and observable IDs. Include additions, removals and changed meanings under stable IDs. Keep documentation-only changes identifiable. Record any proposed rename explicitly.
3. **Replay the mappings.** Use the 1.9.0 audit as a control. Resolve every audited source path and activity against 1.10.0. Preserve the mapping row ID, provenance, source owner chain, array boundaries and target. Record revalidated, changed, unresolved and excluded rows with reasons. Recompute coverage of newly introduced source elements separately. Apply the existing Unmanned Systems and aviation exclusions against the new ownership graph.
4. **Test behavior.** Reprepare the affected conversion plans on 1.10.0. For each changed family run independent acceptance and refusal fixtures through the SDK. Include unknown enum values, an invalid cardinality, a profile-dependent field, and a DNS zone transfer event. Record omissions and losses. Re-run the equivalent 1.9.0 fixtures. Compare outputs and diagnostics as well as schema acceptance.

**Pass condition.** Every baseline row and every new in-scope item has a recorded disposition. Every claimed conversion has an independently checked runtime result. Both versions can run from a clean checkout with their own receipts. Publish uncovered branches and withhold promotion wherever a required contract still fails.

### Prepare dedicated nodes in the Scaleway Ursus lab

Use the existing private Kapsule cluster `testarchi-ursus` in `fr-par-1`. A read-only inventory on 6 December 2026 showed one Ready `ursus-controller` node and four Ready `ursus-workers` nodes. Factory's `ursus-perf.ncl` owns the infrastructure definition. ScaleOps holds the enrolled OpenTofu state and the `k` wrapper for bastion access. The similarly named Factory `benchmark-pool` command targets `testarchi-lookout`, a different cluster. The local operator guide is `../scaleops/.local-ops/testarchi-ursus/README.md`. [Factory Ursus lab configuration](https://github.com/f1b0-gh/factory/pull/4)

1. **Capture the starting state.** From the ECSpect checkout run the commands below. Record the current cluster and pool IDs, node UIDs, provider IDs, zone, workload placement and any other booked lab trials. Use the same inventory at teardown.

```bash
set -euo pipefail
lab=../scaleops/.local-ops/testarchi-ursus
"$lab/k" get nodes -L k8s.scaleway.com/pool-name,topology.kubernetes.io/zone
"$lab/k" get nodes -o custom-columns='NAME:.metadata.name,UID:.metadata.uid,PROVIDER:.spec.providerID'
"$lab/k" get pods -A -o wide
```

2. **Provision a migration pool.** Add a separately named private pool to Factory's Ursus lab definition. Use eight private `PRO2-S` nodes in `ecspect-migration`. Reserve four for the 1.9.0 control and four for the 1.10.0 candidate, with one active verification worker per node. Inherit the lab network and private-node settings. Use the taint `workload=ecspect-migration:NoSchedule`. Confirm zonal quota and allocatable memory and disk for the catalogue audit, site export and destination tests. Render the updated stack into the enrolled ScaleOps lab environment and save an OpenTofu plan against `testarchi-ursus/infra`. Inspect the resource addresses, cluster ID, count and actions. Apply the saved plan only when it creates the intended migration resources and preserves the existing controller, workers, network and storage. Save the reviewed change summary and before/after counts in the run receipt. Keep the plan and state in the private operator directory.
3. **Prove placement.** Wait for all eight migration nodes to be Ready and verify eight distinct provider Instance IDs. Give each job a selector `k8s.scaleway.com/pool-name=ecspect-migration` and an exact toleration for the migration taint. Use required pod anti-affinity on `kubernetes.io/hostname` for concurrent control and candidate workers. Use a run-specific namespace, destination tables and storage prefixes. Capture pod-to-node and node-to-Instance identities before and after each run. A larger pod count alone does not demonstrate separate machines. The reference timing protocol is in `../scaleops/docs/plans/2026-12-06-ursus-component-validation.md`.
4. **Run the migration and rollback.** Replay the same frozen inputs on 1.9.0 and 1.10.0. Use the datasets, observables, consumer checks and receipt comparisons below. For performance measurements, reserve a timing window, match resource limits, then swap control and candidate across the two groups of four hosts. Record cache state, disk or memory pressure and retries. Preserve the catalogue, Parquet, snapshot, browser and rollback evidence outside node-local storage and verify its hashes before releasing capacity.
5. **Return the lab to its recorded capacity.** At the end of the dedicated pool reservation, remove only the rehearsal's jobs and temporary storage after their readbacks complete. Remove the migration pool through the same Factory definition and enrolled ScaleOps state, reviewing the exact resource IDs in the teardown plan. Recheck the original pools, workloads and node counts and record resource release. The ScaleOps lab retirement procedure applies to retiring the entire environment.

On 6 December the enrolled OpenTofu stack created the private eight-node pool. The Scaleway API reported the pool Ready with public IPs disabled. Kubernetes reported eight distinct Ready Instance IDs in `fr-par-1` with the migration taint. The original controller and four worker node UIDs matched their pre-change inventory. Placement evidence is retained in the private ScaleOps lab directory `ecspect-migration-20261206/`.

### How to run an ECSpect upgrade rehearsal

The control ECSpect release embeds 1.9.0. Use the candidate ECSpect commit that includes both version-aware admission and the audit/site selector. The tested implementation sequence is available in [SDK version admission](https://github.com/f1b0-gh/ecspect/pull/20), [candidate catalogue registrations](https://github.com/f1b0-gh/ecspect/pull/21) and [version-aware audit and export](https://github.com/f1b0-gh/ecspect/pull/22). Use clean, separate checkouts. For a fresh 1.9.0 rehearsal, set the control checkout to `025f806539d4ef48e8f75c9ac5a9227ab8e4fcf2`. It retains the catalogue of `f396bab` and fixes that binary’s refusal of valid inherited placements in the full site export. Record the control exporter commit and keep the original deployed binary in the rollback capture. [Control exporter fix](https://github.com/f1b0-gh/ecspect/pull/17) The candidate must include the 1.10.0 Nickel reference, provenance, scope policy and reviewed mapping changes. Check the release manifest and source hashes before accepting any generated result.

1. Make a private capture of the deployed release commit, catalogue archive hash, package manifests, consumer contract pins and destination receipts. Restore that capture into an isolated control environment and run one known event end to end. Preserve this result for the final rollback comparison.
2. Set `CONTROL_ROOT` and `CANDIDATE_ROOT` to the two absolute checkout paths. Set `UPGRADE_RESULTS` to the absolute path of a new evidence directory and `UPGRADE_EVENTS` to an absolute path containing known-good NDJSON for the selection below. Keep acceptance and intentional refusal fixtures in separate files so unexpected rejection cannot pass the positive check. Run from a fresh Bash shell with Rust 1.99.1 and sufficient build space.

```bash
set -euo pipefail
: "${CONTROL_ROOT:?}" "${CANDIDATE_ROOT:?}" "${UPGRADE_RESULTS:?}" "${UPGRADE_EVENTS:?}"
mkdir "$UPGRADE_RESULTS"
mkdir -p /tmp/ecspect
build_scratch=$(mktemp -d /tmp/ecspect/ocsf-upgrade-build.XXXXXXXX)
trap 'python3 -c "import shutil,sys; shutil.rmtree(sys.argv[1])" "$build_scratch"' EXIT
for profile in control candidate; do
  root=$CONTROL_ROOT
  release=release
  dataset=datasets/pipeline/sysmon_process_access
  version_options=()
  if [[ $profile == candidate ]]; then
    root=$CANDIDATE_ROOT
    release=release/ocsf_1_10_0
    dataset=datasets/ocsf_1_10_0/pipeline/sysmon_process_access
    version_options=(--ocsf-version 1.10.0)
  fi
  (
    cd "$root"
    git rev-parse HEAD > "$UPGRADE_RESULTS/$profile.commit"
    cargo fmt -p ecspect-core -p ecspect-sdk-core -p ecspect-cli -- --check
    cargo fetch --locked
    CARGO_TARGET_DIR="$build_scratch/$profile" cargo build --release --workspace --locked --offline --all-features
    cli="$UPGRADE_RESULTS/ecspect-$profile"
    install -m 755 "$build_scratch/$profile/release/ecspect" "$cli"
    sha256sum "$cli" > "$UPGRADE_RESULTS/$profile.binary.sha256"
    "$cli" check-bindings "$root" > "$UPGRADE_RESULTS/$profile.bindings.json"
    "$cli" check-data "$root" "$release" "$dataset" process_access \
      "$UPGRADE_EVENTS" > "$UPGRADE_RESULTS/$profile.accepted.ndjson"
    "$cli" crosswalk-audit "$root" "$UPGRADE_RESULTS/$profile.audit" "${version_options[@]}" \
      > "$UPGRADE_RESULTS/$profile.audit-run.json"
    "$cli" site-export "$root" "$UPGRADE_RESULTS/$profile.audit" "$UPGRADE_RESULTS/$profile.site-input" "${version_options[@]}" \
      > "$UPGRADE_RESULTS/$profile.site-run.json"
  )
done
```

3. Check the actual version, catalogue fingerprint and dataset/source-contract fingerprint recorded by each run. Run the same command with the refusal fixtures and verify the exit status, affected record and expected diagnostic. Repeat for every deployed dataset/selection and custom package. Compare the two sets of audit rows by mapping identity and source/target occurrence. Retain the diff of expected changes alongside the observed diff.
4. Build the site using its matching `site-input` export and the checked-in site recipe. Verify the destination matrix in step 5. Switch one isolated consumer to the candidate package and its newly admitted contract pin, publish a canary, reopen the destination and reconcile its receipt. Repeat for the remaining consumers before any production change.
5. To roll back, restore the captured consumer configuration, the matching 1.9.0 CLI/package and site export as a unit. Rerun the original control event and confirm both historical and new records are handled by the correct reader. Recover the canary receipt before retrying an ambiguous append. Record the observed results and preserve both versions' descriptors.

The 1.10 comparison also found 60 new optional members in 20 object types used by already registered source-owned record conversions. The existing contract retains the original event and returns an `unconverted_source_member` advisory with the member's exact source pointer. For example, 1.10 transport payload byte counts exclude headers, so they cannot overwrite the existing transferred-byte counters. The [per-registration decision record](migration/ocsf-1.10.0/source-owned-additions.json) distinguishes those advisories from projected fields. Tests cover a supplied zero and a payload count above the exact JavaScript integer range.

### Upstream and custom deprecations

Run the [deprecation review in the operator procedure](UPGRADING.md#review-deprecations-before-changing-a-writer) on both the base schemas and the base-plus-extension schemas. The release-specific [inventory](migration/ocsf-1.10.0/deprecations.json) contains 191 retained occurrences and one occurrence added through the new DNS Zone Transfer class. Keep its original deprecation date and exact successor. Exercise old, new, equal and conflicting values at each affected producer, reader and observable query. Retain the prior descriptor until historical queries and rollback pass.

## 3. Upgrade custom schemas

Inventory each private schema before changing it. Record its maintainer, name, namespace/UID, version, source digest, supported base versions, owning consumer, and representative valid and invalid events. Keep private schemas and their diffs inside the authorized environment.

| What the operator owns | How to upgrade it | Evidence to retain |
| --- | --- | --- |
| An OCSF source extension | Pin its source in a separate directory. Compile it over each pinned upstream release with the default shadowing checks. Compare each combined schema with its base and with the preceding combined schema. Check namespace and UID collisions with upstream and with other installed extensions. | Extension identity and digest, typed diff, collision results, fixtures for both versions |
| An ECSpect Nickel package | Update its declared base catalogue, ECS and OCSF compatibility through the native package contract. Recompute dependency and payload hashes, verify declared ownership, and stage composition against the exact base fingerprint. | Package and manifest identities, composition receipt, generated dataset/source-contract pins |
| A custom field newly supplied by upstream | Review meaning, type, cardinality and occurrence ownership. Declare the replacement, reason, version and supported migration kind. Replay conflicting values, refusal and loss cases. Preserve customer data and old descriptors until all references can be retired. | Old/new field mapping, conversion or manual decision, per-record results, retention and rollback evidence |

To compile a private extension, run this inside the scratch environment from step 1 before its shell exits. `OCSF_EXTENSIONS_DIR` is the parent of the extension directories, each with its own `extension.json`. Use a private evidence destination.

```bash
for version in 1.9.0 1.10.0; do
  "$scratch/compiler/bin/ocsf-schema-compiler" -e "${OCSF_EXTENSIONS_DIR:?set the extensions parent directory}" \
    "$scratch/$version" > "$evidence_dir/$version.with-extensions.json"
done
```

Use the same diff command on the two `with-extensions.json` outputs, supplying a new private result directory. To isolate changes introduced by the extension on one base version, compare that release's compiled base with its combined schema. Keep all four input hashes and both extension versions in the deployment record.

The example extension `upgrade_demo` compiled against both releases with the same namespaced object, required UID field, field type and extension identity. The receipt includes both JSON input files. Its UID is local to this test. Use your organization's registered identity for deployment. [Worked extension example](migration/ocsf-1.10.0/ocsf-extension-example.json)

Exercise each real private package with its owner's fixtures. Include a preserved custom field, a new native collision, two extensions claiming the same identity, a stale base fingerprint, a refused conversion and restoration of the previous contract. Publish only authorized examples. [OCSF extension layout](https://github.com/ocsf/ocsf-schema/blob/2d209039d9c476ab76e83fb58b6f99374d40a994/extensions/README.md) · [ECSpect package contract](crates/ecspect-core/src/packages/contract.rs)

## 4. Qualify observables and the website

- Compare the native simple and composite recipes and upstream observable types for both releases. Check field roles, per-occurrence ownership, provenance and links to mappings. Replay an event with two distinct records. Historical lookup must find each real composite and refuse a tuple assembled from different records.
- Put the active schema version on the site and give each comparison a stable URL. Serve the version summary, filtered changes, individual field/observable pages and complete download independently. Preserve direct links and navigation with JavaScript disabled. Exercise the same journeys at `/` and `/ecspect/`.
- Verify the final site with the real catalogue, including search for a rare result, an absent result and a composite observable. Measure cold home, first search, repeated search and detail navigation on desktop and a mobile viewport. Record browser version, CPU/network settings, compressed transfer, time to usable results, largest contentful paint, DOM size and heap. Test both a fresh cache and repeat navigation.
- Use the official OCSF Schema Browser as the external comparison. Match release, route purpose, data and user action. Run cold and repeat visits from the same browser host under identical network and CPU settings, separately for desktop and mobile. Record exact URLs, raw samples, p75 LCP, CLS, interaction latency and time to usable results. Retain the prior ECSpect build as the optimization baseline. Identify workflows unique to either site. [Official Schema Browser](https://schema.ocsf.io/)
- **Proposed acceptance budgets.** On a 10 Mbit/s connection with 40 ms RTT, target p75 cold LCP ≤2.5 s, first full-catalogue search results ≤2 s and subsequent searches ≤200 ms over at least ten runs per journey. The home page must request zero full-catalogue or search-index downloads. Test keyboard interaction during and after a search. Keep a slower-network measurement alongside the primary results.

A Chromium comparison on the 74,816-row audit returned the same 5,170 matches in both runs. The original index transferred 12.05 MB in 12.61 s. The compressed index and interruptible search transferred 0.66 MB in 2.40 s. This single candidate measurement exceeds the proposed 2 s first-search budget. Repeat the measurement through the assembled site's normal search path and publish the p75 before accepting the optimization. [Site build instructions](site/README.md)

## 5. Exercise consumers and destinations

Run one accepted event, one invalid event, one transient failure and one lost acknowledgement through pinned consumer binaries using the same candidate catalogue. Use isolated indices, tables, tenant/source IDs and idempotency keys. Record receipts and read the results back after restarting the reader.

| Path | Required observations |
| --- | --- |
| Normalizr → Pipelinr → Detectr | The admitted JSONL and Parquet carry the expected schema identity. The same receipt survives retry, with one publication. Detectr produces the expected findings and completes the zero-match case. |
| Elastic Bulk | Per-item success and refusal match the input items. Verify partial failure, conflict, ambiguous acknowledgement, retry, and document readback. |
| Parquet → Ursus/Iceberg | Verify field IDs, timestamps and precision, concurrent commit, snapshot readback, schema evolution, historical descriptors and retry after acknowledgement loss. Include nanosecond UTC data against the actual table format. Any precision conversion needs a declared rule and a loss test. |
| Antalya/ClickHouse | Verify confirmed publication, tenant/source isolation, historical simple and composite lookup, replay and restart. Reconcile results with the original normalized events. |

Two rehearsal cases need explicit coverage. Normalizr emits nanosecond UTC timestamps, while the tested Iceberg v2 importer refused that column. Test either an exact capable table/reader or an approved precision conversion. Also reopen a table through a deliberately stale handle after an ambiguous commit and verify the same file is referenced once. A successful retry through a fresh handle misses that failure mode.

**Pass condition.** Each claimed success has the matching event, source pin, destination receipt and readback. Invalid input is distinguishable from retryable failure. Duplicate effect count is zero. [Consumer and destination contracts](knowledge/spec.okf.md)

### Ursus Iceberg writer in the SDK

The SDK writer is a proposal for a later decision. Its supported input schemas and any corresponding Ursus importer changes are still open.

The existing v3 rehearsal used a test-specific, reversible projection. It recorded two snapshots and read 18 rows after rollback. The SDK's native Parquet fixture for findings has five events and 47 leaf columns under four top-level structures. The native Ursus v3 importer accepts flat primitive tables. Publishing the SDK's nested files directly requires support for those structures, their field IDs and list elements. The physical observable table also groups composite members by occurrence. [Rehearsal results](https://github.com/f1b0-gh/ecspect/blob/e4c4576e52ce6e043906ded328a30153d7dadf76/migration/ocsf-1.10.0/consumer-upgrade-public.json) · [Finding fixture](https://github.com/f1b0-gh/ecspect/blob/e4c4576e52ce6e043906ded328a30153d7dadf76/migration/ocsf-1.10.0/historical-review/finding.parquet) · [Ursus importer](https://github.com/f1b0-gh/ursus/blob/cd1e80a9b115e1b8165e2b691cb191061d26f7e2/tools/iceberg-v3/src/import.rs#L141-L150)

For an SDK writer, qualify preparation and commit separately. Bind the input descriptor and file hashes to the registered table UUID and its base metadata. Save the prepared ticket before sending the commit. After a lost reply, recover using that same ticket, verify the snapshot ID and row count, then read the rows with a fresh process. Exercise concurrent commits, old and new custom descriptors, null versus empty lists and composite observable members from two different owners. Record how each supported warehouse and reader handles those cases. [Ursus publication and recovery](https://github.com/f1b0-gh/ursus/blob/cd1e80a9b115e1b8165e2b691cb191061d26f7e2/docs/query-planner/iceberg-v3.md)

## 6. Package, promote and roll back

1. Build the production catalogue, SDK and CLI from a clean candidate checkout with the locked dependencies. Compare the full and minimal catalogue on the same accepted/refused dataset fixtures. Verify both observable modules are present. Record catalogue archive bytes and SHA-256, CLI size and hash, release commit, and distinct profile-specific contract fingerprints.
2. Run the existing GitHub workflow in debug and release. Require the workspace listing to reconcile with executed tests, then run all-target Clippy and the scoped Antislop scan. Record RustSec and npm results against the actual locks. Track an owner, remediation or documented release decision for each finding. The baseline Rust audit found `RUSTSEC-2026-0292` through Nickel; keep that visible through the release decision. [Workspace workflow](.github/workflows/rust.yml)
3. Install 1.10.0 beside 1.9.0 in the rehearsal environment. Exercise representative publication and readback with candidate consumer pins. Capture the old pins, packages, site export, retained descriptors, credentials references and destination snapshot IDs. Verify the digest and restorability of the original legacy checkout or backup.
4. Switch the rehearsal consumers to the candidate. Verify new writes, historical reads, observables and the site version link. Trigger rollback by restoring the old deployment and consumer pins. Read pre-upgrade data again and retry the interrupted publication with its original receipt. Verify effective writes, values and counts. Keep the candidate's committed data available to its matching reader.
5. Promote only after the release owner reviews the diffs, migration exceptions, performance measurements, destination receipts and rollback result. Record the promoted commit and schema/package pins. Keep the previous reader, catalogue and site artifacts for the agreed retention window. Production renames, destructive data rewrites and deployment require a separate cutover decision.

**Release record.** Attach the two source identities, qualified and open mapping counts, extension dispositions, per-consumer results, browser measurements, dependency findings and rollback evidence to the release. Preserve the original receipts and label each result by the commit and schema version it exercised. [Project specification](knowledge/spec.okf.md)

## 7. Finish ECSpect after the migration

1. Reconcile every gate in the project specification against the exact release commit. Publish the inventories of mapped, excluded, pending and refused cases with their reasons. Independently verify semantic claims for conversions and custom packages, including negative cases. Give each outstanding release blocker an owner and a regression or acceptance test.
2. Build the public website from the final catalogue and its matching audit. Test all generated links, downloads and version selectors under the deployment base path. Follow a changed field from the version diff to its evidence, follow each observable kind to its recipe and run the historical query. Record the cold and repeated timings from section 4 and resolve failures before declaring the website complete.
3. Install the production package in an empty environment. Run the CLI, SDK and each deployed consumer through write, fresh-process readback, retry, refusal and rollback. Verify old events with their original descriptors. Reconcile RustSec findings, hosted CI and source-policy checks against the final lockfiles.
4. Put the operator runbook, supported schema versions, diffs, migration exceptions, verified package hashes, website build identity and support boundaries in the release record. Perform the cutover only when the release owner elects to deploy. Retain the previous release and check the new website, consumer receipts and rollback path after deployment.
