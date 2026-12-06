let scalar = {cardinality = "scalar"} in
fun schema =>
(std.record.remove "fields" schema) & {
  fields = schema.fields & {
    "ecspect.target.job.reported" = scalar & {
      any_of = [["name"], ["mechanism"], ["unmapped_mechanism_code"]],
      not_together = [["mechanism", "unmapped_mechanism_code"]],
      fields = {
        name = scalar,
        uid = scalar,
        mechanism = scalar & {allowed_values = ["task_scheduler", "cron", "systemd", "launchd"]},
        mechanism_label = scalar,
        unmapped_mechanism_code = scalar & {allowed_values = [0, 99]},
      },
    },
  },
}
