# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let policy_subject_selection_component = import "policy-subject-selection.ncl" in
let target_contexts_component = import "target-contexts.ncl" in
let related_data_component = import "related-data.ncl" in
let applications_component = import "applications.ncl" in
let services_component = import "services.ncl" in
let cloud_contexts_component = import "cloud-contexts.ncl" in
{
  "name" = "managed_policy_subject_context",
  "classes" = ["managed_entity"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "identity",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    policy_subject_selection = policy_subject_selection_component.fields,
    target_contexts = target_contexts_component.fields,
    related_data = related_data_component.fields,
    applications = applications_component.fields,
    services = services_component.fields,
    cloud_contexts = cloud_contexts_component.fields,
  },
  record_references = c.fields {
    policy_subject_selection = policy_subject_selection_component.record_references,
    target_contexts = target_contexts_component.record_references,
    applications = applications_component.record_references,
  },
  record_graphs = c.fields {
    target_contexts = target_contexts_component.record_graphs,
    applications = applications_component.record_graphs,
  },
  record_json_text = c.fields {
    target_contexts = target_contexts_component.record_json_text,
    applications = applications_component.record_json_text,
  },
}}
