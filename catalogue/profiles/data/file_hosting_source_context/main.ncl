# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let access_checks_component = import "access-checks.ncl" in
let actors_component = import "actors.ncl" in
let endpoints_component = import "endpoints.ncl" in
let files_component = import "files.ncl" in
let urls_component = import "urls.ncl" in
{
  "name" = "file_hosting_source_context",
  "classes" = ["data_access", "data_transfer", "content"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "data",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    ja4 = {"event.ecspect.ja4_fingerprints" = import "../../../library/ja4-fingerprints.ncl"},
    access_checks = access_checks_component.fields,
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
  record_json_text = access_checks_component.record_json_text,
}}
