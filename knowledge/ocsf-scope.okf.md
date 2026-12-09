---
okf_version: "0.2"
id: ecspect/ocsf-scope
title: OCSF correspondence scope
status: accepted
---

<a id="décision-utilisateur"></a>

# Retained OCSF scope

The entire OCSF **Unmanned Systems** category is excluded from delivery. For the pinned OCSF 1.9.0 corpus this excludes two classes, `drone_flights_activity` (UID 8001) and `airborne_broadcast_activity` (UID 8002), and their exclusive objects, `aircraft`, `unmanned_aerial_system` and `unmanned_system_operating_area`.

Compute exclusive ownership by tracing transitive `object_type` references from every class, including cycles. Keep objects reachable from an included class and objects whose exclusive ownership cannot be demonstrated. Names alone cannot establish ownership. This scope decision supersedes the earlier requirement to include all categories.

<a id="domaine-natif-aviation"></a>

## Native aviation domain

The November 27, 2026 decision also excludes the entire native `aviation` domain. Compiled policy rejects the domain. Both active manifests omit its two event declarations and three extension objects, and the `unclassified` record omits the aviation composition. The unselected Nickel, historical checks and evidence are retained. Generic checks still cover geographic points, exact numbers and pinned inputs. No shared OCSF object is removed by this change.

<a id="champs-aviation-dans-un-objet-partagé"></a>

## Aviation fields in a shared object

The shared OCSF `location` object remains included. Five exact canonical attributes fall outside scope in every context, including WHOIS. These are `aerial_height`, `geodetic_altitude`, `geodetic_vertical_accuracy`, `horizontal_accuracy` and `pressure_altitude`. The pinned definitions describe aircraft, UAS or ADS-B measurements. Other objects with similar field names remain eligible. The location object's coordinates, descriptions, geohash, provider and other generic data remain in scope.

The derived CSV distinguishes these exclusions from excluded classes and exclusive objects. A raw conversion diagnostic may still report an unconverted field. That diagnostic does not change scope. Retain the complete source corpus.

<a id="conséquences"></a>

## Interpreting the counts

Separate the full inventory, exclusions, retained structural links and remaining gaps. To count a shared attribute as linked, at least one admissible row from an included class must support it. An exclusion earns no conversion credit.

The historical baseline contains 7,904 attributes. Excluding 136 class attributes, 55 attributes on exclusive objects and the five aviation fields leaves 7,708. Of these, 6,111 had structural links and 1,597 were gaps. The earlier view still has its own receipts. These are structural counts for the measured baseline.

<a id="preuves-et-intégration"></a>

## Scope evidence

`migration/ocsf_scope_view.py` retains all CSV columns and emits explicit exclusions. It checks the reference and object closure, filters class contexts and recomputes links from the original mapping IDs. Seven selection tests cover shared objects, cycles, excluded contexts and the five exact fields. The historical CSV remains reproducible. Historical inputs, commands, hashes and limits were recorded under `evidence/ocsf-scope/aviation-fields/`.

The following measurements belong to different qualification snapshots.

| Snapshot | Observation |
| --- | --- |
| Initial registry selection | The CLI evaluated 1,368 declarations. It deselected 31 by their exact `source.class`, leaving 1,337. The before/after manifests and exclusions were recorded in `evidence/ocsf-scope/registry-selection.json`. |
| ATT&CK/ticket adoption | Two additional historical groups, `airborne_broadcast_activity.attacks` and `drone_flights_activity.attacks`, stayed unregistered. Adding 37 retained groups produced 1,374 active declarations and 33 deselected historical groups. The maintained fixture retained 126 cases in 28 groups and excluded eight aviation cases. See `evidence/attack-ticket-integration/adoption.json`. |
| WHOIS OSINT | The registry reached 1,375 entries. Both native manifests together retained 1,178 definitions without aviation. See `evidence/ocsf-scope/registered-whois-selection.json`. |
| WHOIS class composition | The measured candidate had 1,464 entries, including 90 WHOIS declarations across 85 retained classes. The check covered route inheritance and constraints on 65 targets. See `evidence/whois-correspondence/class-composition-verification.json`. |

Use each receipt with its original manifest. A targeted selection or WHOIS check establishes only the behavior it exercised. Cross-registry conversions, native diagnostics, site filters and minimal-package results require their own evidence. The [worked 1.10.0 upgrade](../upgradeplan.md) links the released comparison and later results.
