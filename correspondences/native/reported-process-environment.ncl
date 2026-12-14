# OCSF reports environment values without establishing their capture time.
fun declaration =>
  let fresh = declaration.fresh_records in
  let declared_records = fresh.records in
  (std.record.remove "fresh_records" declaration) & {
    fresh_records = (std.record.remove "records" fresh) & {
      records = declared_records & {
        environment = {
          source = "environment_variables",
          source_object = "environment_variable",
          values = "ecspect.environment.reported_bindings",
          separators = "ecspect.environment.reported_name_equals_count",
          capture_field = "ecspect.environment.capture",
          capture = "unspecified",
          binding = "process_reported",
        },
      },
    },
  }
