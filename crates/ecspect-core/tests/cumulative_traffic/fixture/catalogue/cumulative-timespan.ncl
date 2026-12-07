{
  "name" = "cumulative_traffic_timespan",
  "instantiated_as" = "timespan",
  "within" = [
    "cumulative_traffic_observation"
  ],
  "roles" = [
    "target"
  ],
  "fields" = [
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_milliseconds",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_seconds",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_seconds_decimal",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_minutes",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_minutes_decimal",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_hours",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_hours_decimal",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_days",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_days_decimal",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_weeks",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_weeks_decimal",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_months",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_months_decimal",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_years",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.duration_years_decimal",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.start_millis",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.start_millis_datetime",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.end_millis",
      "type" = "long"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.end_millis_datetime",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.span_type",
      "type" = "keyword",
      "allowed_values" = [
        "milliseconds",
        "seconds",
        "minutes",
        "hours",
        "days",
        "weeks",
        "months",
        "years",
        "interval"
      ]
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.span_type_label",
      "type" = "keyword"
    },
    {
      "path" = "event.ecspect.cumulative_traffic_observation.timespan.span_type_unmapped_code",
      "type" = "long"
    }
  ]
}
