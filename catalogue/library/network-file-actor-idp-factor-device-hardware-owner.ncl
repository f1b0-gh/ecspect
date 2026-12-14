let actor = "event.ecspect.actor_observation" in
let device_path = "%{actor}.reported_idp.auth_factors.device" in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = val}
in
let blank = {text | default = [], arrays | default = [], boolean | default = [], integers | default = [],
             longs | default = [], codes | default = {}, witnesses | default = []} in
let subjects = {
  hw_info = blank & {
    text = ["bios_date", "bios_manufacturer", "bios_ver", "chassis", "cpu_architecture",
            "cpu_type", "serial_number", "uuid", "vendor_name"],
    integers = ["cores", "cpu_bits", "cpu_cores", "cpu_count", "cpu_speed", "gpu_count", "ram_size"],
    codes.cpu_architecture_id = [0,1,2,3,99],
  },
  owner = blank & {
    text = ["credential_uid", "display_name", "domain", "email_addr", "forward_addr", "full_name",
            "name", "phone_number", "risk_level", "type", "uid", "uid_alt"],
    boolean = ["has_mfa"], integers = ["risk_score"], longs = ["uid_numeric"],
    codes = {type_id = [0,1,2,3,4,99], risk_level_id = [0,1,2,3,4,99]},
    witnesses = ["account", "name", "uid"],
  },
  "owner.account" = blank & {
    text = ["name", "type", "uid"], arrays = ["labels"], longs = ["uid_numeric"],
    boolean = ["is_disabled", "is_locked", "is_on_premises_sync_enabled"],
    codes.type_id = std.array.generate (fun i => i) 20 @ [99], witnesses = ["name", "uid"],
  },
} in
let scalar_fields = fun model =>
  model.text @ model.boolean @ model.integers @ model.longs @ std.record.fields model.codes in
let schema = fun model => {
  cardinality = "scalar",
  fields = std.record.from_array (std.array.map (fun leaf => {
    field = leaf,
    value = {cardinality = "scalar"}
      & (if std.record.has_field leaf model.codes then {allowed_values = model.codes."%{leaf}"} else {}),
  }) (scalar_fields model) @ std.array.map (fun leaf => {
    field = leaf, value = {cardinality = "array"},
  }) model.arrays),
} & (if std.array.length model.witnesses > 0 then {any_of = std.array.map (fun leaf => [leaf]) model.witnesses} else {}) in
let each = fun f => std.array.flatten (std.array.map (fun name => f name subjects."%{name}") (std.record.fields subjects)) in
let fact = fun role leaf => {source = "device.%{role}.%{leaf}", target = "device.%{role}.%{leaf}"} in
let text_rules = each (fun role model =>
  std.array.map (fact role) model.text @ std.array.map (fun leaf =>
    (fact role leaf) & {source_encoding = {kind = "text_array"}}
  ) model.arrays
) in
let boolean_rules = each (fun role model => std.array.map (fact role) model.boolean) in
let numeric_rules = each (fun role model =>
  std.array.map (fact role) model.longs
  @ std.array.map (fun leaf => (fact role leaf) & {integer_t = true}) model.integers
  @ std.array.map (fun leaf => (fact role leaf) & {enum_codes = model.codes."%{leaf}"}) (std.record.fields model.codes)
) in
let owner_org = fun rules =>
  std.array.map (fun rule =>
    rule
      |> set "source" (std.string.replace "device.org." "device.owner.org." rule.source)
      |> set "target" (std.string.replace "device.org." "device.owner.org." rule.target)
  ) (std.array.filter (fun rule => std.string.is_match "^device[.]org[.]" rule.source) rules)
in
let metadata = fun role kind leaves => std.array.map (fun leaf => {
  path = "%{device_path}.%{role}.%{leaf}", type = kind,
}) leaves in
{
  extend_native = fun previous =>
    let base = previous.schema in
    let observation = base.fields."%{actor}" in
    let provider = observation.fields.reported_idp in
    let factors = provider.fields.auth_factors in
    let device = factors.fields.device in
    let subject = schema subjects.owner in
    let user = set "fields" (subject.fields & {
      account = schema subjects."owner.account", org = device.fields.org,
    }) subject in
    let updated = set "fields" (device.fields & {hw_info = schema subjects.hw_info, owner = user}) device in
    let entries = set "fields" (set "device" updated factors.fields) factors in
    let details = set "fields" (set "auth_factors" entries provider.fields) provider in
    let next = set "fields" (set "reported_idp" details observation.fields) observation in
    set "schema" (set "fields" (set actor next base.fields) base) previous,
  extend_projection = fun previous =>
    let group = previous.fresh_records in
    let records = group.records in
    let children = std.array.map (fun child => if child.source_collection == "idp.auth_factors" then
      child
        |> set "fields" (child.fields @ text_rules @ owner_org child.fields)
        |> set "booleans" (child.booleans @ boolean_rules)
        |> set "integers" (child.integers @ numeric_rules @ owner_org child.integers)
        |> set "empty_objects" {"device.hw_info" = "device.hw_info"}
      else child) records.inline_children in
    set "fresh_records" (set "records" (set "inline_children" children records) group) previous,
  extend_object = fun previous =>
    let org = std.array.filter (fun field =>
      std.string.is_match "^event[.]ecspect[.]actor_observation[.]reported_idp[.]auth_factors[.]device[.]org[.]" field.path
    ) previous.fields in
    set "fields" (previous.fields
      @ each (fun role model => metadata role "keyword" (model.text @ model.arrays)
        @ metadata role "boolean" model.boolean
        @ metadata role "long" (model.integers @ model.longs @ std.record.fields model.codes))
      @ std.array.map (fun field =>
        set "path" (std.string.replace "%{device_path}.org." "%{device_path}.owner.org." field.path) field
      ) org
    ) previous,
}
