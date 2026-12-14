# Explicit source selection; validate the containing event schema and links.
# Select only when the initiating policy genuinely has the native generating-policy role.
# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let scan_subject_component = import "scan-subject.ncl" in
let primary_subject_component = import "primary-subject.ncl" in
let source_analytics_component = import "source-analytics.ncl" in
{
  "name" = "policy_initiated_scan_context",
  "classes" = ["scan"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "findings",
  },
} & {schema = {
  format_version = 1,
  variant = scan_subject_component.variant,
  fields = c.fields {
    scan_subject = scan_subject_component.fields,
    primary_subject = primary_subject_component.fields,
    source_analytics = source_analytics_component.fields,
  },
  one_of = scan_subject_component.one_of,
  dependent_values = scan_subject_component.dependent_values,
}}
