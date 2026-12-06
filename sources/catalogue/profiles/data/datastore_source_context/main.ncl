# Explicit source selection; validate the containing datastore schema and all declared links.
# Scoped resource slots reuse the containing source disjunction; legacy subject selection remains unchanged.
# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let actors_component = import "actors.ncl" in
let endpoints_component = import "endpoints.ncl" in
let target_contexts_component = import "target-contexts.ncl" in
let related_data_component = import "related-data.ncl" in
let applications_component = import "applications.ncl" in
let services_component = import "services.ncl" in
let cloud_contexts_component = import "cloud-contexts.ncl" in
let urls_component = import "urls.ncl" in
let resource_selection_component = import "resource-selection.ncl" in
{
  "name" = "datastore_source_context",
  "classes" = ["datastore"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "data",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    actors = actors_component.fields,
    endpoints = endpoints_component.fields,
    target_contexts = target_contexts_component.fields,
    related_data = related_data_component.fields,
    applications = applications_component.fields,
    services = services_component.fields,
    cloud_contexts = cloud_contexts_component.fields,
    urls = urls_component.fields,
    resource_selection = resource_selection_component.fields,
  },
  record_references = c.fields {
    actors = actors_component.record_references,
    endpoints = endpoints_component.record_references,
    target_contexts = target_contexts_component.record_references,
    applications = applications_component.record_references,
    resource_selection = resource_selection_component.record_references,
  },
  record_graphs = c.fields {
    target_contexts = target_contexts_component.record_graphs,
    applications = applications_component.record_graphs,
  },
  record_json_text = c.fields {
    target_contexts = target_contexts_component.record_json_text,
    applications = applications_component.record_json_text,
  },
  variant = resource_selection_component.variant,
}}
