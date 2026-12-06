# Tie a reported image path to its exact File and Image occurrences.
let observation = "ecspect.target.container_observation" in
let file_ref = "proxy_file_ref" in
let path_ref = "proxy_path_ref" in
let backlink = "ecspect.context.proxy_image_ref" in
let scalar = {cardinality = "scalar"} in
let image_slot = {root = observation, descend = [{field = "image"}]} in
let from_image = fun member => {root = observation, descend = [{field = "image"}, {field = member}]} in
let file_role = "proxy_image_file" in
let role_path = "file.ecspect.context.role" in
let file_slot = {root = "file", variant = file_role} in
let add_fields = fun schema => fun additions =>
  (std.record.remove "fields" schema) & {fields = schema.fields & additions} in
let add_authority = fun object => fun members =>
  (std.record.remove "fields" object) & {fields = object.fields @ members} in
{
  schema = fun schema =>
    let rows = std.record.get observation schema.fields in
    let original_file = schema.fields.file in
    let original_layout = original_file.variant in
    let file_layout = (std.record.remove "cases" original_layout) & {
      cases = original_layout.cases & {
        "%{file_role}".fields = {
          name = scalar & {required = true},
          path = scalar & {required = true},
          "%{backlink}" = scalar & {required = true},
        },
      },
    } in
    let current_image = rows.fields.image in
    let old_groups = if std.record.has_field "dependent_any_of" current_image
      then current_image.dependent_any_of else {} in
    let base_image = if std.record.has_field "dependent_any_of" current_image
      then std.record.remove "dependent_any_of" current_image else current_image in
    let new_image = (add_fields base_image {"%{file_ref}" = scalar, "%{path_ref}" = scalar}) & {
      dependent_any_of = old_groups & {"%{file_ref}" = [[path_ref]], "%{path_ref}" = [[file_ref]]},
    } in
    (std.record.remove "fields" (std.record.remove "record_references" schema)) & {
      fields = (std.record.remove "file" (std.record.remove observation schema.fields)) & {
        file = add_fields ((std.record.remove "variant" original_file) & {
          variant = file_layout,
        }) {"%{backlink}" = scalar},
        "%{observation}" = (std.record.remove "fields" rows) & {
          fields = (std.record.remove "image" rows.fields) & {image = new_image},
        },
      },
      record_references = schema.record_references & {
        proxy_image_file = {
          source = from_image file_ref,
          target = file_slot,
          within = {kind = "target_ancestor_reference", depth = 1, field = backlink},
        },
        proxy_image_file_path = {
          source = from_image path_ref,
          target = file_slot & {descend = [{field = "path"}], value_type = "string"},
          within = {kind = "source_ancestor_reference", depth = 1, field = file_ref, target_field = "path"},
        },
        proxy_image_file_owner = {
          source = file_slot & {descend = [{field = backlink}]},
          target = image_slot,
          within = {kind = "target_reference", field = file_ref},
        },
      },
    },
  image_authority = fun definition => add_authority definition [
    {path = "%{observation}.image.%{file_ref}", type = "keyword",
      description = "Pointer to the File reported by this Proxy image."},
    {path = "%{observation}.image.%{path_ref}", type = "keyword",
      description = "Pointer to the path on the File reported by this Proxy image."},
  ],
  file_authority = fun definition =>
    let original_fields = std.array.map (fun field =>
      if field.path == role_path then
        (std.record.remove "allowed_values" field) & {allowed_values = field.allowed_values @ [file_role]}
      else field) definition.fields in
    (std.record.remove "fields" definition) & {fields = original_fields @ [
      {path = "file.%{backlink}", type = "keyword",
        description = "Pointer to the Proxy image reporting this File."},
    ]},
}
