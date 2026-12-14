{
  "name" = "cumulative_traffic_observation",
  "instantiated_as" = "cumulative_traffic_observation",
  "roles" = [
    "target"
  ],
  "fields" = [
    {
      "path" = "event.ecspect.cumulative_traffic_observation.bytes_missed",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.chunks",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.chunks_in",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.chunks_out",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.start_millis",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.start_millis_datetime",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.end_millis",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.end_millis_datetime",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.network.bytes",
      "type" = "long",
      "ecs_reuse" = "network.bytes"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.source.bytes",
      "type" = "long",
      "ecs_reuse" = "source.bytes"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.destination.bytes",
      "type" = "long",
      "ecs_reuse" = "destination.bytes"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.network.packets",
      "type" = "long",
      "ecs_reuse" = "network.packets"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.source.packets",
      "type" = "long",
      "ecs_reuse" = "source.packets"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.destination.packets",
      "type" = "long",
      "ecs_reuse" = "destination.packets"
    }
  ]
}
