---
okf_version: "0.2"
id: ecspect-next/invariants
title: Native Nickel catalogue invariants
status: draft
---

<a id="invariants-du-sdk-natif"></a>

# Native SDK invariants

Compatibility checks, event validation plans and dataset contracts enforce the embedded ECS vocabulary and Nickel policy. Static catalogue admission, event validation and destination publication require different evidence. [Recorded mapping qualification](https://github.com/f1b0-gh/ecspect/blob/ea3f4cc4acb93616be027683831f0cb27cfbf06a/migration/ocsf-1.10.0/mapping-verification.json)

<a id="traçabilité-des-exigences"></a>

## Requirements and tests

| ID | Contract and limits | Implementation and tests |
| --- | --- | --- |
| I1 | An extension uses an authorized namespace and nonempty path segments. An unlisted namespace requires explicit authorization. | [Compatibility](../crates/ecspect-core/src/compatibility.rs), [acceptance and refusal cases](../crates/ecspect-core/tests/compatibility.rs) |
| I2 | Check ECS types, native reuse and prohibited copies within policy scope. A lexical check cannot rule out every semantic duplicate. | [Compatibility](../crates/ecspect-core/src/compatibility.rs), [custom bindings](../crates/ecspect-core/src/compatibility/custom.rs), [native roles](../crates/ecspect-core/tests/native_roles.rs), [binding cases](../crates/ecspect-core/tests/custom_bindings.rs) |
| I3 | Preserve source facts and place them in applicable ECS fields. Exact reads and qualified conversions cannot establish absent facts or correctness of every normalization. | [Raw document](../crates/ecspect-core/src/raw_document.rs), [numbers and keys](../crates/ecspect-core/tests/raw_document.rs), [family-specific conversion checks](../crates/ecspect-core/tests/conversion.rs) |
| I4 | An event's class, activity and ECS categories must be consistent. Other fields cannot supply an inferred classification. | [Compatibility](../crates/ecspect-core/src/compatibility.rs), [native events](../crates/ecspect-core/tests/native_events.rs), [uncategorized events](../crates/ecspect-core/tests/uncategorized_events.rs) |
| I5 | Roles, entities and ancestors are explicit. Specialized metadata retains its owner. | [Ownership](../crates/ecspect-core/src/compatibility/ownership.rs), [bindings](../crates/ecspect-core/src/compatibility/custom.rs), [location](../crates/ecspect-core/tests/custom_location.rs), [Discovery associations](../crates/ecspect-core/tests/custom_discovery.rs) |
| I6 | A declared graph identity selects an authorized native ID. Its type and selection alone cannot establish identifier stability at the producer. | [Object checks](../crates/ecspect-core/src/compatibility.rs), [positive and negative cases](../crates/ecspect-core/tests/compatibility.rs) |
| I7 | A substring-searchable extension uses the designated type. ECS fields retain their original types. Actual indexing requires destination qualification. | [Field checks](../crates/ecspect-core/src/compatibility.rs), [compatibility tests](../crates/ecspect-core/tests/compatibility.rs) |
| D1 | A class declares a domain admitted by the compiled policy. | [Event checks](../crates/ecspect-core/src/compatibility.rs), [compatibility tests](../crates/ecspect-core/tests/compatibility.rs) |
| C3 | Dataset identities and selections are explicit, without wildcards. Contract lookups match exactly. | [Admission](../crates/ecspect-core/src/dataset.rs), [contract index](../crates/ecspect-core/src/dataset/contracts.rs), [refusals](../crates/ecspect-sdk-core/tests/dataset.rs), [lookups and provenance](../crates/ecspect-sdk-core/tests/dataset/batch.rs) |

Historical references to I1–I9 do not define I8 or I9. The inspected historical invariants, core tests and native diagnostics supplied no definitions. Neither ID counts as a validated control. Assess predecessor parity against the defined rules and tests.

<a id="i2--réutilisation-native-dun-champ-ecs"></a>

## Native ECS field reuse

An object declaration must name a real pinned ECS field and an explicitly allowed entity/role pair. Policy is compiled independently of caller-supplied catalogues. Direct projection into ECS and declaring the field on a reusable object are separate checks. For example, `matched_indicator/target` permits `threat.enrichments.indicator.reference`. Descendants and adjacent roles need their own permissions. The [owner test](../crates/ecspect-core/tests/matched_reference_owner.rs) covers the exact selection and rejections. An admitted binding alone cannot establish a full OSINT conversion.

<a id="i2i5--placement-dérivé-decs-autorisé"></a>

## Derived ECS placements

I2 and I5 allow two specific ECSpect extension branches to reuse pinned ECS types. WHOIS owns `entity.target.ecspect.whois.as.*`, derived from `threat.indicator.as.*`. Domain contact owns `entity.target.ecspect.domain_contact.geo.*`, derived from `threat.indicator.geo.*`. Both store metadata on the target role, without inventing a host or indicator identity.

Every leaf specifies its exact `ecs_reuse` source. The policy checks suffix, actual ECS field, type and vocabulary, with no implicit container or multifield. The object cannot add its own ECS fields, ancestor or graph identity. An invalid or missing origin cannot bypass the custom-field checks. Nickel composes the declarations from the reference. Rust validates the evaluated result. See `compatibility/reuse.rs` and the positive and negative `ecs_reuse` cases. Admission establishes neither event conversion nor OCSF semantics.

<a id="i4--catégorie-et-classification-événementielles"></a>

## Event categories

Ordinary classes declare their compatible ECS categories. If present, `event.category` must be an array of ECS values that intersects that list. When no ECS category fits, a class can declare `uncategorized_reason` with an absent or empty compatible category list. The reason must contain nonblank text, no control characters and at most 1,024 UTF-8 bytes. Catalogue admission rejects a reason combined with categories, a missing reason with an empty list, null, the wrong type or an out-of-bounds reason.

An admitted uncategorized event may omit the category or use an empty array. Supplied values must still be ECS categories in an array. A producer needs to qualify their relevance. Class, activity, domain and role checks still apply. The `uncategorized_events`, `native_events` and `flat_keys` cases exercise this rule. See `migration/event-category-exceptions.md` for the rationale and reproduction. A reason alone establishes no OCSF correspondence.

D1 excludes the native `aviation` domain, including uncategorized classes. The delivered catalogue omits these events and their extensions. The `aviation_scope` test checks the refusal and the eight retained domains. The full OCSF reference remains pinned.

<a id="t1--point-géographique-dextension"></a>

## Geographic extension points

T1 admits the `geo_point` leaf type for an extension. Constraint compilation uses the same geographic domain as ECS. Arbitrary strings cannot supply coordinates. Namespace, ECS type, owner and ancestor checks still apply. The `geographic_extension_type`, `geographic_extension_runtime` and `native_validation` tests cover the retained domains. Historical UAS/aviation tests remain outside the maintained suite.

<a id="compteurs-cumulatifs--placements-ecs-dérivés-exacts"></a>

## Cumulative traffic observations

The six `event.ecspect.cumulative_traffic_observation.{network,source,destination}.{bytes,packets}` leaves reuse the corresponding ECS `long` fields. The policy admits only these pairs with the `cumulative_traffic_observation` owner and target role. It rejects incompatible metadata, types and owners while retaining the existing WHOIS restrictions. Equal values still belong to separate observations. No total or time window is inferred. The `cumulative_traffic` tests cover exact values, ownership, refusal and ten classes. The `ecs_reuse` regression covers existing placements. Timespan recommendations remain explicit and a structural link alone does not establish semantic equivalence.

<a id="compteurs-proxy--observation-distincte-et-placements-ecs-exacts"></a>

## Proxy traffic observations

The six `event.ecspect.proxy_traffic_observation.{network,source,destination}.{bytes,packets}` leaves reuse corresponding ECS `long` types on the `proxy_traffic_observation` owner and target role. Incorrect or missing origin, type and owner are rejected.

Directions refer only to the reported proxy segment. They cannot establish a physical peer, IP, port, NAT or initiator. Current, cumulative and proxy observations remain separate even with identical values. The CSV retains partial conversions and timespan recommendations. It derives no sum, difference or window.

The `proxy_traffic` target covers 13 classes, 150 contexts, exact values, ownership, replay and atomic refusal. The `network_traffic`, `cumulative_traffic` and `ecs_reuse` targets remain applicable. Standalone web profiles require only traffic present in the source schema. Tunnel retains proxy facts without asserting a conversion for its other counters or a physical peer association.
