let traffic = import "network-traffic-schema.ncl" in
fun required_domain native_classes => {
  name = "network_traffic", classes = native_classes,
  requirements = {domain = required_domain, format_version = 1},
  schema = {format_version = 1, record_references = traffic.record_references,
    fields = traffic.fields & {
      "event.action" = {cardinality = "scalar"},
      "network.protocol" = {cardinality = "scalar"},
    },
  },
}
