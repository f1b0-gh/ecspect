let owner = "event.ecspect.actor_observation" in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = val}
in
let auth_protocols = std.array.generate (fun i => i) 13 @ [99] in
let models = {
  scim = {
    text = ["auth_protocol", "error_message", "name", "protocol_name", "state",
            "uid", "uid_alt", "url_string", "vendor_name", "version"],
    arrays = [],
    json = ["scim_group_schema", "scim_user_schema"],
    flags = ["is_group_provisioning_enabled", "is_user_provisioning_enabled"],
    integers = {auth_protocol_id = auth_protocols, state_id = [0,1,2,3,4,99], rate_limit = []},
    times = ["created_time", "last_run_time", "modified_time"],
  },
  sso = {
    text = ["auth_protocol", "login_endpoint", "logout_endpoint", "metadata_endpoint",
            "name", "protocol_name", "uid", "vendor_name"],
    arrays = ["scopes"],
    json = [],
    flags = [],
    integers = {auth_protocol_id = auth_protocols, duration_mins = [], idle_timeout = []},
    times = ["created_time", "modified_time"],
  },
} in
let names = ["scim", "sso"] in
let per_model = fun f => std.array.flatten (std.array.map (fun name => f name models."%{name}") names) in
let config_path = fun name => "reported_idp.%{name}" in
let fact = fun name leaf => {source = "idp.%{name}.%{leaf}", target = "%{config_path name}.%{leaf}"} in
let epochs = fun model => std.array.map (fun field => "%{field}_millis") model.times in
let datetimes = fun model => std.array.map (fun field => "%{field}_dt") model.times in
let scalar = {cardinality = "scalar"} in
let array = {cardinality = "array"} in
let entry = fun shape leaf => {field = leaf, value = shape} in
let native_object = fun model => scalar & {
  fields = std.record.from_array (
    std.array.map (entry scalar) (model.text @ model.json @ model.flags @ epochs model @ datetimes model)
    @ std.array.map (entry array) model.arrays
    @ std.array.map (fun leaf =>
        let vocabulary = model.integers."%{leaf}" in
        entry (scalar & (if std.array.length vocabulary > 0 then {allowed_values = vocabulary} else {})) leaf
      ) (std.record.fields model.integers)
  ),
} in
let configs = std.record.from_array (std.array.map (fun name => entry (native_object models."%{name}") name) names) in
let exact_json = std.record.from_array (per_model (fun name model =>
  std.array.map (fun leaf => entry {
    mode = "value_exact",
    source = {
      root = owner,
      descend = [{field = "reported_idp"}, {field = name}, {field = leaf}],
    },
  } "actor_idp_%{name}_%{leaf}") model.json
)) in
let fields = per_model (fun name model =>
  std.array.map (fact name) model.text
  @ std.array.map (fun leaf => (fact name leaf) & {source_encoding = {kind = "text_array"}}) model.arrays
  @ std.array.map (fun leaf => (fact name leaf) & {source_encoding = {kind = "json_value", max_bytes = 65536}}) model.json
) in
let integers = per_model (fun name model => std.array.map (fact name) (std.record.fields model.integers)) in
let flags = per_model (fun name model => std.array.map (fact name) model.flags) in
let times = per_model (fun name model => std.array.map (fun leaf => {
    source_field = "idp.%{name}.%{leaf}",
    source_datetime_field = "idp.%{name}.%{leaf}_dt",
    target_millis = "%{config_path name}.%{leaf}_millis",
    target_datetime = "%{config_path name}.%{leaf}_dt",
  }) model.times
) in
let metadata = fun name kind leaves => std.array.map (fun leaf => {
  path = "%{owner}.%{config_path name}.%{leaf}", type = kind,
}) leaves in
{
  extend_native = fun previous =>
    let schema = previous.schema in
    let observation = schema.fields."%{owner}" in
    let provider = observation.fields.reported_idp in
    let extended = set "fields" (provider.fields & configs) provider in
    let next = set "fields" (set "reported_idp" extended observation.fields) observation in
    set "schema" (schema
      |> set "fields" (set owner next schema.fields)
      |> set "record_json_text" (schema.record_json_text & exact_json)) previous,
  extend_projection = fun previous =>
    let group = previous.fresh_records in
    let declaration = group.records in
    let next = declaration
      |> set "fields" (declaration.fields @ fields)
      |> set "integers" (declaration.integers @ integers)
      |> set "booleans" (declaration.booleans @ flags)
      |> set "timestamps" times
      |> set "nested_objects" {"idp.scim" = "reported_idp.scim", "idp.sso" = "reported_idp.sso"} in
    set "fresh_records" (set "records" next group) previous,
  extend_object = fun previous => set "fields" (
    previous.fields @ per_model (fun name model =>
      metadata name "keyword" (model.text @ model.arrays @ model.json @ datetimes model)
      @ metadata name "long" (std.record.fields model.integers @ epochs model)
      @ metadata name "boolean" model.flags)
  ) previous,
}
