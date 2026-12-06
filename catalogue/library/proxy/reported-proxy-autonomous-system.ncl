# The reported AS belongs to this relay, regardless of the event's source AS.
let reuse = import "../ecs-reuse.ncl" in
let as_path = "ecspect.proxy_as" in
let field_path = "related.%{as_path}" in
let scalar = {cardinality = "scalar"} in
let body = scalar & {
  fields = {
    number = scalar,
    number_decimal = scalar & {lexical = "integer_decimal"},
    organization = scalar & {fields.name = scalar & {required = true}},
  },
  any_of = [["number"], ["number_decimal"], ["organization"]],
  not_together = [["number", "number_decimal"]],
} in
let replace = fun key value record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = value} in
let forbid = fun branch =>
  let paths = if std.record.has_field "forbidden" branch then branch.forbidden else [] in
  replace "forbidden" (paths @ [as_path]) branch in
{
  placements = {
    "%{field_path}.number" = {source = "threat.indicator.as.number", entity = "proxy_as", role = "target"},
    "%{field_path}.organization.name" = {
      source = "threat.indicator.as.organization.name", entity = "proxy_as", role = "target",
    },
  },
  authority = {
    name = "proxy_autonomous_system",
    instantiated_as = "proxy_as",
    roles = ["target"],
    state_graph = false,
    fields = [
      reuse "%{field_path}.number" "threat.indicator.as.number",
      reuse "%{field_path}.organization.name" "threat.indicator.as.organization.name",
      {path = "%{field_path}.number_decimal", type = "keyword",
        description = "Exact reported AS number outside the signed long representation."},
    ],
  },
  schema = fun original =>
    let related = original.fields.related in
    let variant = related.variant in
    let cases = std.record.map (fun role branch =>
      if role == "proxy_address" then branch else forbid branch) variant.cases in
    let tagged = replace "cases" cases variant in
    let scoped = if std.record.has_field "untagged" tagged
      then replace "untagged" (forbid tagged.untagged) tagged else tagged in
    let fields = related.fields & {"%{as_path}" = body} in
    let relay = replace "variant" scoped (replace "fields" fields related) in
    replace "fields" (replace "related" relay original.fields) original,
}
