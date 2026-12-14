let actor = "event.ecspect.actor_observation" in
let target = "%{actor}.reported_idp.auth_factors.device" in
let identity = ["ip", "uid", "name", "hostname", "instance_uid", "interface_uid", "interface_name"] in
let text = identity @ [
  "autoscale_uid", "boot_uid", "desc", "domain", "eid", "hypervisor", "iccid", "imei", "mac",
  "mac_vendor", "meid", "model", "os_machine_uuid", "region", "risk_level", "subnet", "subnet_uid",
  "type", "udid", "uid_alt", "vendor_name", "vlan_uid", "vpc_uid", "zone",
] in
let flags = ["is_backed_up", "is_compliant", "is_managed", "is_mobile_account_active",
             "is_personal", "is_shared", "is_supervised", "is_trusted"] in
let codes = {type_id = std.array.generate (fun i => i) 16 @ [99], risk_level_id = [0,1,2,3,4,99]} in
let integers = ["namespace_pid", "risk_score", "uid_numeric"] @ std.record.fields codes in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = val}
in
let member = fun leaf => {source = "device.%{leaf}", target = "device.%{leaf}"} in
let scalar = {cardinality = "scalar"} in
let entry = fun leaf => {
  field = leaf,
  value = scalar
    & (if leaf == "type_id" then {required = true} else {})
    & (if std.record.has_field leaf codes then {allowed_values = codes."%{leaf}"} else {}),
} in
let device_shape = scalar & {
  any_of = std.array.map (fun leaf => [leaf]) identity,
  fields = std.record.from_array (std.array.map entry (text @ flags @ integers))
    & {imei_list = {cardinality = "array"}},
} in
let extend = fun child =>
  child
    |> set "fields" (child.fields @ std.array.map member text @ [
      (member "imei_list") & {source_encoding = {kind = "text_array"}},
    ])
    |> set "booleans" (child.booleans @ std.array.map member flags)
    |> set "integers" (child.integers @ std.array.map (fun leaf => (member leaf) & (
      if std.record.has_field leaf codes then {enum_codes = codes."%{leaf}"}
      else if leaf == "uid_numeric" then {} else {integer_t = true}
    )) integers)
in
let metadata = fun kind names => std.array.map (fun leaf => {
  path = "%{target}.%{leaf}", type = kind,
}) names in
{
  extend_native = fun previous =>
    let schema = previous.schema in
    let observation = schema.fields."%{actor}" in
    let provider = observation.fields.reported_idp in
    let factors = provider.fields.auth_factors in
    let updated = set "fields" (factors.fields & {device = device_shape}) factors in
    let details = set "fields" (set "auth_factors" updated provider.fields) provider in
    let next = set "fields" (set "reported_idp" details observation.fields) observation in
    set "schema" (set "fields" (set actor next schema.fields) schema) previous,
  extend_projection = fun previous =>
    let group = previous.fresh_records in
    let records = group.records in
    let children = std.array.map (fun child =>
      if child.source_collection == "idp.auth_factors" then extend child else child
    ) records.inline_children in
    set "fresh_records" (set "records" (set "inline_children" children records) group) previous,
  extend_object = fun previous => set "fields" (
    previous.fields @ metadata "keyword" (text @ ["imei_list"]) @ metadata "boolean" flags
    @ metadata "long" integers
  ) previous,
}
