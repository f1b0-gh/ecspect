let actor = "event.ecspect.actor_observation" in
let device_path = "%{actor}.reported_idp.auth_factors.device" in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = val}
in
let blank = {text | default = [], arrays | default = [], integers | default = [],
             longs | default = [], codes | default = {}, required | default = [], witnesses | default = []} in
let lists = {
  agent_list = blank & {
    object = "agent", text = ["name","type","uid","uid_alt","vendor_name","version"],
    codes.type_id = std.array.generate (fun i => i) 10 @ [99], witnesses = ["uid","name"],
  },
  network_interfaces = blank & {
    object = "network_interface",
    text = ["hostname","ip","mac","name","namespace","type","uid"], integers = ["subnet_prefix"],
    longs = ["uid_numeric"], codes.type_id = [0,1,2,3,4,99],
    witnesses = ["ip","mac","name","hostname","uid"],
  },
  peripheral_devices = blank & {
    object = "peripheral_device", text = ["class","model","name","serial_number","type","uid","vendor_name"],
    arrays = ["vendor_id_list"], longs = ["uid_numeric"],
    codes.type_id = [0,1,2,3,4,5,6,7,99], required = ["name"], witnesses = ["name","uid"],
  },
  "hw_info.cpu_info_list" = blank & {
    object = "cpu_info", text = ["cpu_architecture","model","vendor_name"],
    integers = ["cores","cpu_bits","speed_mhz"], codes.cpu_architecture_id = [0,1,2,3,99],
  },
  "hw_info.gpu_info_list" = blank & {
    object = "gpu_info", text = ["bus_type","model","vendor_name","vram_mode"], integers = ["cores","vram_size"],
    codes = {bus_type_id = [0,1,2,3,4,5,6,7,99], vram_mode_id = [0,1,2,99]},
  },
} in
let singletons = {
  "hw_info.keyboard_info" = blank & {
    text = ["ime","keyboard_layout","keyboard_type"], integers = ["function_keys","keyboard_subtype"],
  },
  "hw_info.desktop_display" = blank & {
    integers = ["color_depth","physical_height","physical_orientation","physical_width","scale_factor"],
  },
} in
let each = fun records f => std.array.flatten (
  std.array.map (fun role => f role records."%{role}") (std.record.fields records)
) in
let ordinary = fun model => model.integers @ model.longs @ std.record.fields model.codes in
let schema = fun shape model => {
  cardinality = shape,
  fields = std.record.from_array (std.array.map (fun leaf => {
    field = leaf,
    value = {cardinality = "scalar"}
      & (if std.array.elem leaf model.required then {required = true} else {})
      & (if std.record.has_field leaf model.codes then {allowed_values = model.codes."%{leaf}"} else {}),
  }) (model.text @ ordinary model) @ std.array.map (fun leaf => {
    field = leaf, value = {cardinality = "array"},
  }) model.arrays),
} & (if std.array.length model.witnesses > 0 then {any_of = std.array.map (fun leaf => [leaf]) model.witnesses} else {}) in
let member = fun prefix leaf => {source = "%{prefix}%{leaf}", target = "%{prefix}%{leaf}"} in
let text_rules = fun prefix model => std.array.map (member prefix) model.text @ std.array.map (fun leaf =>
  (member prefix leaf) & {source_encoding = {kind = "text_array"}}
) model.arrays in
let numeric_rules = fun prefix model =>
  std.array.map (member prefix) model.longs
  @ std.array.map (fun leaf => (member prefix leaf) & {integer_t = true}) model.integers
  @ std.array.map (fun leaf => (member prefix leaf) & {enum_codes = model.codes."%{leaf}"}) (std.record.fields model.codes)
in
let children = each lists (fun role model => [{
  source_collection = "device.%{role}", target_collection = "device.%{role}", source_record = model.object,
  fields = text_rules "" model, integers = numeric_rules "" model,
}]) in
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
    let hardware = device.fields.hw_info in
    let parts = set "fields" (hardware.fields & {
      cpu_info_list = schema "array" lists."hw_info.cpu_info_list",
      gpu_info_list = schema "array" lists."hw_info.gpu_info_list",
      keyboard_info = schema "scalar" singletons."hw_info.keyboard_info",
      desktop_display = schema "scalar" singletons."hw_info.desktop_display",
    }) hardware in
    let updated = set "fields" ((set "hw_info" parts device.fields) & {
      agent_list = schema "array" lists.agent_list,
      network_interfaces = schema "array" lists.network_interfaces,
      peripheral_devices = schema "array" lists.peripheral_devices,
    }) device in
    let entries = set "fields" (set "device" updated factors.fields) factors in
    let details = set "fields" (set "auth_factors" entries provider.fields) provider in
    let next = set "fields" (set "reported_idp" details observation.fields) observation in
    set "schema" (set "fields" (set actor next base.fields) base) previous,
  extend_projection = fun previous =>
    let group = previous.fresh_records in
    let records = group.records in
    let updated = std.array.map (fun child => if child.source_collection == "idp.auth_factors" then
      child
        |> set "children" (child.children @ children)
        |> set "fields" (child.fields @ each singletons (fun role model => text_rules "device.%{role}." model))
        |> set "integers" (child.integers @ each singletons (fun role model => numeric_rules "device.%{role}." model))
        |> set "empty_objects" (child.empty_objects & {
          "device.hw_info.desktop_display" = "device.hw_info.desktop_display",
          "device.hw_info.keyboard_info" = "device.hw_info.keyboard_info",
        })
      else child) records.inline_children in
    set "fresh_records" (set "records" (set "inline_children" updated records) group) previous,
  extend_object = fun previous => set "fields" (
    previous.fields @ each (lists & singletons) (fun role model =>
      metadata role "keyword" (model.text @ model.arrays) @ metadata role "long" (ordinary model))
  ) previous,
}
