# A group reported for a Proxy User belongs to that exact User occurrence.
let owner_layout = import "reported-proxy-owner-layout.ncl" in
let shared = import "../catalogue/finding-body/groups.ncl" in
let values = (import "reported-device-group-records.ncl").memberships in
let user_pool = "event.ecspect.user_source_observation" in
let user_role = "reported_proxy_owner" in
let group_role = "reported_proxy_owner_member_group" in
let list = "member_group_refs" in
let back = "ecspect.context.proxy_user_ref" in
let rule_name = "reported_proxy_owner_member_groups" in
let user_route = {root = user_pool, variant = user_role} in
let group_route = {root = "group", variant = group_role} in
let replace = fun key value record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = value} in
let get = fun name definition fallback =>
  if std.record.has_field name definition then std.record.get name definition else fallback in
let extend_allowed = fun type_rule =>
  if std.record.has_field "allowed_values" type_rule
  then replace "allowed_values" (type_rule.allowed_values @ [group_role]) type_rule
  else type_rule in
let extend_refs = fun member branch =>
  replace "fields" (get "fields" branch {} & member) branch in
let forbid_back = fun branch =>
  replace "forbidden" (get "forbidden" branch [] @ [back]) branch in
let tagged_group = shared.fields.group.variant.cases.finding_assignee_member_group in
let back_field = {cardinality = "scalar"} in
let group_case = extend_refs {"%{back}" = back_field & {required = true}} tagged_group in
{
  projection = (std.record.remove "scope" values) & {
    binding = rule_name,
    scope = ["ecspect.context.role", group_role],
    inline_reference = {
      source = "%{user_pool}.%{list}",
      target_backlink = back,
      replay_original_list = true,
    },
  },
  group_authority = fun original => replace "fields"
    ((std.array.map (fun entry => if entry.path == "group.ecspect.context.role"
      then extend_allowed entry else entry) original.fields)
      @ [{path = "group.%{back}", type = "keyword",
        description = "Reference to the exact reported Proxy User that owns this group occurrence."}]) original,
  user_authority = owner_layout.authority,
  schema = fun original =>
    let base = owner_layout.schema original in
    let users = std.record.get user_pool base.fields in
    let refs = {"%{list}" = {cardinality = "array"}} in
    let cases = replace user_role (extend_refs refs (std.record.get user_role users.variant.cases))
      users.variant.cases in
    let user_observations = replace "variant" (replace "cases" cases users.variant) users in
    let groups = base.fields.group in
    let group_fields = replace "ecspect.context.role"
      (extend_allowed groups.fields."ecspect.context.role") groups.fields in
    let group_fields = if std.record.has_field "domain" group_fields then group_fields
      else group_fields & {domain = shared.fields.group.fields.domain} in
    let variant = groups.variant in
    let group_cases = std.record.map (fun _ branch => forbid_back branch) variant.cases in
    let variant = replace "cases" (group_cases & {"%{group_role}" = group_case}) variant in
    let variant = if std.record.has_field "untagged" variant
      then replace "untagged" (forbid_back variant.untagged) variant else variant in
    let group_observations = replace "variant" variant
      (replace "fields" (group_fields & {"%{back}" = back_field}) groups) in
    let schema = replace "fields"
      (replace user_pool user_observations (replace "group" group_observations base.fields)) base in
    replace "record_references" (schema.record_references & {
      "%{rule_name}" = {
        source = user_route & {descend = [{field = list}]},
        target = group_route,
        within = {kind = "target_reference", field = back},
      },
      reported_proxy_member_group_user = {
        source = group_route & {descend = [{field = back}]},
        target = user_route,
      },
    }) schema,
}
