# Historical correspondence evidence for OCSF 1.10

The published native audit at revision `12276e4c3ba20dab9fe6f2188ae31ea0d8baa87f` contains 66 historical assertions requiring review. The 1.9 audit contains 42 of these. In the other 24, four 1.10 finding classes declare risk assessment attributes directly on the class. The imported assertions carry an earlier profile descriptor.

The reviewed Nickel records are in `correspondences/reviews/ocsf_1_10_0/historical.ncl`. Their scoped replacements identify the registered declaration, source canonical and target field. The original row IDs, source expressions, targets and groups identify the historical assertions across both releases. The eight formerly linked attributes lost their only in-scope paths in the frozen 1.10 audit. The decisions and their complete compiled descriptor hashes are in `risk.ncl` in the same directory.

## Reproduce the frozen subsets

Start with the complete 1.9 and 1.10 native audit archives identified in `qualification.json`. Run from the repository root with the frozen CLI. The extractor checks both archive digests and compares the CSV and JSON mapping identities.

```sh
tool=migration/ocsf-1.10.0/historical-review
"$ecspect" inspect correspondences/reviews/ocsf_1_10_0/historical.ncl > "$work/decisions.json"
python3 "$tool/extract_review.py" "$candidate_audit" 1.10.0 "$work/subsets" \
    --decisions "$work/decisions.json" --control-archive "$control_audit"
```

The `1.10.0.csv` subset includes the exact original header, quoting and record bytes. The paired JSON contains every original property of those rows, including source resolution, historical target pointers and diagnostics. The `control-1.9.0.json` map records the previous source descriptor resolution and structural status for the same 66 identities. The `verified-native-rows.json` map records existing candidate native replacements, checked against both original audit files and keyed by their frozen mapping row ID. The finding descriptor inventory compares all 16 class-owned descriptors with their previous release, using SHA-256 of sorted compact UTF-8 JSON. Native paths and runtime examples establish the particular projections described in the review.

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
