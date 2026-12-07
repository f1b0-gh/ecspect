# Explicit selected source constraints; compose with the containing schema and its complete links.
# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let finding_subject_selection_component = import "finding-subject-selection.ncl" in
let finding_impact_component = import "finding-impact.ncl" in
let finding_lifecycle_component = import "finding-lifecycle.ncl" in
let primary_subject_component = import "primary-subject.ncl" in
let impact_lifecycle_exclusions_component = import "impact-lifecycle-exclusions.ncl" in
{
  "name" = "legacy_security_finding_context",
  "classes" = ["finding"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "findings",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    finding_subject_selection = finding_subject_selection_component.fields,
    finding_impact = finding_impact_component.fields,
    finding_lifecycle = finding_lifecycle_component.fields,
    primary_subject = primary_subject_component.fields,
  },
  variant = finding_subject_selection_component.variant,
  not_together = impact_lifecycle_exclusions_component.not_together,
  one_of = finding_lifecycle_component.one_of,
}}
