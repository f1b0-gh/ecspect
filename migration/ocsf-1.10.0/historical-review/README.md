# Historical correspondence evidence for OCSF 1.10

The published native audit at revision `12276e4c3ba20dab9fe6f2188ae31ea0d8baa87f` contains 66 historical assertions requiring review. The 1.9 audit contains 42 of these. In the other 24, four 1.10 finding classes declare risk assessment attributes directly on the class. The imported assertions carry an earlier profile descriptor.

The reviewed Nickel records are in `correspondences/reviews/ocsf_1_10_0/historical.ncl`. Their scoped replacements identify the registered declaration, source canonical and target field. The original row IDs, source expressions, targets and groups identify the historical assertions across both releases. The eight formerly linked attributes lost their only in-scope paths in the frozen 1.10 audit. The decisions and their complete compiled descriptor hashes are in `risk.ncl` in the same directory.

## Amended historical decisions

The final amendment re-evaluates 18 of the 66 historical assertions. It preserves their original identities and records 38 scoped native replacements and 28 historical-only decisions across the full policy. The SHA-256 of the evaluated amendment, serialized as sorted compact UTF-8 JSON, is `4ebf5cbd51a2b2aef31f2a4721417921169a761908d453c739739542c3f19faa`. [Nickel amendments](amendments.ncl)

Three decisions gained independently verified replacements. For row 11863, the Compliance Finding remediation converter projects the owning KB article’s millisecond duration, seven individually named duration components with integral and decimal representations, and both endpoints. The 17 cited member routes preserve each value on the linked article. The historical Patch State installation scope still has an open KB article timespan branch. For row 11869, Cloud Resources Inventory retains the table in a dedicated source-owned record. OCSF table declares no subtype. For row 11887, Account Change appends a software occurrence for each admitted malware item and emits both `type = Malware` and the malware role on that same occurrence. [Typed native row evidence](amended-native-rows.json)

The baseline verifier read the complete sealed 1.10 audit archive, checked all 18 original source/target/group identities and matched the release-specific proof predicates to 19 native rows. The repaired release’s operator comparison applies those same predicates to its own newly sealed native archive. [Baseline full-audit receipt](amendments-audit.json)

## Reproduce the frozen subsets

Start with the complete 1.9 and 1.10 native audit archives identified in `qualification.json`. Run from the repository root with the frozen CLI. The extractor checks both archive digests and compares the CSV and JSON mapping identities.

```sh
tool=migration/ocsf-1.10.0/historical-review
"$ecspect" inspect correspondences/reviews/ocsf_1_10_0/historical.ncl > "$work/decisions.json"
python3 "$tool/extract_review.py" "$candidate_audit" 1.10.0 "$work/subsets" \
    --decisions "$work/decisions.json" --control-archive "$control_audit"
```

The `1.10.0.csv` subset includes the exact original header, quoting and record bytes. The paired JSON contains every original property of those rows, including source resolution, historical target pointers and diagnostics. The `control-1.9.0.json` map records the previous source descriptor resolution and structural status for the same 66 identities. The `verified-native-rows.json` map records existing candidate native replacements, checked against both original audit files and keyed by their frozen mapping row ID. The finding descriptor inventory compares all 16 class-owned descriptors with their previous release, using SHA-256 of sorted compact UTF-8 JSON. Native paths and runtime examples establish the particular projections described in the review.

## Patch State OS version, historical row 11860

The original source expression accepts any of three device OS members. The registered projections obtain the version string only from `class:patch_state.device.os.version`. The string goes on the qualified host occurrence. The observation records a JSON pointer to that host's `os/version` member. These six frozen native rows identify the route and encoding. [Verified native rows](verified-native-rows.json) · [Qualification receipt](qualification.json) · [Projection implementation](../../../crates/ecspect-core/src/conversion/patch_state_device_os_write.rs)

| Patch installation route | `host.os.version` stores text | `host.target.os.version` stores text | `ecspect.target.host_observation.os.version_ref` stores the pointer |
| --- | ---: | ---: | ---: |
| Event | 73787 | 73790 | 73793 |
| State | 73803 | 73806 | 73809 |

## Reproduce the class-owned risk checks

```sh
cargo test --locked -p ecspect-core --test release_finding_risk -- --nocapture
```

The test loads all four declarations in each release from the real registry. It covers the classified and fallback routes, missing fields, wrong class, rejected values, provider enum labels, exact integers, decimal expansion bounds and replay. It checks the original input bytes and supplied context on every projection.

For the additional physical readback, register `finding-dataset.ncl` as `datasets/review/finding_risk` in an isolated copy of the tested catalogue. Its selection uses the real open finding and its two qualified profiles. Build the matching ECSpect SDK with the `analytics` feature, then run `parquet_readback.rs` with that catalogue and a fresh output directory. The probe projects five Compliance Finding records, validates them, writes native Parquet, reopens the descriptor registry and compares every reconstructed document with its projected input. Its JSON output includes the actual persisted scores and its conversion identity.


The retained 9,620-byte file contains five synthetic records. Read its physical INT64 and BYTE_ARRAY columns directly with PyArrow 24.0.0.

```sh
python3 migration/ocsf-1.10.0/historical-review/physical_columns.py \
    migration/ocsf-1.10.0/historical-review/finding.parquet
```

## Frozen combined Parquet readback

The repeat used Rust 1.99.1 and freshly compiled core and SDK libraries from `3dd586f1f62e225336c2c7f3e93e4a45ca89c72e`. The conversion loaded the unmodified frozen tree and produced native rule digest `da37dcc2c870853e2c07f3dd00791025fee0b46e2d901dc58a1091d212db69a6` against catalogue `d0648a033d019567db06cec578373804c0da64f2cfea8761dfcbffcb2540768a`. The separately registered synthetic dataset had compiled selection SHA-256 `41a5ec1ae82088eb0ac1851ae8c4aa5c395aec573a90d729f463da87ff714904`. The SDK wrote and reopened five complete projected documents using descriptor `42e43749ef1fd58e2b8d7c5dfcb015858f89d7505188e90954f93c9a24133f44`. [Measured projection, dataset, libraries and descriptor](qualification.json)

An independent PyArrow 24.0.0 reader found distinct INT64 values 16,777,216 and 16,777,217, both signed 64-bit endpoints, and the out-of-range decimal text `18446744073709551617` on its separate BYTE_ARRAY column. Every row retained the original Unicode details. The Parquet SHA-256 is `044926c18fd6efeb04e7cb14a7a0d354e74eced4f96a2c35dde647381678ba9d`. [Frozen combined Parquet fixture](finding-3dd586f1.parquet)

Apply the retained patch to the probe in a separate build directory to rerun this version. Supply the immutable repository as the projection catalogue and register `finding-dataset.ncl` under the output directory’s `dataset-source` catalogue. [Probe delta for independent projection and dataset catalogues](frozen-catalogue-readback.patch)

## Iceberg read qualification

The read qualification compares nested and flat layouts, physical time order, per-file timestamp bounds and an additional UTC access column on 262,144 generated findings. It also registers the five-row SDK Parquet file unchanged and checks its original values through Iceberg. [Measured reads](iceberg-read/RESULTS.md) · [Reproduction](iceberg-read/README.md)
