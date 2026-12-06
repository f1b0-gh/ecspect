let owner = "event.ecspect.actor_observation" in
let identity = "reported_idp" in
let text = ["algorithm", "encoding", "serialization", "value"] in
let codes = {
  algorithm_id = std.array.generate (fun i => i) 21 @ [99],
  encoding_id = [0, 1, 2, 3, 99],
  serialization_id = std.array.generate (fun i => i) 9 @ [99],
} in
let integer = std.record.fields codes in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record)
  & {"%{key}" = val}
in
let scalar = {cardinality = "scalar"} in
let fingerprint_shape = {
  cardinality = "scalar",
  fields = std.record.from_array (std.array.map (fun leaf => {
    field = leaf,
    value = scalar
      & (if std.record.has_field leaf codes then {allowed_values = codes."%{leaf}"} else {})
      & (if std.array.elem leaf ["algorithm_id", "value"] then {required = true} else {}),
  }) (text @ integer)),
} in
let fact = fun field => {
  source = "idp.fingerprint.%{field}",
  target = "%{identity}.fingerprint.%{field}",
} in
let metadata = fun kind names => std.array.map (fun field => {
  path = "%{owner}.%{identity}.fingerprint.%{field}", type = kind,
}) names in
{
  extend_native = fun previous =>
    let schema = previous.schema in
    let observations = schema.fields."%{owner}" in
    let provider = observations.fields."%{identity}" in
    let fields = provider.fields & {fingerprint = fingerprint_shape} in
    let next = set "fields" (set identity (set "fields" fields provider) observations.fields) observations in
    set "schema" (set "fields" (set owner next schema.fields) schema) previous,
  extend_projection = fun previous =>
    let group = previous.fresh_records in
    let projection = group.records in
    let fields = projection.fields @ std.array.map fact text in
    let integers = projection.integers @ std.array.map fact integer in
    set "fresh_records" (set "records" (projection |> set "fields" fields |> set "integers" integers) group) previous,
  extend_object = fun previous => set "fields" (
    previous.fields @ metadata "keyword" text @ metadata "long" integer
  ) previous,
}
