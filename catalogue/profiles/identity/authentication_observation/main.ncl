{
  name = "authentication_observation",
  classes = ["authentication", "session"],
  requirements = { format_version = 1, domain = "identity" },
  schema = {
    format_version = 1,
    not_together = std.record.values (import "../../../library/authentication-enumeration-exclusions.ncl"),
    fields = import "../../../library/authentication-observation-fields.ncl",
  },
}
