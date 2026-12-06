fun definition =>
  let original = definition.schema in
  let expanded = original.fields & {"event.severity" = {cardinality = "scalar"}} in
  std.record.remove "schema" definition & {
    schema = std.record.remove "fields" original & {fields = expanded},
  }
