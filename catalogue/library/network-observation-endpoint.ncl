# Experimental typed occurrence for a third-party endpoint reported by OCSF.
{
  definitions = [
    {path = "event.ecspect.network_observation.endpoint.ip", type = "ip",
     description = "IP address reported for the independent network observation endpoint."},
    {path = "event.ecspect.network_observation.endpoint.hostname", type = "keyword",
     description = "Host name reported for the independent network observation endpoint."},
    {path = "event.ecspect.network_observation.endpoint.port", type = "long",
     description = "Port reported for that observation endpoint."},
  ],
  fields = {
    "event.ecspect.network_observation.endpoint" = {
      cardinality = "scalar",
      fields = {
        ip = {cardinality = "scalar"},
        hostname = {cardinality = "scalar", min_length = 1},
        port = {cardinality = "scalar", minimum = 0, maximum = 65535},
      },
      any_of = [["ip"], ["hostname"]],
    },
  },
  presence = {
    "event.ecspect.network_observation.endpoint" = {
      fields = {
        "event.ecspect.network_observation.point" = {
          cardinality = "scalar", required = true, allowed_values = ["neither"],
        },
      },
    },
  },
}
