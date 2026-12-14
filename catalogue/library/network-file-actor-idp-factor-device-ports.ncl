let actor = "event.ecspect.actor_observation" in
let owner = "%{actor}.reported_idp.auth_factors.device.network_interfaces.open_ports" in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = val}
in
let port_shape = {
  cardinality = "array",
  fields = {
    port = {cardinality = "scalar", required = true, minimum = 0, maximum = 65535},
    protocol_name = {cardinality = "scalar"},
    protocol_num = {cardinality = "scalar"},
    protocol_num_decimal = {cardinality = "scalar", lexical = "integer_decimal"},
  },
  not_together = [["protocol_num", "protocol_num_decimal"]],
} in
let ports = {
  source_collection = "open_ports", source_record = "port_info", target_collection = "open_ports",
  fields = [{source = "protocol_name", target = "protocol_name"}],
  integers = [
    {source = "port", target = "port", port_t = true},
    {source = "protocol_num", target = "protocol_num",
     decimal = {target = "protocol_num_decimal", max_bytes = 32766}},
  ],
} in
let field = fun leaf kind => {path = "%{owner}.%{leaf}", type = kind} in
{
  extend_native = fun previous =>
    let base = previous.schema in
    let observation = base.fields."%{actor}" in
    let provider = observation.fields.reported_idp in
    let factors = provider.fields.auth_factors in
    let device = factors.fields.device in
    let interfaces = device.fields.network_interfaces in
    let next_interfaces = set "fields" (interfaces.fields & {open_ports = port_shape}) interfaces in
    let updated = set "fields" (set "network_interfaces" next_interfaces device.fields) device in
    let entries = set "fields" (set "device" updated factors.fields) factors in
    let details = set "fields" (set "auth_factors" entries provider.fields) provider in
    let next = set "fields" (set "reported_idp" details observation.fields) observation in
    set "schema" (set "fields" (set actor next base.fields) base) previous,
  extend_projection = fun previous =>
    let group = previous.fresh_records in
    let records = group.records in
    let updated = std.array.map (fun child => if child.source_collection == "idp.auth_factors" then
      set "children" (std.array.map (fun entry => if entry.source_collection == "device.network_interfaces"
        then entry & {children = [ports]} else entry) child.children) child
      else child) records.inline_children in
    set "fresh_records" (set "records" (set "inline_children" updated records) group) previous,
  extend_object = fun previous => set "fields" (previous.fields @ [
    field "port" "long", field "protocol_name" "keyword", field "protocol_num" "long",
    field "protocol_num_decimal" "keyword",
  ]) previous,
}
