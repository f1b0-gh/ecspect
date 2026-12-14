# The analytic owns the ordered sensor observations, even without a native sensor witness.
let finding = import "security_finding_whois.ncl" in
{
  source = finding.source,
  routes = finding.routes,
  source_path = ["analytic", "sensor_info_list"],
  owner = {
    root = "rule",
    classified = "finding_analytic",
    reserved = "generating_analytic",
    identity = {uid = "id", name = "name"},
    numeric_identity = {layout = "producer_numeric", uid = "/id/0", uid_numeric = "/id/1"},
    sensor_field = "ecspect.analytic.sensor_refs",
    sensor_binding = "analytic_sensor_occurrences",
    collection = "ecspect.target.analytic_sensor",
    backlink = "analytic_ref",
    backlink_binding = "analytic_sensor_owner",
  },
  reported = {
    binding = "reported",
    text = {name = "reported_name", uid = "reported_uid"},
    long = {uid_numeric = "reported_uid_numeric"},
    require_uid_for_numeric = true,
    layers = {
      source = "sensor_layer_id",
      label = "sensor_layer",
      known = {
        "1" = "network",
        "2" = "endpoint",
        "3" = "email",
        "4" = "iam",
        "5" = "proxy",
        "6" = "threat_intel",
        "7" = "application",
      },
      reserved = [0, 99],
      require_label = [99],
      slots = {known = "layer", reserved = "unmapped_layer_code", label = "layer_label"},
    },
  },
}
