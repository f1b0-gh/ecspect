# Each variant's presence groups resolve against that variant's own fields.
# Keep the shared identity reference rules and declare them on legacy cases.
fun schema =>
let root = "event.ecspect.collection_logger" in
let logger = schema.fields."%{root}" in
let identity_refs = std.record.filter
  (fun name _ => std.array.elem name ["uid_ref", "name_ref"]) logger.fields in
let variants_by_binding = std.record.map (fun binding case =>
  if binding == "embedded_entity" then case else case & {fields = identity_refs}
) logger.variant.cases in
let patched_variant = (std.record.remove "cases" logger.variant) & {cases = variants_by_binding} in
let compiled = (std.record.remove "variant" logger) & {variant = patched_variant} in
(std.record.remove "fields" schema) & {
  fields = (std.record.remove root schema.fields) & {"%{root}" = compiled},
}
