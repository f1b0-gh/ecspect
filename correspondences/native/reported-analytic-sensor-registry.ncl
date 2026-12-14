let sensor = import "reported-analytic-sensor-owner.ncl" in
{
  format_version = 1,
  id = "ocsf.security_finding.reported_analytic_sensors",
  source = sensor.source,
  routes = sensor.routes,
  rules = [],
  fresh_records = {
    id = "reported_analytic_sensor",
    meaning = "Attach each reported sensor observation to its existing Security Finding analytic.",
    records.reported_analytic_sensor = std.record.remove "source" (std.record.remove "routes" sensor),
  },
}
