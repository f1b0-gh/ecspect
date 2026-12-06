# ECS syslog facility is selected on the original reporting envelope.
fun definition =>
  let original = definition.schema in
  let expanded = original.fields & {
    "log.syslog.facility.code" = { cardinality = "scalar" },
    "log.syslog.facility.name" = { cardinality = "scalar" },
  } in
  std.record.remove "schema" definition & {
    schema = std.record.remove "fields" original & { fields = expanded },
  }
