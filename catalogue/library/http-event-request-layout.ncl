# Admission candidate for selections that already contain the complete native request
# layout. The event and proxy requests have distinct owners in the shared pool.
let observations = "ecspect.target.http_request_observation" in
let reference = "ecspect.target.http.request_observation_ref" in
let prior_primary = [
  "ecspect.target.http.request_native_ref",
  "ecspect.target.http.request_url_ref",
  "event.ecspect.http_request_headers",
] in
let replace = fun key value record => (std.record.remove key record) & {"%{key}" = value} in
let extend_context = fun field =>
  replace "allowed_values" (field.allowed_values @ ["event"]) field in
let extend_observation = fun observation =>
  let fields = replace "context" (extend_context observation.fields.context) observation.fields in
  let variant = replace "cases"
    (observation.variant.cases & {event = {forbidden = ["parent_ref"]}}) observation.variant in
  replace "variant" variant (replace "fields" fields observation) in
{
  extend_observation_object = fun object => replace "fields"
    (std.array.map (fun field =>
      if field.path == "%{observations}.context" then extend_context field else field) object.fields) object,
  extend_metadata_object = fun object => replace "fields" (object.fields @ [{
    path = reference,
    type = "keyword",
    description = "Reference to the primary HTTP request observation reported by the event source.",
  }]) object,
  extend_schema = fun schema =>
    let existing = std.record.get observations schema.fields in
    let fields = replace observations (extend_observation existing) schema.fields
      & {"%{reference}" = {cardinality = "scalar"}} in
    let retained_exclusions = if std.record.has_field "not_together" schema then schema.not_together else [] in
    let exclusions = std.array.fold_left (fun result path =>
      if std.record.has_field path schema.fields then
        result @ [[reference, path]]
      else result) retained_exclusions prior_primary in
    let references = schema.record_references & {
      source_http_request_event = {
        source = {root = reference},
        target = {root = observations, variant = "event"},
      },
    } in
    let prior_tree = schema.record_trees.source_http_request_occurrences in
    let nodes = replace "variant" {cases = ["event", "proxy"]} prior_tree.nodes in
    let tree = replace "roots" (prior_tree.roots @ [reference])
      (replace "nodes" nodes prior_tree) in
    let trees = replace "source_http_request_occurrences" tree schema.record_trees in
    replace "record_trees" trees
      (replace "record_references" references
        (replace "not_together" exclusions (replace "fields" fields schema))),
}
