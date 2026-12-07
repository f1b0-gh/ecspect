# Keep Agents, their Policies and each policy Group under the reporting relay.
let contract = {"agent"={"constraints"={"at_least_one"=["uid","name"]}},"policy"={"constraints"={"at_least_one"=["name","type","uid"]}},"group"={"constraints"={"at_least_one"=["name","uid"]}}} in
let observations_root = "ecspect.target.proxy_agents" in
let relay_reference = "ecspect.proxy.agents_ref" in
let scalar = {cardinality = "scalar"} in
let field = fun from to kind => {source = from, target = to, encoding = kind} in
let text = fun from to => field from to "text" in
let same_text = fun key => text key key in
let group = [
  text "uid" "id", text "uid_alt" "alternate_id", field "uid_numeric" "numeric_id" "long",
  same_text "name", same_text "domain", text "desc" "description", text "type" "type_label",
  field "privileges" "privileges" "text_array",
] in
let policy = [
  text "uid" "id", field "uid_numeric" "numeric_id" "long",
  same_text "name", text "type" "type_label", text "desc" "description", same_text "version",
  field "is_applied" "is_applied" "boolean", field "data" "data_json" "json",
  field "group" "group" "object",
] in
let type_codes = [0,1,2,3,4,5,6,7,8,9,99] in
let agent = [
  text "uid" "id", text "uid_alt" "alternate_id", same_text "name",
  same_text "vendor_name", same_text "version", text "type" "type_label",
  (field "type_id" "type_code" "enumeration") & {codes = type_codes},
  field "policies" "policies" "object_array",
] in
let rule = fun entry =>
  if entry.encoding == "text_array" then {cardinality = "array"}
  else if entry.encoding == "enumeration" then scalar & {allowed_values = entry.codes}
  else if entry.encoding == "json" then scalar & {max_length = 65536}
  else scalar in
let scalar_rules = fun entries => std.array.fold_left (fun fields entry =>
  if entry.encoding == "object" || entry.encoding == "object_array" then fields
  else fields & {"%{entry.target}" = rule entry}
) {} entries in
let anchors = fun entries constraints =>
  std.array.map (fun source => [(std.array.first (std.array.filter (fun entry => entry.source == source) entries)).target])
    constraints.at_least_one in
let group_shape = scalar & {
  fields = scalar_rules group,
  any_of = anchors group contract.group.constraints,
  dependent_any_of.numeric_id = [["id"]],
} in
let policy_shape = {
  cardinality = "array",
  fields = scalar_rules policy & {group = group_shape},
  any_of = anchors policy contract.policy.constraints,
  dependent_any_of.numeric_id = [["id"]],
} in
let agent_shape = {
  cardinality = "array",
  fields = scalar_rules agent & {policies = policy_shape},
  any_of = anchors agent contract.agent.constraints,
} in
let authority_fields = fun prefix entries =>
  std.array.map (fun entry => {
    path = "%{prefix}.%{entry.target}",
    type = if entry.encoding == "long" || entry.encoding == "enumeration" then "long"
      else if entry.encoding == "boolean" then "boolean"
      else if entry.encoding == "json" then "wildcard"
      else "keyword",
  } & (if entry.encoding == "json" then {substring_searchable = true} else {}))
  (std.array.filter (fun entry => entry.encoding != "object" && entry.encoding != "object_array") entries) in
let extension = fun key alias parents definitions => {
  name = key, instantiated_as = alias, within = parents, fields = definitions,
  roles = ["target"], state_graph = false,
} in
let replace = fun key value record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = value} in
let get = fun key object fallback =>
  if std.record.has_field key object then std.record.get key object else fallback in
let forbid = fun branch =>
  replace "forbidden" (get "forbidden" branch [] @ [relay_reference]) branch in
let related_route = {root = "related", variant = "proxy_address"} in
let agents_route = {root = observations_root} in
{
  projection = std.array.map (fun row => row & {
    require_one = (std.record.get row.object_type contract).constraints.at_least_one,
  }) [
    {object_type = "agent", fields = agent},
    {object_type = "policy", fields = policy},
    {object_type = "group", fields = group},
  ],
  nested_policy = {root = "related", only_children = true, children.agents = "related"},
  authority = {
    proxy_agents = extension "proxy_agents" "proxy_agents" []
      [{path = "%{observations_root}.proxy_ref", type = "keyword"}],
    proxy_agents_member = extension "proxy_agents_member" "agents" ["proxy_agents"]
      (authority_fields "%{observations_root}.agents" agent),
    proxy_agents_policy = extension "proxy_agents_policy" "policies" ["proxy_agents", "proxy_agents_member"]
      (authority_fields "%{observations_root}.agents.policies" policy),
    proxy_agents_policy_group = extension "proxy_agents_policy_group" "group"
      ["proxy_agents", "proxy_agents_member", "proxy_agents_policy"]
      (authority_fields "%{observations_root}.agents.policies.group" group),
  },
  relay_authority = fun original => replace "fields"
    (original.fields @ [{path = "related.%{relay_reference}", type = "keyword",
      description = "Reference to the complete agent list reported for this Proxy relay."}])
    original,
  schema = fun original =>
    let related = original.fields.related in
    let variant = related.variant in
    let cases = std.record.map (fun role branch =>
      if role == "proxy_address" then branch else forbid branch) variant.cases in
    let tagged = replace "cases" cases variant in
    let scoped = if std.record.has_field "untagged" tagged
      then replace "untagged" (forbid tagged.untagged) tagged else tagged in
    let related_fields = related.fields & {"%{relay_reference}" = scalar} in
    let related_owner = replace "variant" scoped (replace "fields" related_fields related) in
    replace "fields" (
      (replace "related" related_owner original.fields) & {
        "%{observations_root}" = {
          cardinality = "array",
          fields = {proxy_ref = scalar & {required = true}, agents = agent_shape & {required = true}},
        },
      }
    ) (replace "record_references" (get "record_references" original {} & {
      reported_proxy_agents = {
        source = related_route & {descend = [{field = relay_reference}]},
        target = agents_route,
        within = {kind = "target_reference", field = "proxy_ref"},
      },
      reported_proxy_agents_relay = {
        source = agents_route & {descend = [{field = "proxy_ref"}]},
        target = related_route,
        within = {kind = "target_reference", field = relay_reference},
      },
    }) original),
}
