let records = {
  "id" = "traffic_observation",
  "source_array" = false,
  "source_object" = "network_traffic",
  "target_collection" = "event.ecspect.traffic_observation",
  "event_reference" = "ecspect.target.event.traffic_ref",
  "event_binding" = "traffic_owner",
  "companions" = [],
  "fields" = [{
    "source" = "bytes",
    "target" = "bytes_ref",
    "encoding" = "nonnegative_long",
    "carrier" = "network.bytes",
    "binding" = "traffic_bytes",
    "carrier_shape" = "scalar"
  }, {
    "source" = "bytes_in",
    "target" = "bytes_in_ref",
    "encoding" = "nonnegative_long",
    "carrier" = "destination.bytes",
    "binding" = "traffic_bytes_in",
    "carrier_shape" = "scalar"
  }, {
    "source" = "bytes_out",
    "target" = "bytes_out_ref",
    "encoding" = "nonnegative_long",
    "carrier" = "source.bytes",
    "binding" = "traffic_bytes_out",
    "carrier_shape" = "scalar"
  }, {
    "source" = "packets",
    "target" = "packets_ref",
    "encoding" = "nonnegative_long",
    "carrier" = "network.packets",
    "binding" = "traffic_packets",
    "carrier_shape" = "scalar"
  }, {
    "source" = "packets_in",
    "target" = "packets_in_ref",
    "encoding" = "nonnegative_long",
    "carrier" = "destination.packets",
    "binding" = "traffic_packets_in",
    "carrier_shape" = "scalar"
  }, {
    "source" = "packets_out",
    "target" = "packets_out_ref",
    "encoding" = "nonnegative_long",
    "carrier" = "source.packets",
    "binding" = "traffic_packets_out",
    "carrier_shape" = "scalar"
  }, {
    "source" = "bytes_missed",
    "target" = "bytes_missed",
    "encoding" = "nonnegative_long"
  }, {
    "source" = "chunks",
    "target" = "chunks",
    "encoding" = "nonnegative_long"
  }, {
    "source" = "chunks_in",
    "target" = "chunks_in",
    "encoding" = "nonnegative_long"
  }, {
    "source" = "chunks_out",
    "target" = "chunks_out",
    "encoding" = "nonnegative_long"
  }],
  "timestamps" = [{
    "source_field" = "start_time",
    "source_datetime_field" = "start_time_dt",
    "target_millis" = "start_millis",
    "target_datetime" = "start_millis_datetime"
  }, {
    "source_field" = "end_time",
    "source_datetime_field" = "end_time_dt",
    "target_millis" = "end_millis",
    "target_datetime" = "end_millis_datetime"
  }],
  "children" = [{
    "source" = "timespan",
    "target" = "timespan",
    "source_object" = "timespan",
    "array" = false,
    "fields" = [{
      "source" = "duration",
      "target" = "duration_milliseconds",
      "encoding" = "nonnegative_long"
    }],
    "integers" = [{
      "source" = "duration_secs",
      "target" = "duration_seconds",
      "decimal" = {
        "target" = "duration_seconds_decimal",
        "max_bytes" = 128
      }
    }, {
      "source" = "duration_mins",
      "target" = "duration_minutes",
      "decimal" = {
        "target" = "duration_minutes_decimal",
        "max_bytes" = 128
      }
    }, {
      "source" = "duration_hours",
      "target" = "duration_hours",
      "decimal" = {
        "target" = "duration_hours_decimal",
        "max_bytes" = 128
      }
    }, {
      "source" = "duration_days",
      "target" = "duration_days",
      "decimal" = {
        "target" = "duration_days_decimal",
        "max_bytes" = 128
      }
    }, {
      "source" = "duration_weeks",
      "target" = "duration_weeks",
      "decimal" = {
        "target" = "duration_weeks_decimal",
        "max_bytes" = 128
      }
    }, {
      "source" = "duration_months",
      "target" = "duration_months",
      "decimal" = {
        "target" = "duration_months_decimal",
        "max_bytes" = 128
      }
    }, {
      "source" = "duration_years",
      "target" = "duration_years",
      "decimal" = {
        "target" = "duration_years_decimal",
        "max_bytes" = 128
      }
    }],
    "timestamps" = [{
      "source_field" = "start_time",
      "source_datetime_field" = "start_time_dt",
      "target_millis" = "start_millis",
      "target_datetime" = "start_millis_datetime"
    }, {
      "source_field" = "end_time",
      "source_datetime_field" = "end_time_dt",
      "target_millis" = "end_millis",
      "target_datetime" = "end_millis_datetime"
    }],
    "children" = [],
    "enumerations" = [{
      "source_field" = "type_id",
      "source_label_field" = "type",
      "target_path" = "event.ecspect.traffic_observation.timespan.span_type",
      "target_label_path" = "event.ecspect.traffic_observation.timespan.span_type_label",
      "target_unmapped_path" = "event.ecspect.traffic_observation.timespan.span_type_unmapped_code",
      "target_object" = "objects/extensions/traffic_timespan",
      "known_values" = [{
        "source_id" = 1,
        "target_value" = "milliseconds"
      }, {
        "source_id" = 2,
        "target_value" = "seconds"
      }, {
        "source_id" = 3,
        "target_value" = "minutes"
      }, {
        "source_id" = 4,
        "target_value" = "hours"
      }, {
        "source_id" = 5,
        "target_value" = "days"
      }, {
        "source_id" = 6,
        "target_value" = "weeks"
      }, {
        "source_id" = 7,
        "target_value" = "months"
      }, {
        "source_id" = 8,
        "target_value" = "years"
      }, {
        "source_id" = 9,
        "target_value" = "interval"
      }],
      "require_other_label" = true,
      "meaning" = "Preserve the reported timespan unit or interval type. No duration scaling, absent values or time boundary is inferred."
    }]
  }]
}
 in
(std.record.remove "children" records) & {
  children = std.array.map (fun child =>
    if child.source_object == "timespan" then
      child & {advisories = import "network-traffic-advisories.ncl"}
    else child
  ) records.children,
}
