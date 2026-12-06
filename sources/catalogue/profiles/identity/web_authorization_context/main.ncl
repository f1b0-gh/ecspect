# Explicit semantic owners; complete nested branches and ordered rule bodies.
let c = import "../../../library/composition.ncl" in
let target_contexts_component = import "target-contexts.ncl" in
let http_request_component = import "http-request.ncl" in
let http_selection_component = import "http-selection.ncl" in
let http_responses_component = import "http-responses.ncl" in
let http_response_headers_component = import "http-response-headers.ncl" in
{
  "name" = "web_authorization_context",
  "classes" = ["authorization"],
  "requirements" = {
    "format_version" = 1,
    "domain" = "identity",
  },
} & {schema = {
  format_version = 1,
  fields = c.fields {
    target_contexts = target_contexts_component.fields,
    http_request = http_request_component.fields,
    http_selection = http_selection_component.fields,
    http_responses = http_responses_component.fields,
    http_response_headers = http_response_headers_component.fields,
  },
  variant = http_selection_component.variant,
  record_references = c.fields {
    http_selection = http_selection_component.record_references,
    http_responses = http_responses_component.record_references,
    http_response_headers = http_response_headers_component.record_references,
  },
  record_trees = c.fields {
    http_responses = http_responses_component.record_trees,
    http_response_headers = http_response_headers_component.record_trees,
  },
  not_together = http_selection_component.not_together,
}}
