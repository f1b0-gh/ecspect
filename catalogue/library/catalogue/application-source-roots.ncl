# Reserved source classes retain complete existing bodies and select original roots.
let common = import "reserved-activity-source.ncl" in
let source_files = import "discovery-source/file-source.ncl" in
let make_required = fun rule => rule & {required | force = true} in
let replace = fun body replacements => (std.record.remove "fields" body) & {fields =
  (std.array.fold_left (fun acc key => if std.record.has_field key acc then std.record.remove key acc else acc) body.fields (std.record.fields replacements)) & replacements
} in
let actor_endpoint = fun body => replace body {
  "ecspect.target.event.actor_observation_ref" = make_required body.fields."ecspect.target.event.actor_observation_ref",
  "ecspect.target.event.src_endpoint_ref" = make_required body.fields."ecspect.target.event.src_endpoint_ref",
} in
let web = fun body =>
  let context = body.fields."event.ecspect.web_resources" in
  replace body {"event.ecspect.web_resources" = (std.record.remove "fields" context) & {
    required = true,
    fields = (std.record.remove "layout" context.fields) & {layout = {cardinality = "scalar", required = true, allowed_values = ["reported"]}},
  }}
in {
  select = fun class_key donor =>
    let selected = common.select class_key donor in
    let body = replace selected {"event.action" = if std.record.has_field "required" selected.fields."event.action" then std.record.remove "required" selected.fields."event.action" else selected.fields."event.action"} in
    if class_key == "api_activity" then
      let observed = actor_endpoint body in
      replace observed {"ecspect.target.event.api_ref" = make_required observed.fields."ecspect.target.event.api_ref"}
    else if class_key == "datastore_activity" then
      let observed = actor_endpoint body in
      let context = observed.fields."ecspect.target.resource_context" in
      replace observed {"ecspect.target.resource_context.layout" = {cardinality = "scalar", required = true, allowed_values = ["scoped"]},
        "ecspect.target.resource_context" = (std.record.remove "fields" context) & {
        required = true,
        fields = context.fields,
        any_of = [["database_ref"], ["databucket_ref"], ["table_ref"]],
      }}
    else if class_key == "file_hosting" then
      let observed = source_files.select (actor_endpoint body) in
      replace observed {file = (std.record.remove "presence" observed.fields.file) & {
        required = true,
        presence = {untagged = true, cases = ["source_file"], max_occurrences = 1},
      }}
    else if class_key == "application_lifecycle" then
      let observed = replace body {"entity.target" = (std.record.remove "presence" body.fields."entity.target") & {
        presence = {cases = ["application"], max_occurrences = 1},
      }} in
      observed & {any_of = [["event.ecspect.lifecycle_app"], ["entity.target"]]}
    else if class_key == "web_resources_activity" then web body
    else if class_key == "web_resource_access_activity" then
      let observed = replace (web body) {"ecspect.target.http.request_native_ref" = {cardinality = "scalar", required = true}} in
      (std.record.remove "record_references" observed) & {record_references = observed.record_references & {
        web_source_primary_request = {
          source = {root = "ecspect.target.http.request_native_ref"},
          target = {root = "http", descend = [{field = "request"}]},
        },
      }}
    else body,
}
