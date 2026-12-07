# The embedded identity is local to one collection stage. Existing reference
# bindings keep their native owner and name-or-UID requirements.
let identity_rule = {
  cardinality = "scalar",
  required = true,
  any_of = [["id"], ["name"]],
  dependent_any_of = {"raw.uid_numeric" = [["id"]]},
  fields = {
    id = {cardinality = "scalar"},
    name = {cardinality = "scalar"},
    raw = {cardinality = "scalar", fields = {
      uid_numeric = {cardinality = "scalar"},
      version = {cardinality = "scalar"},
    }},
  },
} in
# Some event roots compose a record root which already applied this helper.
# Reapplying must not reinterpret the embedded case as a reference binding.
let logger = fun original =>
  if std.record.has_field "embedded_entity" original.variant.cases then original else
  std.record.map (fun section value =>
    if section == "any_of" then []
    else if section == "fields" then
      (std.record.map (fun field rule =>
        if field == "native_ref" then
          std.record.map (fun key item => if key == "required" then false else item) rule
        else rule
      ) value) & {identity = identity_rule & {required | force = false}}
    else if section == "variant" then
      std.record.map (fun key item =>
        if key == "cases" then
          std.record.insert "embedded_entity" {
            fields.identity = identity_rule,
            forbidden = ["native_ref", "uid_ref", "uid_numeric_ref", "name_ref", "version_ref"],
          } (std.record.map (fun _ case => case & {
            any_of = original.any_of,
            fields.native_ref.required = true,
            forbidden = ["identity"],
          }) item)
        else item
      ) value
    else value
  ) original
in
fun schema =>
  std.record.map (fun section value =>
    if section == "fields" then
      std.record.map (fun field rule =>
        if field == "event.ecspect.collection_logger" then logger rule else rule
      ) value
    else value
  ) schema
