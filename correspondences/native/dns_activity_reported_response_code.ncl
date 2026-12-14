let seed = import "dns_activity_reported_codes.ncl" in
let table = import "../library/dns-reported-response-code.ncl" in
{
  format_version = 1,
  id = "ocsf.dns_activity.reported_response_code",
  source = seed.source,
  routes = seed.routes,
  rules = [table & {
    operation = "dns_response_code",
    target_object = "objects/extensions/dns_header",
  }],
}
