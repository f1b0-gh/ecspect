# ECSpect

**Does this data source deliver the fields and relationships my detection needs?** ECSpect helps detection engineers answer that question. A schema can define a field that a producer never sends. ECSpect records what a source can supply, validates actual events against a named dataset contract, and shows which mappings and observable extractions have evidence.

[Architecture](ARCHITECTURE.md)

[Browse the catalogue](https://f1b0-gh.github.io/ecspect/) · [Download the correspondence CSVs](https://github.com/f1b0-gh/ecspect/releases/tag/crosswalk-e4c4576e) · [Read the project specification](knowledge/spec.okf.md)

The GitHub release [crosswalk-e4c4576e](https://github.com/f1b0-gh/ecspect/releases/tag/crosswalk-e4c4576e) distributes **correspondence data** generated at [e4c4576e](https://github.com/f1b0-gh/ecspect/tree/e4c4576e52ce6e043906ded328a30153d7dadf76). Its [CSV manifest](https://github.com/f1b0-gh/ecspect/releases/download/crosswalk-e4c4576e/csv-manifest.json) has SHA-256 `ea055a239d045464e940d611ae91ca21b875e7c10f17471455dc79623f7ae782` and lists the byte counts and digests for the CSVs. Build the ECSpect CLI and SDK from the source checkout as described below. The workspace version in Cargo.toml identifies that source.

## How ECSpect works

1. **Describe the source.** Versioned Nickel definitions describe datasets, event selections, fields, constraints and relationships. The catalogue binds each selection to its release and records where extensions come from. [Catalogue manifest](catalogue/manifest.ncl)
2. **Prepare a validation or conversion plan.** The Rust SDK resolves a named selection and checks its field types and ECS compatibility. For an OCSF conversion, it also resolves the source release, the owning class or object, and the declared conversion conditions. [SDK](crates/ecspect-sdk-core/src/lib.rs) · [Native correspondences](correspondences/native/manifest.ncl)
3. **Validate events and extract observables.** The same prepared plan can validate many events. An observable recipe records the value, role and occurrence. For example, an IP and port drawn from different array entries must stay separate. Refusals and missing data remain visible to the caller. [Validation](crates/ecspect-core/src/validation.rs) · [Observable recipes](catalogue/observables/)
4. **Inspect the evidence.** The static catalogue and CSV exports are derived from the native records. A field correspondence identifies the source path, target, owning declaration, structural status, conditions and diagnostics. Conversion fixtures show the values a particular rule produces and the inputs it refuses. [Worked conversion](knowledge/fresh-root-conversion.md)

The shared Nickel modules under `correspondences/_experiment_fragments/` hold field context and observable component definitions. The field and observable catalogues import them directly. The SDK includes their paths and contents in the catalogue fingerprint used to verify an installed package. [Field correspondences](correspondences/fields.ncl) · [Observable correspondences](correspondences/observables.ncl) · [Fingerprint calculation](crates/ecspect-core/src/snapshot.rs)

## How ECS, OCSF and ECSpect fit together

| Project | Question it answers | Example |
| --- | --- | --- |
| Elastic Common Schema (ECS) | Which field name and datatype should this event use in ECS? | Record a source IP in `source.ip`. |
| Open Cybersecurity Schema Framework (OCSF) | How does this event class describe its attributes, objects, activities and enum values? | In Authentication, `severity_id = 4` means High. |
| ECSpect | What did this producer supply, how does it map under these releases, and what can a consumer rely on? | Inspect the owner and conditions of a mapping, then validate the selected event and extract an observable with its source path. |

ECSpect pins its ECS and OCSF references. Its registry preserves the difference between a verified field path, a tested conversion, and a source field retained without a justified target. For a lookup about an OCSF class, its owner-specific enum or its requirement, use the official Schema Browser. For mapping evidence, start with the ECSpect catalogue or field CSV. [ECS reference](https://www.elastic.co/docs/reference/ecs) · [OCSF Schema Browser](https://schema.ocsf.io/) · [ECSpect scope](knowledge/ocsf-scope.okf.md)

## Download data

The release contains separate field, group and class CSVs for OCSF 1.9.0 and 1.10.0. Choose the field file to look up a source or target path. Its 22 columns include provenance, delivery scope, structural checks and semantic status. The release includes plain CSV, gzip copies and a manifest with row counts and SHA-256 digests.

- [1.10.0 field CSV](https://github.com/f1b0-gh/ecspect/releases/download/crosswalk-e4c4576e/1.10.0-field-correspondences.csv) · [gzip](https://github.com/f1b0-gh/ecspect/releases/download/crosswalk-e4c4576e/1.10.0-field-correspondences.csv.gz)
- [1.9.0 field CSV](https://github.com/f1b0-gh/ecspect/releases/download/crosswalk-e4c4576e/1.9.0-field-correspondences.csv) · [gzip](https://github.com/f1b0-gh/ecspect/releases/download/crosswalk-e4c4576e/1.9.0-field-correspondences.csv.gz)
- [All exports and checksums](https://github.com/f1b0-gh/ecspect/releases/tag/crosswalk-e4c4576e)

Maintainers can regenerate these files from two qualified audits and verify every public download. [CSV publishing procedure](site/PUBLISHING.md#publish-the-correspondence-downloads)

## Run locally

Use the Rust version in [rust-toolchain.toml](rust-toolchain.toml). From the repository root, build the locked workspace and look up a field in the pinned ECS reference.

```sh
cargo build --locked --workspace --all-features
./target/debug/ecspect ecs-field-doc . source.ip
```

The [site guide](site/README.md) explains how to build a versioned catalogue from a native audit with Node.js 26. The [OCSF upgrade procedure](UPGRADING.md) covers release diffs, deprecations, custom schemas and rollback. The [worked 1.9.0 to 1.10.0 upgrade](upgradeplan.md) links the actual mapping decisions, deprecations, consumer checks and rollback result.

## License

The ECSpect Rust workspace declares Apache-2.0. The upstream reference notices identify Elasticsearch, OCSF and the Symantec ICD Schema. [Upstream notices](NOTICE). [Apache License 2.0](LICENSE) · [ECS source license](https://github.com/elastic/ecs/blob/v9.5.0/LICENSE.txt) · [OCSF source license](https://github.com/ocsf/ocsf-schema/blob/1.10/LICENSE)

[Rust crate reference](docs/rust-crates.md)
