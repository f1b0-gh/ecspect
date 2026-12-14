# Add the runtime privilege bit on each individual process container.
fun definition =>
  let original = definition.schema in
  let pools = original.fields in
  let container = pools.container in
  let expanded = container.fields & {
    "security_context.privileged" = { cardinality = "scalar" },
  } in
  let updated = std.record.remove "fields" container & { fields = expanded } in
  let updated_schema = std.record.remove "fields" original & {
    fields = std.record.remove "container" pools & { container = updated },
  } in
  std.record.remove "schema" definition & { schema = updated_schema }
