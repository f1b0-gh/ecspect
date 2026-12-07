# Guarded fresh-root conversion

The Rust SDK can preserve a reported source object as a new native pool record.
It uses the existing `FreshLinkedRecordPlan` and registered `fresh_records`
declarations. See the [independent group example](../fixtures/conversion/assignee-group/fixture.json)
for the declaration, original context and complete expected candidate.

Besides typed member projections and linked children, a root can declare:

| Member | Meaning |
| --- | --- |
| `identity` | Existing separate-value or tagged-tuple identity codec, shared with linked records. |
| `scope` | A native role selector, such as `ecspect.context.role = assignee_group`. |
| `presence_constants` | Native discriminators emitted only when the corresponding source member is present. |
| `root_reference` | A named native object-reference binding and its singleton field, pointing to the newly appended root. |

These members are optional. Preparation checks source presence alternatives,
native types, role/layout branches, target collisions and binding ownership.
A root reference requires a singleton source object and an admitted scalar
native field. Implicit intermediate objects in a dotted catalogue path do not
require invented object declarations. This does not enable arbitrary flat-key
interpretation of input JSON.

Conversion requires hashes of the original source bytes and original context
bytes through `FreshRecordPreconditions`. The constructor preserves unrelated
records and always creates a distinct root; equal values or identifiers are not
merged. When the source is present, an existing reference in either the original
context or the staged document is a conflict, including an equal value or null.
When the source is absent, the existing context is preserved.

A scalar pool may be wrapped into an array when the native schema permits it.
The report identifies the original object's relocation; existing references are
not rewritten. Invalidated native relationships cause an atomic refusal. The
reference to the new root, final native validation and output-size checks belong
to the same transaction. The exact generated reference must be active in every
declaring native component and resolve to the constructed root. Ordinary native
validity alone is insufficient for an inactive conditional binding. No partially
valid candidate is returned on refusal.

Identity conversion preserves exact signed integers. Numeric identity requires
a producer UID. For the group tuple, producer, alternate and numeric slots retain
their declared order and layout tag; alternate-only identity also requires the
native name constraint. Privileges preserve source order, duplicates and empty
arrays, with an explicit presence discriminator.

The report retains unconverted source members by occurrence path. A successful
projection does not establish complete source conversion, event-level semantic
equivalence, authenticated provenance or publication idempotency. Repeating the
same original inputs is deterministic; publishing a candidate twice is a separate
consumer responsibility.

Unknown/other activities can retain an explicit assignee through
`records/unclassified`, using the existing finding reference and group role.
This does not infer an event class, activity or outcome. The
[qualification status](https://github.com/f1b0-gh/ecspect/blob/ea3f4cc4acb93616be027683831f0cb27cfbf06a/migration/ocsf-1.10.0/mapping-verification.json) distinguishes tested
local behavior, registered-family qualification and cumulative audit credit.
