let actor = "event.ecspect.actor_observation" in
let prefix = "idp.sso.certificate" in
let role = "reported_idp.sso.certificate" in
let text = ["issuer", "serial_number", "subject", "uid", "version"] in
let times = ["created_time", "expiration_time"] in
let alternate_name = ["name", "type"] in
let mapped = fun fields leaf => std.array.map leaf fields in
let scalar = {cardinality = "scalar"} in
let list = {cardinality = "array"} in
let field = fun shape leaf => {field = leaf, value = shape} in
let target_times = fun suffix => mapped times (fun leaf => "%{leaf}_%{suffix}") in
let required = scalar & {required = true} in
let set = fun key val record =>
  (if std.record.has_field key record then std.record.remove key record else record) & {"%{key}" = val}
in
let certificate_schema = fun fingerprint => scalar & {
  fields = std.record.from_array (mapped text (fun leaf =>
    field (if std.array.elem leaf ["issuer", "serial_number"] then required else scalar) leaf
  ) @ mapped (["is_self_signed"] @ target_times "dt" @ target_times "millis") (field scalar)) & {
    fingerprints = set "cardinality" "array" fingerprint,
    sans = list & {fields = std.record.from_array (mapped alternate_name (field required))},
  },
} in
let fact = fun leaf => {source = "%{prefix}.%{leaf}", target = "%{role}.%{leaf}"} in
let child = fun leaf => {source = leaf, target = leaf} in
let fingerprint_field = fun source => std.string.is_match "^idp[.]fingerprint[.]" source in
let fingerprint_member = fun item =>
  let sub = fun prefix path => std.string.replace prefix "" path in
  item
    |> set "source" (sub "idp.fingerprint." item.source)
    |> set "target" (sub "reported_idp.fingerprint." item.target)
in
let timestamp = fun leaf => {
  source_field = "%{prefix}.%{leaf}",
  source_datetime_field = "%{prefix}.%{leaf}_dt",
  target_millis = "%{role}.%{leaf}_millis",
  target_datetime = "%{role}.%{leaf}_dt",
} in
let metadata = fun kind leaves => mapped leaves (fun leaf => {
  path = "%{actor}.%{role}.%{leaf}", type = kind,
}) in
{
  extend_native = fun previous =>
    let schema = previous.schema in
    let observation = schema.fields."%{actor}" in
    let provider = observation.fields.reported_idp in
    let sso = provider.fields.sso in
    let config = set "fields" (sso.fields & {certificate = certificate_schema provider.fields.fingerprint}) sso in
    let updated = set "fields" (set "sso" config provider.fields) provider in
    let activity = set "fields" (set "reported_idp" updated observation.fields) observation in
    set "schema" (set "fields" (set actor activity schema.fields) schema) previous,
  extend_projection = fun previous =>
    let group = previous.fresh_records in
    let declaration = group.records in
    let take = fun rules =>
      std.array.map fingerprint_member (std.array.filter (fun rule => fingerprint_field rule.source) rules)
    in
    let next = declaration
      |> set "fields" (declaration.fields @ mapped text fact)
      |> set "booleans" (declaration.booleans @ [fact "is_self_signed"])
      |> set "timestamps" (declaration.timestamps @ mapped times timestamp)
      |> set "inline_children" (declaration.inline_children @ [{
        source_collection = "%{prefix}.fingerprints",
        source_record = "fingerprint",
        target_collection = "%{role}.fingerprints",
        fields = take declaration.fields,
        integers = take declaration.integers,
      }, {
        source_collection = "%{prefix}.sans",
        source_record = "san",
        target_collection = "%{role}.sans",
        fields = mapped alternate_name child,
      }]) in
    set "fresh_records" (set "records" next group) previous,
  extend_object = fun previous =>
    let fingerprint = "%{actor}.reported_idp.fingerprint." in
    let fields = std.array.filter (fun member =>
      std.string.is_match "^event[.]ecspect[.]actor_observation[.]reported_idp[.]fingerprint[.]" member.path
    ) previous.fields in
    set "fields" (previous.fields
      @ metadata "keyword" (text @ target_times "dt" @ mapped alternate_name (fun name => "sans.%{name}"))
      @ metadata "long" (target_times "millis")
      @ metadata "boolean" ["is_self_signed"]
      @ mapped fields (fun member =>
        set "path" (std.string.replace fingerprint "%{actor}.%{role}.fingerprints." member.path) member
      )) previous,
}
