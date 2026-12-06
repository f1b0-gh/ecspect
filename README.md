# ECSpect — Nickel reconstruction

This repository contains the staged ECSpect replacement. Nickel is the
maintained catalogue source. The runtime and build use this repository and its
declared dependencies.

Verified so far: independent source loading and bindings, preservation of all
1,092 definitions, strict typed decoding of 1,087 supported declarations,
type checks across 3,418 ECS paths, source-bound structural OCSF audit, bounded
Elastic plans. See the [typed model scope and memory boundary](migration/native-model.md).
Native FieldSchema compilation and event-data validation are implemented in
`ecspect-core::validation`: all 244 complete field schemas in the qualified
corpus compile, including their six relation categories. This is not complete
semantic OCSF conversion or publication qualification;
destination adapters are assembled in the working tree, while their combined
qualification and active consumer cutover remain pending. See the
[current delivery status](migration/current-delivery.md).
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

- [Remaining work and completion order](migration/remaining-work-plan.md)
- [Project purpose and required scope](knowledge/spec.okf.md)
- [Invariant responsibilities, code and tests](knowledge/invariants.okf.md)
- [Preparation measurements and qualification](migration/preparation-plan.md)
- [Native dataset/release plans](migration/dataset-validation-plan.md)
- [Integrated status projections and qualification](migration/status-main-integration-reproduction.md)
- [Integrated finding/incident lifecycle projections](migration/lifecycle-main-integration-reproduction.md)
- [Dataset roles and profile class references](migration/sdk-reference-validation.md)
- [Source contracts and shared dataset preparation](migration/source-contracts-validation.md)
- [Native package verification and dataset provenance](migration/package-validation.md)
- [Package qualification, resources and retained evidence](migration/package-qualification.md)
- [Read-only audit before custom field retirement](migration/custom-retirement-audit.md)
- [Selected native validation plans](migration/selected-validation-plan.md)
- [Previous consultation milestone closeout](migration/catalogue-consultation-closeout.md)
- [Plan and cutover gates](migration/plan.md)
- [Static ECS compatibility scope](migration/static-compatibility.md)
- [Native role reuse and ancestor-chain qualification](migration/native-roles.md)
- [Actual progress and rulings](migration/progress.md)
- [Consumer migration](migration/consumer-matrix.md)
- [Reproduction](migration/reproduce.md)
- [Dependency qualification](knowledge/dependencies.md)

The [current delivery status](migration/current-delivery.md) records the last
reconciled structural counts and remaining gaps. The pinned OCSF reference
retains the complete corpus. The delivery audit applies the
[scope policy](knowledge/ocsf-scope.okf.md), which excludes aviation and Unmanned
Systems. Each cumulative export establishes structural coverage for its exact
source snapshot. Conversion replays establish behavior for their tested cases.

The source index evaluates trusted local Nickel programs. It is not a sandbox.
Generated JSON reports and web OKF are derived outputs, not authoring inputs.

The current static preview is retained in `site/dist` (base `/ecspect/`); run
`python3 site/scripts/preview.py --directory site/dist --base /ecspect/ --port 8787`
from this repository, then open http://127.0.0.1:8787/ecspect/.
Build caches and Node dependencies were cleaned after qualification.

The retained site preview uses the earlier source snapshot; adding the independent
Nickel compatibility policy requires a fresh crosswalk/site export before cutover.
