{
  "name" = "traffic_observation",
  "instantiated_as" = "traffic_observation",
  "roles" = [
    "target"
  ],
  "fields" = [
    {
      "path" = "event.ecspect.traffic_observation.bytes_ref",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.traffic_observation.bytes_in_ref",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.traffic_observation.bytes_out_ref",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.traffic_observation.packets_ref",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.traffic_observation.packets_in_ref",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.traffic_observation.packets_out_ref",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.traffic_observation.bytes_missed",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.traffic_observation.chunks",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.traffic_observation.chunks_in",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.traffic_observation.chunks_out",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.traffic_observation.start_millis",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.traffic_observation.start_millis_datetime",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.traffic_observation.end_millis",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.traffic_observation.end_millis_datetime",
      "type" = "keyword"
    }
  ]
}
