# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let actors_component = import "actors.ncl" in
let endpoints_component = import "endpoints.ncl" in
let files_component = import "files.ncl" in
let urls_component = import "urls.ncl" in
{
  "name" = "network_file_source_context",
  "classes" = ["network"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "network",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    actors = actors_component.fields,
    endpoints = endpoints_component.fields,
    files = files_component.fields,
    urls = urls_component.fields,
  },
  record_references = c.fields {
    actors = actors_component.record_references,
    endpoints = endpoints_component.record_references,
    files = files_component.record_references,
  },
}}
