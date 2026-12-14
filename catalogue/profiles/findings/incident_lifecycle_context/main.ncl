# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let services_component = import "services.ncl" in
let finding_lifecycle_component = import "finding-lifecycle.ncl" in
let assignee_groups_component = import "assignee-groups.ncl" in
{
  "name" = "incident_lifecycle_context",
  "classes" = ["finding"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "findings",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    services = services_component.fields,
    finding_lifecycle = finding_lifecycle_component.fields,
    assignee_groups = assignee_groups_component.fields,
  },
  not_together = finding_lifecycle_component.not_together,
  one_of = finding_lifecycle_component.one_of,
  dependent_values = finding_lifecycle_component.dependent_values,
  record_references = assignee_groups_component.record_references,
}}
