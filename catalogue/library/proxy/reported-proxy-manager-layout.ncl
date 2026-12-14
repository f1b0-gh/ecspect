# Keep the LDAP manager of a reported Proxy User in the same occurrence tree.
let pool = "event.ecspect.user_source_observation" in
let owner = "reported_proxy_owner" in
let manager = "proxy_related_manager" in
let edge = "proxy_manager_ref" in
let roles = {cases = [owner, manager]} in
let forward = {root = pool, variant = roles, descend = [{field = edge}]} in
let manager_slot = {root = pool, variant = manager} in
let replace = fun name value record =>
  (if std.record.has_field name record then std.record.remove name record else record)
  & {"%{name}" = value} in
let get = fun name record fallback =>
  if std.record.has_field name record then std.record.get name record else fallback in
let forbid = fun names case => replace "forbidden" (get "forbidden" case [] @ names) case in
let scalar = {cardinality = "scalar"} in
let allow_manager_edge = forbid ["directory_manager_ref", "related_manager_ref"] in
let attachment_rules = [
  ["reported_proxy_owner_member_groups", "reported_proxy_member_group_user"],
  ["reported_proxy_user_organization", "reported_proxy_user_organization_owner"],
  ["reported_proxy_user_organization_unit", "reported_proxy_user_organization_unit_owner"],
  ["reported_proxy_user_credential_uid", "reported_proxy_user_credential_uid_owner"],
  ["reported_proxy_user_programmatic_credential", "reported_proxy_user_programmatic_credential_owner"],
] in
let admit_manager = fun selector => replace "variant" roles selector in
{
  authority = fun original => replace "fields" (
    (std.array.map (fun field =>
      if field.path == "%{pool}.context" then
        replace "allowed_values" (field.allowed_values @ [manager]) field
      else field
    ) original.fields) @ [{
      path = "%{pool}.%{edge}",
      type = "keyword",
      description = "Reference to the LDAP manager reported for this exact Proxy User occurrence.",
    }]
  ) original,
  schema = fun original =>
    let users = std.record.get pool original.fields in
    let fields = users.fields & {"%{edge}" = scalar} in
    let context = fields.context in
    let fields = if std.record.has_field "allowed_values" context then
      replace "context" (replace "allowed_values" (context.allowed_values @ [manager]) context) fields
      else fields in
    let prior = users.variant in
    let cases = std.record.map (fun name case =>
      if name == owner then allow_manager_edge case else forbid [edge] case
    ) prior.cases in
    let cases = cases & {
      "%{manager}" = allow_manager_edge (std.record.get owner prior.cases),
    } in
    let variant = replace "cases" cases prior in
    let variant = if std.record.has_field "untagged" variant then
      replace "untagged" (forbid [edge] variant.untagged) variant else variant in
    let users = replace "fields" fields (replace "variant" variant users) in
    let tree = original.record_trees.source_user_occurrences in
    let node_variant = replace "cases" (tree.nodes.variant.cases @ [manager]) tree.nodes.variant in
    let nodes = replace "variant" node_variant tree.nodes in
    let tree = replace "nodes" nodes (replace "children" (tree.children & {"%{edge}" = {variant = manager}}) tree) in
    let refs = std.array.fold_left (fun refs pair =>
      let out = std.array.at 0 pair in
      let back = std.array.at 1 pair in
      let out_rule = std.record.get out refs in
      let back_rule = std.record.get back refs in
      replace out (replace "source" (admit_manager out_rule.source) out_rule)
        (replace back (replace "target" (admit_manager back_rule.target) back_rule) refs)
    ) original.record_references attachment_rules in
    let refs = refs & {
      reported_proxy_manager = {
        source = forward,
        target = manager_slot,
        within = {kind = "target_reference", field = "parent_ref"},
      },
      reported_proxy_manager_parent = {
        source = manager_slot & {descend = [{field = "parent_ref"}]},
        target = {root = pool, variant = roles},
        within = {kind = "target_reference", field = edge},
      },
    } in
    replace "record_references" refs
      (replace "record_trees" (replace "source_user_occurrences" tree original.record_trees)
        (replace "fields" (replace pool users original.fields) original)),
}
