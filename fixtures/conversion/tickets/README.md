# OCSF ticket conversion fixture

`source.json` is a fragment of an OCSF 1.9.0 `detection_finding` with activity 1. It carries all eight ticket attributes in the scalar `ticket` and array `tickets` forms. Three equal values represent three distinct occurrences. This fixture covers a fragment of an event.

`context.json` supplies the native classification, date, finding identity and exact sequence number above 2^53 independently of the source fragment. `expected.json` preserves this context and adds three `foreign_record` records with separate references and one shared URL without a role. Repeated and empty text, including `status_details`, survives unchanged. No ticket owner or action target is inferred.

The `ticket_targets` test checks native target admission and refusal of incompatible references, roles, cardinalities and enum values. Structural admission alone cannot establish that the converter preserves all occurrences or covers every finding class and activity. [Admission tests](../../../crates/ecspect-core/tests/ticket_targets.rs)

The pinned source is `objects.ticket` in the [OCSF 1.9.0 reference](../../../reference/ocsf/1.9.0.ncl). The historical extraction and receipt were retained under `evidence/ticket-target-admission/`. The mapping and its limits are described in `migration/ticket-whois-readiness.md`.
