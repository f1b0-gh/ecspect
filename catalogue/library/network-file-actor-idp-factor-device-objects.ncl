let actor = "event.ecspect.actor_observation" in
let target = "%{actor}.reported_idp.auth_factors.device" in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = val}
in
let blank = {text | default = [], arrays | default = [], integers | default = [],
             longs | default = [], codes | default = {}, required | default = [], witnesses | default = []} in
let image_model = blank & {
  text = ["name", "path", "tag", "uid"], arrays = ["labels"], longs = ["uid_numeric"], required = ["uid"],
} in
let subjects = {
  container = blank & {
    text = ["name", "network_driver", "orchestrator", "pod_uuid", "runtime", "tag", "uid"],
    arrays = ["labels"], longs = ["size"], witnesses = ["uid", "name"],
  },
  image = image_model,
  "container.image" = image_model,
  org = blank & {
    text = ["name", "ou_name", "ou_uid", "uid"], longs = ["uid_numeric"], witnesses = ["name", "uid"],
  },
  os = blank & {
    text = ["build", "country", "cpe_name", "edition", "kernel_release", "lang", "name", "sp_name", "type", "version"],
    integers = ["cpu_bits", "sp_ver"], required = ["name", "type_id"],
    codes.type_id = [0,99,100,101,200,201,300,301,302,400,401,402],
  },
  pool = blank & {
    text = ["desc", "domain", "name", "type", "uid", "uid_alt"], arrays = ["privileges"],
    longs = ["uid_numeric"], witnesses = ["name", "uid"],
  },
} in
let leaves = fun model => model.text @ model.integers @ model.longs @ std.record.fields model.codes in
let schema = fun model => {
  cardinality = "scalar",
  fields = std.record.from_array (std.array.map (fun leaf => {
    field = leaf,
    value = {cardinality = "scalar"}
      & (if std.array.elem leaf model.required then {required = true} else {})
      & (if std.record.has_field leaf model.codes then {allowed_values = model.codes."%{leaf}"} else {}),
  }) (leaves model) @ std.array.map (fun leaf => {
    field = leaf, value = {cardinality = "array"},
  }) model.arrays),
} & (if std.array.length model.witnesses > 0 then {any_of = std.array.map (fun leaf => [leaf]) model.witnesses} else {}) in
let per_model = fun f => std.array.flatten (std.array.map (fun name => f name subjects."%{name}") (std.record.fields subjects)) in
let fact = fun name leaf => {source = "device.%{name}.%{leaf}", target = "device.%{name}.%{leaf}"} in
let text_rules = per_model (fun name model =>
  std.array.map (fact name) model.text @ std.array.map (fun leaf =>
    (fact name leaf) & {source_encoding = {kind = "text_array"}}
  ) model.arrays
) in
let numerical = per_model (fun name model =>
  std.array.map (fact name) model.longs
  @ std.array.map (fun leaf => (fact name leaf) & {integer_t = true}) model.integers
  @ std.array.map (fun leaf => (fact name leaf) & {enum_codes = model.codes."%{leaf}"}) (std.record.fields model.codes)
) in
let under_hash = fun rule =>
  let edited_source = std.string.replace "idp.fingerprint." "device.container.hash." rule.source in
  let edited_target = std.string.replace "reported_idp.fingerprint." "device.container.hash." rule.target in
  rule |> set "source" edited_source |> set "target" edited_target
in
let hash_rules = fun rules => std.array.map under_hash (
  std.array.filter (fun rule => std.string.is_match "^idp[.]fingerprint[.]" rule.source) rules
) in
let metadata = fun name kind names => std.array.map (fun leaf => {
  path = "%{target}.%{name}.%{leaf}", type = kind,
}) names in
{
  extend_native = fun previous =>
    let base = previous.schema in
    let observation = base.fields."%{actor}" in
    let provider = observation.fields.reported_idp in
    let factors = provider.fields.auth_factors in
    let device = factors.fields.device in
    let container_shape = schema subjects.container in
    let containers = set "fields" (container_shape.fields & {
      image = schema subjects."container.image", hash = provider.fields.fingerprint,
    }) container_shape in
    let updated = set "fields" (device.fields & {
      container = containers, image = schema subjects.image, org = schema subjects.org,
      os = schema subjects.os, pool = schema subjects.pool,
    }) device in
    let entries = set "fields" (set "device" updated factors.fields) factors in
    let details = set "fields" (set "auth_factors" entries provider.fields) provider in
    let next = set "fields" (set "reported_idp" details observation.fields) observation in
    set "schema" (set "fields" (set actor next base.fields) base) previous,
  extend_projection = fun previous =>
    let group = previous.fresh_records in
    let records = group.records in
    let children = std.array.map (fun child => if child.source_collection == "idp.auth_factors" then
      child
        |> set "fields" (child.fields @ text_rules @ hash_rules records.fields)
        |> set "integers" (child.integers @ numerical @ hash_rules records.integers)
      else child) records.inline_children in
    set "fresh_records" (set "records" (set "inline_children" children records) group) previous,
  extend_object = fun previous =>
    let hashes = std.array.filter (fun field =>
      std.string.is_match "^event[.]ecspect[.]actor_observation[.]reported_idp[.]fingerprint[.]" field.path
    ) previous.fields in
    set "fields" (previous.fields
      @ per_model (fun name model => metadata name "keyword" (model.text @ model.arrays)
        @ metadata name "long" (model.integers @ model.longs @ std.record.fields model.codes))
      @ std.array.map (fun field => set "path" (std.string.replace "%{actor}.reported_idp.fingerprint" "%{target}.container.hash" field.path) field) hashes
    ) previous,
}
