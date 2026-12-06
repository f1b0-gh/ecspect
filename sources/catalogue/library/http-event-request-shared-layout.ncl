# Extend the event selections whose existing HTTP shape supports responses.
# Reuse only the request fields and bindings from the native HTTP event.
let donor = import "../events/network/http/http.ncl" in
let observation = "ecspect.target.http_request_observation" in
let header = "ecspect.target.http_request_source_header" in
let owner = "ecspect.target.http.request_observation_ref" in
let replace = fun key value record => (std.record.remove key record) & {"%{key}" = value} in
let source_observation = std.record.get observation donor.fields in
let context = replace "allowed_values" ["event"] source_observation.fields.context in
let observation_shape = replace "variant" {
  field = "context",
  cases.event.forbidden = ["parent_ref"],
} (replace "fields" (replace "context" context source_observation.fields) source_observation) in
let shared_references = std.record.filter
  (fun name _ => std.string.is_match "^source_http_request_" name)
  donor.record_references in
{
  extend_schema = fun schema =>
    let http_fields = schema.fields.http.fields & {
      request = donor.fields.http.fields.request,
      version = donor.fields.http.fields.version,
    } in
    let url_fields = schema.fields.url.fields & {
      "ecspect.http_request" = donor.fields.url.fields."ecspect.http_request",
      query = donor.fields.url.fields.query,
    } in
    let old_fields =
      replace "http" (replace "fields" http_fields schema.fields.http)
      (replace "url" (replace "fields" url_fields schema.fields.url) schema.fields) in
    let legacy_agent = std.record.filter (fun name _ => std.string.is_match "^user_agent[.]" name) old_fields in
    let agent_names = std.record.fields legacy_agent in
    let nested_agent = std.record.from_array (std.array.map (fun name => {
      field = std.string.substring 11 (std.string.length name) name,
      value = std.record.get name legacy_agent,
    }) agent_names) in
    let donor_agent = donor.fields.user_agent in
    let agent_fields = (std.record.filter (fun name _ => !std.record.has_field name nested_agent)
        donor_agent.fields) & nested_agent in
    let native_fields = std.array.fold_left (fun fields name => std.record.remove name fields)
      old_fields agent_names in
    let fields = native_fields & {
      "%{observation}" = observation_shape,
      "%{header}" = std.record.get header donor.fields,
      "%{owner}" = {cardinality = "scalar"},
      user_agent = replace "fields" agent_fields donor_agent,
    } in
    let prior_references = if std.record.has_field "record_references" schema then schema.record_references else {} in
    let references = prior_references & shared_references & {
      source_http_request_event = {
        source = {root = owner},
        target = {root = observation, variant = "event"},
      },
    } in
    let prior_trees = if std.record.has_field "record_trees" schema then schema.record_trees else {} in
    let trees = prior_trees & {
      source_http_request_occurrences = {
        nodes = {root = observation, variant = "event"},
        roots = [owner],
        children = {},
      },
    } in
    replace "record_trees" trees (replace "record_references" references (replace "fields" fields schema)),
}
