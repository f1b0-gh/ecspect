let actor = "event.ecspect.actor_observation" in
let target = "%{actor}.reported_idp.auth_factors.device" in
let names = ["boot_time", "created_time", "first_seen_time", "last_seen_time", "modified_time"] in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = val}
in
let fields = fun suffix => std.array.map (fun name => "%{name}_%{suffix}") names in
let leaves = fields "millis" @ fields "dt" in
let schema_fields = std.record.from_array (std.array.map (fun leaf => {
  field = leaf, value = {cardinality = "scalar"},
}) leaves) in
let pairs = std.array.map (fun name => {
  source_field = "device.%{name}",
  source_datetime_field = "device.%{name}_dt",
  target_millis = "device.%{name}_millis",
  target_datetime = "device.%{name}_dt",
}) names in
let metadata = fun kind suffix => std.array.map (fun leaf => {
  path = "%{target}.%{leaf}", type = kind,
}) (fields suffix) in
{
  extend_native = fun previous =>
    let schema = previous.schema in
    let observation = schema.fields."%{actor}" in
    let provider = observation.fields.reported_idp in
    let factors = provider.fields.auth_factors in
    let device = factors.fields.device in
    let updated = set "fields" (device.fields & schema_fields) device in
    let entries = set "fields" (set "device" updated factors.fields) factors in
    let details = set "fields" (set "auth_factors" entries provider.fields) provider in
    let next = set "fields" (set "reported_idp" details observation.fields) observation in
    set "schema" (set "fields" (set actor next schema.fields) schema) previous,
  extend_projection = fun previous =>
    let group = previous.fresh_records in
    let records = group.records in
    let children = std.array.map (fun child =>
      if child.source_collection == "idp.auth_factors" then child & {timestamps = pairs} else child
    ) records.inline_children in
    set "fresh_records" (set "records" (set "inline_children" children records) group) previous,
  extend_object = fun previous => set "fields" (
    previous.fields @ metadata "long" "millis" @ metadata "keyword" "dt"
  ) previous,
}
