---
okf_version: "0.2"
id: ecspect/spec
title: Telemetry catalogue and normalization contracts
status: draft
sources:
  - {id: ecs, title: "Elastic Common Schema 9.5.0", note: "Reference pinned in this repository"}
  - {id: ocsf, title: "OCSF 1.9.0", note: "Pinned source for correspondences"}
---

<a id="finalité"></a>

# Purpose

ECSpect connects what a telemetry source can emit with the inputs a detection requires. For a given scope and time window, a consumer must be able to distinguish an absent source, a missing normalized field, insufficient information and demonstrated conformance. A catalogue declaration alone cannot establish what a producer actually emitted.

The specification defines requirements for invariant validation, conformance to source contracts and coverage signals per objective. Consumers choose how to weight those signals. Qualification records identify which parts have been demonstrated. [Mapping qualification](https://github.com/f1b0-gh/ecspect/blob/ea3f4cc4acb93616be027683831f0cb27cfbf06a/migration/ocsf-1.10.0/mapping-verification.json) · [Worked OCSF upgrade](../upgradeplan.md)

<a id="autorités"></a>

## Sources of authority

Review the executable rule, tests and documentation together when changing an invariant.

| Subject | Authority |
| --- | --- |
| Definitions, selections, bindings, policies and vocabularies | [Nickel catalogue](../catalogue/manifest.ncl) and its imports |
| ECS fields and allowed extensions | [Pinned ECS reference](../reference/ecs/9.5.0.ncl), [compiled policy](../crates/ecspect-core/reference/compatibility-policy.ncl) and [Rust compatibility checks](../crates/ecspect-core/src/compatibility.rs) |
| Dataset contracts and selection | [Native model and checks](../crates/ecspect-core/src/dataset.rs) |
| Event constraints and relationships | [Validation plans](../crates/ecspect-core/src/validation.rs) and their crate tests |
| OCSF references and correspondences | [Pinned OCSF reference](../reference/ocsf/1.9.0.ncl), [Nickel registry](../correspondences/) and [Rust audit](../crates/ecspect-core/src/crosswalk.rs) |
| Observables and associations | [Nickel declarations](../catalogue/observables/) and [Rust model](../crates/ecspect-core/src/observables.rs) |
| Invariants and dependencies | [Invariant contracts](invariants.okf.md), [dependency scope](dependencies.md), manifests and locks |

<a id="catalogue-et-conformité"></a>

## Catalogue and conformance

Nickel is the maintained catalogue. YAML and JSON Schema are optional, identified exports. JSON also carries events, protocol messages and receipts. The minimal production validator requires native definitions, constraints, bindings, observables and the references and policies for ECS validation. Full documentation corpora, OCSF correspondences, audits, sites and derived exports belong to the authoring and diagnostic tools. An OCSF conversion that uses correspondences requires explicit preparation and qualification.

A smaller profile needs its own identity, admitted contracts and equivalent validation outcomes on its declared scope. A dataset-specific profile must retain every transitive dependency. A successful example covers only its own inputs. Measure shipped catalogue size, binary size and build caches separately.

The Rust SDK prepares reusable plans and checks both ECS compatibility and events. An extension describes a concept absent from ECS and cannot redefine an existing field or authorize itself by editing the reference. For explicitly allowed reuse, the compiled policy checks the ECS source, type and owner. The derived field remains an ECSpect extension. A destination accepting a mapping does not establish application-level validity. [Derived ECS placements](invariants.okf.md#derived-ecs-placements)

Nested JSON is the canonical event form. Adapting flat or mixed keys requires explicit catalogue-guided compatibility and a refusal on ambiguity. Preserve raw data, exact numbers, opaque keys and array element identity. Custom packages retain provenance and version. Replacing a custom field with a native field needs a declared migration that reports conversions, refusals and losses. Deprecation alone does not authorize removal of referenced data or descriptors.

<a id="correspondances-et-qualité-de-normalisation"></a>

## Correspondence and normalization evidence

The retained scope excludes the OCSF Unmanned Systems category and its exclusive objects, the native aviation domain and five aviation attributes of the shared location object. Generic shared objects remain included. Record exclusions against the full reference. Inventory, structural links, semantic conversions and output conformance have separate scopes and denominators. A similar name, a resolved target or opaque storage cannot establish semantic equivalence. [Scope and historical measurements](ocsf-scope.okf.md)

A correspondence retains owner, role, occurrence, cardinality, units, value domains, conditions and transformations. Keep uncovered alternatives, ambiguity and losses visible. CSVs derive from native records and retain provenance. A field lookup must expose its definition, constraints, context, alternatives and original reference. Consumers need to distinguish extracted facts, justified target fields, recognized classifications and unresolved cases. An unknown class must preserve an explicitly reported action. An illustrative normalized event requires independent testing before it can support a conversion claim.

<a id="observables-publication-et-consommation"></a>

## Observables, publication and consumption

A simple observable is a searchable value in context. A composite binds values from the same occurrence. Extraction, storage and historical search must preserve ownership and array element identity, including composites beyond IP/port pairs. The shared model addresses Elastic, Parquet/Iceberg and Antalya. Each destination requires its own qualification. Analytical representations must retain the mappings, descriptors and evidence needed for replay and evolution without copying the entire catalogue onto every event.

Admission, confirmed publication and readback are distinct observations. On a partial write or lost acknowledgement, distinguish invalid input from transient failure and prevent an unrecorded duplicate append. Pipeline and detection consumers must preserve that distinction and the producer identity.

The Astrok catalogue presents fields, correspondences and observables from the same derived records as the SDK. Conditions, descriptions and evidence levels must remain visible. Search, detail views, correspondence records and downloads load independently. Loading the home page must not fetch and expand the full catalogue. Measure transfer bytes, uncompressed content, DOM size and browser memory separately from the validator archive size.

<a id="livraison"></a>

## Reproducibility

Build the SDK and site from explicit, versioned inputs independently of the predecessor repository or experimental trees. Final qualification covers consumers, destinations, CI, security advisories and delivery paths. Keep maintained inputs, manifests, locks and recipes. Remove only reproducible, inactive artifacts after checking retention requirements. Preserve the predecessor until a qualified cutover with rollback.
