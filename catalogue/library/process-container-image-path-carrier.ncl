# A dedicated File role lets the image path retain its reported text.
let role = "container_image_file" in
let file_case = {fields.path = {cardinality = "scalar", required = true}} in
let extend_file = fun rule =>
  let old_variant = rule.variant in
  (std.record.remove "variant" rule) & {
    variant = (std.record.remove "cases" old_variant) & {
      cases = std.record.insert role file_case old_variant.cases,
    },
  }
in
let extend_reference = fun binding =>
  let old_target = binding.target in
  let old_variant = old_target.variant in
  (std.record.remove "target" binding) & {
    target = (std.record.remove "variant" old_target) & {
      variant = (std.record.remove "cases" old_variant) & {cases = old_variant.cases @ [role]},
    },
  }
in
fun schema =>
  let old_fields = schema.fields in
  let old_references = schema.record_references in
  (std.record.remove "record_references" (std.record.remove "fields" schema)) & {
    fields = (std.record.remove "file" old_fields) & {file = extend_file old_fields.file},
    record_references = (std.record.remove "container_image_path" old_references) & {
      container_image_path = extend_reference old_references.container_image_path,
    },
  }
