let graph_contract = import "finding-attack-graph-correspondences.ncl" in
let native_route = import "finding-primary-native-route.ncl" in
fun finding => {
  format_version = finding.format_version,
  id = "ocsf.%{finding.source.class}.reported_finding_attack_graph",
  source = finding.source,
  routes = std.array.map native_route finding.routes,
  rules = [],
  fresh_records = {
    id = "reported_finding_attack_graph",
    meaning = "Preserve the attack graph reported for the selected primary Finding, with each edge resolved within its own ordered node list.",
    records = { reported_finding_attack_graph = graph_contract },
  },
}
