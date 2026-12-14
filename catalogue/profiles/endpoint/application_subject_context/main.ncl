# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let target_contexts_component = import "target-contexts.ncl" in
let related_data_component = import "related-data.ncl" in
let applications_component = import "applications.ncl" in
let services_component = import "services.ncl" in
let cloud_contexts_component = import "cloud-contexts.ncl" in
{
  "name" = "application_subject_context",
  "classes" = ["application"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "endpoint",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    target_contexts = target_contexts_component.fields,
    related_data = related_data_component.fields,
    applications = applications_component.fields,
    services = services_component.fields,
    cloud_contexts = cloud_contexts_component.fields,
  },
  record_graphs = c.fields {
    target_contexts = target_contexts_component.record_graphs,
    applications = applications_component.record_graphs,
  },
  record_json_text = c.fields {
    target_contexts = target_contexts_component.record_json_text,
    applications = applications_component.record_json_text,
  },
  record_references = c.fields {
    target_contexts = target_contexts_component.record_references,
    applications = applications_component.record_references,
  },
}}
