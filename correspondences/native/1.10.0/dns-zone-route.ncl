# The 4015 notification is one exchange and the transfer summary is one event.
# Neither represents a single response packet. Unknown and Other retain the
# unclassified route and need the caller's independent classification context.
fun name selected_profiles field_rules =>
let pin = import "../../../reference/ocsf/1.10.0.provenance.ncl" in
let event = fun ids selected_activity => {
  source_activities = ids,
  context = [{path = "network.protocol", predicate = "text_equals", value = "dns"}],
  target = {kind = "event", definition = "events/network/dns", activity = selected_activity, profiles = selected_profiles},
} in
{
  format_version = 1,
  id = "ocsf.dns_zone_transfer_activity.%{name}",
  source = {version = pin.version, nickel_sha256 = pin.nickel_sha256, class = "dns_zone_transfer_activity", class_uid = 4015},
  routes = [
    event [1] "query", event [2] "response", event [3] "traffic", event [4] "zone_transfer",
    {source_activities = [0, 99], target = {kind = "record", definition = "records/unclassified"}},
  ],
  rules = field_rules,
}
