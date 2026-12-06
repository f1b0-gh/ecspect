# Two endpoint roles; a selected location is not the location of an unrelated host.
let rule = fun source target => {
  operation = "object_geographic",
  association_id = "%{target}_geo",
  source_field = source,
  source_descend = ["location"],
  source_object = "location",
  target_path = "%{target}.geo.location",
  target_latitude_path = "%{target}.geo.ecspect.partial_coordinates.latitude",
  target_longitude_path = "%{target}.geo.ecspect.partial_coordinates.longitude",
  target_object = "objects/extensions/geolocation_partial_coordinates",
  witnesses = [{source_depth = 1, source_field = "ip", target_depth = 1, target_field = "address"}],
  meaning = "The reported location of the %{source} network endpoint belongs to the explicitly associated %{target} endpoint. Require identical reported IP text and independently supplied native address, exact input hashes and occurrence pointers. Preserve complete coordinates as a point and isolated axes as original numeric text. Do not infer identity, canonicalize IP spellings, synthesize missing axes or merge endpoint roles. Missing IP/address refuses a selected occurrence. Selected geographic facts do not certify complete OCSF location conformance or all endpoint facts.",
} in
let route = fun code action => {
  source_activities = [code],
  context = [{path = "network.protocol", predicate = "nonempty_text"}],
  target = {kind = "event", definition = "events/network/network", activity = action, profiles = []},
} in
{
  format_version = 1,
  id = "ocsf.network_activity.geographic_coordinates",
  source = {
    version = "1.9.0", class = "network_activity", class_uid = 4001,
    nickel_sha256 = "b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee",
  },
  routes = [
    route 1 "connection_open", route 2 "connection_close",
    route 3 "connection_reset", route 4 "connection_fail",
    route 5 "connection_refuse", route 6 "traffic", route 7 "listen",
    {source_activities = [0,99], target = {kind = "record", definition = "records/unclassified"}},
  ],
  rules = [rule "src_endpoint" "source", rule "dst_endpoint" "destination"],
}
