let actor = "event.ecspect.actor_observation" in
let device_path = "%{actor}.reported_idp.auth_factors.device" in
let owner = "%{device_path}.agent_list.policies" in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = val}
in
let text_leaves = ["desc", "name", "type", "uid", "version"] in
let scalar = {cardinality = "scalar"} in
let policy_shape = fun group_shape => {
  cardinality = "array",
  any_of = [["name"], ["type"], ["uid"]],
  fields = std.record.from_array (std.array.map (fun leaf => {
    field = leaf, value = scalar,
  }) (text_leaves @ ["is_applied", "uid_numeric", "data_json"]))
    & {group = group_shape},
} in
let policy_json = {
  mode = "value_exact",
  source = {
    root = actor,
    descend = std.array.map (fun leaf => {field = leaf}) [
      "reported_idp", "auth_factors", "device", "agent_list", "policies", "data_json",
    ],
  },
} in
let member = fun leaf => {source = leaf, target = leaf} in
let group_rules = fun rules =>
  std.array.map (fun rule =>
    rule
      |> set "source" (std.string.replace "device.pool." "group." rule.source)
      |> set "target" (std.string.replace "device.pool." "group." rule.target)
  ) (std.array.filter (fun rule => std.string.is_match "^device[.]pool[.]" rule.source) rules)
in
let policies = fun parent => {
  source_collection = "policies", source_record = "policy", target_collection = "policies",
  fields = std.array.map member text_leaves @ [{
    source = "data", target = "data_json",
    source_encoding = {kind = "json_value", max_bytes = 65536},
  }] @ group_rules parent.fields,
  booleans = [member "is_applied"],
  integers = [member "uid_numeric"] @ group_rules parent.integers,
} in
let metadata = fun kind leaves => std.array.map (fun leaf => {
  path = "%{owner}.%{leaf}", type = kind,
}) leaves in
{
  extend_native = fun previous =>
    let base = previous.schema in
    let observation = base.fields."%{actor}" in
    let provider = observation.fields.reported_idp in
    let factors = provider.fields.auth_factors in
    let device = factors.fields.device in
    let agents = device.fields.agent_list in
    let next_agents = set "fields" (agents.fields & {policies = policy_shape device.fields.pool}) agents in
    let updated = set "fields" (set "agent_list" next_agents device.fields) device in
    let entries = set "fields" (set "device" updated factors.fields) factors in
    let details = set "fields" (set "auth_factors" entries provider.fields) provider in
    let next = set "fields" (set "reported_idp" details observation.fields) observation in
    set "schema" (base
      |> set "fields" (set actor next base.fields)
      |> set "record_json_text" (base.record_json_text & {actor_idp_factor_device_policy_data = policy_json})
    ) previous,
  extend_projection = fun previous =>
    let group = previous.fresh_records in
    let records = group.records in
    let updated = std.array.map (fun child => if child.source_collection == "idp.auth_factors" then
      set "children" (std.array.map (fun entry => if entry.source_collection == "device.agent_list"
        then entry & {children = [policies child]} else entry) child.children) child
      else child) records.inline_children in
    set "fresh_records" (set "records" (set "inline_children" updated records) group) previous,
  extend_object = fun previous =>
    let pool_fields = std.array.filter (fun field =>
      std.string.is_match "^event[.]ecspect[.]actor_observation[.]reported_idp[.]auth_factors[.]device[.]pool[.]" field.path
    ) previous.fields in
    set "fields" (previous.fields
      @ metadata "keyword" (text_leaves @ ["data_json"])
      @ metadata "boolean" ["is_applied"] @ metadata "long" ["uid_numeric"]
      @ std.array.map (fun field =>
        set "path" (std.string.replace "%{device_path}.pool." "%{owner}.group." field.path) field
      ) pool_fields) previous,
}
