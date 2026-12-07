let actor = "event.ecspect.actor_observation" in
let device_path = "%{actor}.reported_idp.auth_factors.device" in
let tag_roles = ["container", "container.image", "image", "owner.account"] in
let group_roles = ["groups", "owner.groups"] in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = val}
in
let scalar = {cardinality = "scalar"} in
let tag_shape = {
  cardinality = "array",
  any_of = [["value"], ["values"]],
  fields = {
    name = scalar & {required = true},
    value = scalar,
    values = {cardinality = "array"},
  },
} in
let add_tags = fun parent => set "fields" (parent.fields & {tags = tag_shape}) parent in
let member = fun leaf => {source = leaf, target = leaf} in
let tags = fun role => {
  source_collection = "device.%{role}.tags",
  source_record = "key_value_object",
  target_collection = "device.%{role}.tags",
  fields = [member "name", member "value", (member "values") & {source_encoding = {kind = "text_array"}}],
} in
let pool_rules = fun rules =>
  std.array.map (fun rule =>
    rule
      |> set "source" (std.string.replace "device.pool." "" rule.source)
      |> set "target" (std.string.replace "device.pool." "" rule.target)
  ) (std.array.filter (fun rule => std.string.is_match "^device[.]pool[.]" rule.source) rules)
in
let groups = fun parent role => {
  source_collection = "device.%{role}",
  source_record = "group",
  target_collection = "device.%{role}",
  fields = pool_rules parent.fields,
  integers = pool_rules parent.integers,
} in
{
  extend_native = fun previous =>
    let base = previous.schema in
    let observation = base.fields."%{actor}" in
    let provider = observation.fields.reported_idp in
    let factors = provider.fields.auth_factors in
    let device = factors.fields.device in
    let container_with_tags = add_tags device.fields.container in
    let container = set "fields" (
      set "image" (add_tags container_with_tags.fields.image) container_with_tags.fields
    ) container_with_tags in
    let group_shape = set "cardinality" "array" device.fields.pool in
    let current_owner = device.fields.owner in
    let next_owner = set "fields" (
      (set "account" (add_tags current_owner.fields.account) current_owner.fields) & {groups = group_shape}
    ) current_owner in
    let updated = set "fields" (device.fields
      |> set "container" container
      |> set "image" (add_tags device.fields.image)
      |> set "owner" next_owner
      |> set "groups" group_shape) device in
    let entries = set "fields" (set "device" updated factors.fields) factors in
    let details = set "fields" (set "auth_factors" entries provider.fields) provider in
    let next = set "fields" (set "reported_idp" details observation.fields) observation in
    set "schema" (set "fields" (set actor next base.fields) base) previous,
  extend_projection = fun previous =>
    let group = previous.fresh_records in
    let records = group.records in
    let children = std.array.map (fun child => if child.source_collection == "idp.auth_factors" then
      set "children" (std.array.map tags tag_roles @ std.array.map (groups child) group_roles) child
      else child) records.inline_children in
    set "fresh_records" (set "records" (set "inline_children" children records) group) previous,
  extend_object = fun previous =>
    let pool_fields = std.array.filter (fun field =>
      std.string.is_match "^event[.]ecspect[.]actor_observation[.]reported_idp[.]auth_factors[.]device[.]pool[.]" field.path
    ) previous.fields in
    set "fields" (previous.fields
      @ std.array.flatten (std.array.map (fun role => std.array.map (fun leaf => {
        path = "%{device_path}.%{role}.tags.%{leaf}", type = "keyword",
      }) ["name", "value", "values"]) tag_roles)
      @ std.array.flatten (std.array.map (fun role => std.array.map (fun field =>
        set "path" (std.string.replace "%{device_path}.pool." "%{device_path}.%{role}." field.path) field
      ) pool_fields) group_roles)) previous,
}
