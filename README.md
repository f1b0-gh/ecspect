# ECSpect — Nickel reconstruction

This repository contains the staged ECSpect replacement. Nickel is the
maintained catalogue source. The runtime and build use this repository and its
declared dependencies.

Verified so far: independent source loading and bindings, preservation of all
1,092 definitions, strict typed decoding of 1,087 supported declarations,
type checks across 3,418 ECS paths, source-bound structural OCSF audit, bounded
Elastic plans. The [core crate](crates/ecspect-core/src/lib.rs) exposes the typed model.
Native FieldSchema compilation and event-data validation are implemented in
`ecspect-core::validation`: all 244 complete field schemas in the qualified
corpus compile, including their six relation categories. This is not complete
semantic OCSF conversion or publication qualification;
destination adapters are assembled in the working tree, while their combined
qualification and active consumer cutover remain pending.
The SDK now exposes selected native validation plans
(event/activity/profiles, state, record), alongside bounded publication primitives.
Native dataset plans now resolve named selections and release pins, impose the
exact declared dataset and expose declaration expiry explicitly. Publication and
consumer integration remain incomplete; this is not API parity with the former SDK.

Executable partial projections now include ordinary OCSF status pairs: known
outcomes map to validated ECS values, while Unknown/Other codes and observed labels
remain explicit. The supplied target context is validated; the projection does not
invent missing classification or claim complete source-event conversion.
Finding and incident lifecycle statuses now have separate source vocabularies,
including required incident status IDs. Their shared native target preserves
workflow meaning independently of activity outcome; actual CSV correspondences
and independent expected results are qualified together.

## Explore the source

- The [project specification](knowledge/spec.okf.md) and [invariant index](knowledge/invariants.okf.md) describe the catalogue and its contracts.
- The [Nickel catalogue](catalogue/manifest.ncl) and [native correspondence registry](correspondences/native/manifest.ncl) are the entry points for definitions and mappings.
- The [Rust SDK](crates/ecspect-sdk-core/src/lib.rs) uses the [validation plans](crates/ecspect-core/src/validation.rs) and [crosswalk audit](crates/ecspect-core/src/crosswalk.rs).
- The [fresh-root conversion guide](knowledge/fresh-root-conversion.md) links a declaration to its input, expected output and fixture.
- The [dependency inventory](knowledge/dependencies.md) documents the Rust workspace dependencies.

## Upgrade OCSF

Follow the [upgrade procedure](UPGRADING.md) to compare releases, qualify custom schemas, switch consumers and rehearse rollback. The [1.10 migration plan](upgradeplan.md) records the current rehearsal and release gates.

## Build and verify

The repository pins Rust in [rust-toolchain.toml](rust-toolchain.toml). From the repository root, build all three crates and check their formatting with these commands.

```sh
cargo build --locked --workspace --all-features
cargo fmt -p ecspect-core -p ecspect-sdk-core -p ecspect-cli -- --check
```

The [qualification workflow](.github/workflows/rust.yml) lists the source-independence checks, native fixtures and workspace tests.

The pinned OCSF reference
retains the complete corpus. The delivery audit applies the
[scope policy](knowledge/ocsf-scope.okf.md), which excludes aviation and Unmanned
Systems. Each cumulative export establishes structural coverage for its exact
source snapshot. Conversion replays establish behavior for their tested cases.

The source index evaluates trusted local Nickel programs. It is not a sandbox.
Generated JSON reports and web OKF are derived outputs, not authoring inputs.

To build the catalogue website, generate a native site export from a matching source snapshot and audit. The [site README](site/README.md) gives the export requirements and build commands.
