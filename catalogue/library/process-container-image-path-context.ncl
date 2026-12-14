# Extend the existing File context vocabulary with the path-only Image role.
fun prior =>
  let extend = fun field =>
    if field.path == "file.ecspect.context.role" then
      (std.record.remove "allowed_values" field) & {
        allowed_values = field.allowed_values @ ["container_image_file"],
      }
    else field
  in
  (std.record.remove "fields" prior) & {fields = std.array.map extend prior.fields}
