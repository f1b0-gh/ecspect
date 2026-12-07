# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let actors_component = import "actors.ncl" in
let endpoints_component = import "endpoints.ncl" in
let source_action_component = import "source-action.ncl" in
{
  "name" = "api_source_context",
  "classes" = ["api_activity"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "cloud",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    actors = actors_component.fields,
    endpoints = endpoints_component.fields,
    source_action = source_action_component.fields,
  },
  record_references = c.fields {
    actors = actors_component.record_references,
    endpoints = endpoints_component.record_references,
  },
}}
