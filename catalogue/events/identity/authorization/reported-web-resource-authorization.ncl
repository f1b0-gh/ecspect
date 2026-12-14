# Admit explicit Web Resource Access owners without changing the Authorization activity.
let web = import "../../data/content/web-resource-body.ncl" in
let links = import "../../data/content/relationships/web-resource-selection.ncl" in
let set = fun key value record => (std.record.remove key record) & {"%{key}" = value} in
let target = "entity.target" in
let context = "event.ecspect.web_resources" in
let reported_layout = "reported" in
let carrier = {
  cardinality = "scalar",
  fields = {
    layout = {cardinality = "scalar", required = true, allowed_values = [reported_layout]},
    original_refs = {cardinality = "array", required = true},
  },
  variant = {
    field = "layout",
    required = true,
    cases = {"%{reported_layout}" = {}},
  },
} in
fun schema =>
  let entities = schema.fields."%{target}" in
  let variants = set "cases" (entities.variant.cases & {web_resource = web.case}) entities.variant in
  schema
  |> set "fields" ((set target (set "variant" variants entities) schema.fields) & {"%{context}" = carrier})
  |> set "record_references" (schema.record_references & web.record_references & {
    web_resources_reported_original = links.record_references.web_resources_reported_original,
  })
  |> set "record_json_text" (schema.record_json_text & web.record_json_text)
