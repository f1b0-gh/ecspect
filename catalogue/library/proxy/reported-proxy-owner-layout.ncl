# Attach the reported Proxy owner to the existing User occurrence forest.
let identity = import "reported-proxy-owner-identity.ncl" in
let pool = "event.ecspect.user_source_observation" in
let role = "reported_proxy_owner" in
let replace = fun key value record =>
  (std.record.remove key record) & {"%{key}" = value} in
{
  authority = identity.authority,
  schema = fun original =>
    let schema = identity.schema original in
    let field = std.record.get pool schema.fields in
    let context = field.fields.context in
    let context = if std.record.has_field "allowed_values" context then
      replace "allowed_values" (context.allowed_values @ [role]) context
      else context in
    let field = replace "fields" (replace "context" context field.fields) field in
    let tree = schema.record_trees.source_user_occurrences in
    let variant = tree.nodes.variant in
    let roles = if std.is_record variant then variant.cases else [variant] in
    let nodes = replace "variant" {cases = roles @ [role]} tree.nodes in
    let trees = replace "source_user_occurrences" (replace "nodes" nodes tree) schema.record_trees in
    replace "record_trees" trees (replace "fields" (replace pool field schema.fields) schema),
}
