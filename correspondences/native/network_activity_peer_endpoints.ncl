{
  format_version = 1,
  id = "ocsf.network_activity.peer_endpoints",
  source = {
    class = "network_activity",
    class_uid = 4001,
    version = "1.9.0",
    nickel_sha256 = "b1e0489d62f69d301f52844d440a9d3f3af16a19610475fe6f2d99636fb236ee",
  },
  routes = import "library/network-activity-peer-routes.ncl",
  rules = [],
  peer_records = {
    id = "peer_endpoints",
    fields = ["src_endpoint", "dst_endpoint"],
    meaning = "Preserve the producer's source and destination roles separately. The existing peer projector binds each scalar owner using a parsed IP or exact hostname and retains optional exact port. It preserves lexical context, reports unsupported members, and creates distinct occurrence references even when peer IP values match. Endpoint assignment and network protocol require independent observations.",
  },
}
