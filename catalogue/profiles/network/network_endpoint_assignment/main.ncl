{
  name = "network_endpoint_assignment",
  classes = ["network"],
  requirements = { format_version = 1, domain = "network" },
  schema = { format_version = 1 } & (import "../../../library/network-endpoint-assignment-schema.ncl"),
}
