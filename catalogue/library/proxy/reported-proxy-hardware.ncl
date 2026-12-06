# The relay owns the reported hardware occurrence and each reported component.
let report_path = "ecspect.target.proxy_hardware" in
let relay_reference = "ecspect.proxy.hardware_ref" in
let short_name = "proxy_hardware" in
let scalar = {cardinality = "scalar"} in
let projection_record = {"children"=[{"array"=false,"fields"=[{"decimal"="color_depth_decimal","encoding"="integer","source"="color_depth","target"="color_depth"},{"decimal"="physical_height_decimal","encoding"="integer","source"="physical_height","target"="physical_height"},{"decimal"="physical_orientation_decimal","encoding"="integer","source"="physical_orientation","target"="physical_orientation"},{"decimal"="physical_width_decimal","encoding"="integer","source"="physical_width","target"="physical_width"},{"decimal"="scale_factor_decimal","encoding"="integer","source"="scale_factor","target"="scale_factor"}],"object_type"="display","source"="desktop_display","target"="desktop_display"},{"array"=false,"fields"=[{"encoding"="text","source"="ime","target"="ime_file_name"},{"encoding"="text","source"="keyboard_layout","target"="layout"},{"encoding"="text","source"="keyboard_type","target"="keyboard_type"},{"decimal"="function_key_count_decimal","encoding"="integer","source"="function_keys","target"="function_key_count"},{"decimal"="subtype_decimal","encoding"="integer","source"="keyboard_subtype","target"="subtype"}],"object_type"="keyboard_info","source"="keyboard_info","target"="keyboard"},{"array"=true,"fields"=[{"decimal"="core_count_decimal","encoding"="integer","source"="cores","target"="core_count"},{"decimal"="address_bits_decimal","encoding"="integer","source"="cpu_bits","target"="address_bits"},{"decimal"="nominal_speed_mhz_decimal","encoding"="integer","source"="speed_mhz","target"="nominal_speed_mhz"},{"codes"=[0,1,2,3,99],"encoding"="enumeration","source"="cpu_architecture_id","target"="architecture_code"},{"encoding"="text","source"="cpu_architecture","target"="architecture_label"},{"encoding"="text","source"="model","target"="model"},{"encoding"="text","source"="vendor_name","target"="vendor_name"}],"object_type"="cpu_info","source"="cpu_info_list","target"="processors"},{"array"=true,"fields"=[{"decimal"="core_count_decimal","encoding"="integer","source"="cores","target"="core_count"},{"decimal"="vram_size_decimal","encoding"="integer","source"="vram_size","target"="vram_size"},{"codes"=[0,1,2,3,4,5,6,7,99],"encoding"="enumeration","source"="bus_type_id","target"="bus_type_code"},{"encoding"="text","source"="bus_type","target"="bus_type_label"},{"codes"=[0,1,2,99],"encoding"="enumeration","source"="vram_mode_id","target"="vram_mode_code"},{"encoding"="text","source"="vram_mode","target"="vram_mode_label"},{"encoding"="text","source"="model","target"="model"},{"encoding"="text","source"="vendor_name","target"="vendor_name"}],"object_type"="gpu_info","source"="gpu_info_list","target"="graphics_processors"}],"fields"=[{"encoding"="text","source"="bios_date","target"="bios_date"},{"encoding"="text","source"="bios_manufacturer","target"="bios_manufacturer"},{"encoding"="text","source"="bios_ver","target"="bios_version"},{"encoding"="text","source"="chassis","target"="chassis"},{"encoding"="text","source"="cpu_type","target"="legacy_processor_type"},{"decimal"="core_count_decimal","encoding"="integer","source"="cores","target"="core_count"},{"decimal"="legacy_address_bits_decimal","encoding"="integer","source"="cpu_bits","target"="legacy_address_bits"},{"decimal"="legacy_core_count_decimal","encoding"="integer","source"="cpu_cores","target"="legacy_core_count"},{"decimal"="processor_count_decimal","encoding"="integer","source"="cpu_count","target"="processor_count"},{"decimal"="legacy_speed_mhz_decimal","encoding"="integer","source"="cpu_speed","target"="legacy_speed_mhz"},{"decimal"="graphics_processor_count_decimal","encoding"="integer","source"="gpu_count","target"="graphics_processor_count"},{"decimal"="ram_size_mb_decimal","encoding"="integer","source"="ram_size","target"="ram_size_mb"},{"codes"=[0,1,2,3,99],"encoding"="enumeration","source"="cpu_architecture_id","target"="processor_architecture_code"},{"encoding"="text","source"="cpu_architecture","target"="processor_architecture_label"},{"encoding"="text","source"="serial_number","target"="serial_number"},{"encoding"="text","source"="vendor_name","target"="vendor_name"},{"encoding"="uuid","source"="uuid","target"="uuid"}],"object_type"="device_hw_info","source"="hw_info"} in
let root_fields = projection_record.fields in
let component_rules = projection_record.children in
let target_head = fun prefix rule kind => {path = "%{prefix}.%{rule.target}", type = kind} in
let field_definitions = fun prefix rules =>
  std.array.flat_map (fun rule =>
    if rule.encoding == "integer" then
      [target_head prefix rule "long", {path = "%{prefix}.%{rule.decimal}", type = "keyword"}]
    else if rule.encoding == "enumeration" then
      [target_head prefix rule "long"]
    else [target_head prefix rule "keyword"]
  ) rules in
let field_rules = fun rules =>
  std.array.fold_left (fun fields rule =>
    let leaves = if rule.encoding == "integer" then
      {"%{rule.target}" = scalar, "%{rule.decimal}" = scalar & {lexical = "integer_decimal"}}
    else if rule.encoding == "enumeration" then
      {"%{rule.target}" = scalar & {allowed_values = rule.codes}}
    else if rule.encoding == "uuid" then {"%{rule.target}" = scalar & {lexical = "uuid"}}
    else {"%{rule.target}" = scalar} in
    fields & leaves
  ) {} rules in
let exclusive = fun rules => std.array.map (fun rule => [rule.target, rule.decimal])
  (std.array.filter (fun rule => rule.encoding == "integer") rules) in
let replace = fun key value record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = value} in
let read_field = fun key branch fallback =>
  if std.record.has_field key branch then std.record.get key branch else fallback in
let forbid = fun branch =>
  replace "forbidden" (read_field "forbidden" branch [] @ [relay_reference]) branch in
let relay = {root = "related", variant = "proxy_address"} in
let observation = {root = report_path} in
{
  projection = projection_record,
  nested_policy = {root = "related", only_children = true, children =
    std.array.fold_left (fun rules item => rules & {"%{item.target}" = "related"}) {} component_rules},
  authority = {
    "%{short_name}" = {
      name = short_name, instantiated_as = short_name, roles = ["target"], state_graph = false,
      fields = [{path = "%{report_path}.proxy_ref", type = "keyword"}] @ field_definitions report_path root_fields,
    },
  } & std.array.fold_left (fun objects child => objects & {
    "proxy_hardware_%{child.target}" = {
      name = "proxy_hardware_%{child.target}",
      instantiated_as = child.target,
      roles = ["target"],
      within = [short_name],
      state_graph = false,
      fields = field_definitions "%{report_path}.%{child.target}" child.fields,
    },
  }) {} component_rules,
  relay_authority = fun original => replace "fields"
    (original.fields @ [{path = "related.%{relay_reference}", type = "keyword",
      description = "Reference to the hardware explicitly reported for this Proxy relay."}])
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
    let owner = replace "variant" scoped (replace "fields" related_fields related) in
    let children = std.array.fold_left (fun fields child => fields & {
      "%{child.target}" = {
        cardinality = if child.array then "array" else "scalar",
        fields = field_rules child.fields,
        not_together = exclusive child.fields,
      },
    }) {} component_rules in
    replace "fields" (
      (replace "related" owner original.fields) & {
        "%{report_path}" = {
          cardinality = "array",
          fields = field_rules root_fields & children & {proxy_ref = scalar & {required = true}},
          not_together = exclusive root_fields,
        },
      }
    ) (replace "record_references" (read_field "record_references" original {} & {
      reported_proxy_hardware = {
        source = relay & {descend = [{field = relay_reference}]},
        target = observation,
        within = {kind = "target_reference", field = "proxy_ref"},
      },
      reported_proxy_hardware_relay = {
        source = observation & {descend = [{field = "proxy_ref"}]},
        target = relay,
        within = {kind = "target_reference", field = relay_reference},
      },
    }) original),
}
