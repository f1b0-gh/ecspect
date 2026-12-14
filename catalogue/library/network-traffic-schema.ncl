{
  "fields" = {
    "event.ecspect.traffic_observation" = {
      "cardinality" = "array",
      "fields" = {
        "bytes_in_ref" = {
          "cardinality" = "scalar"
        },
        "bytes_missed" = {
          "cardinality" = "scalar",
          "minimum" = 0
        },
        "bytes_out_ref" = {
          "cardinality" = "scalar"
        },
        "bytes_ref" = {
          "cardinality" = "scalar"
        },
        "chunks" = {
          "cardinality" = "scalar",
          "minimum" = 0
        },
        "chunks_in" = {
          "cardinality" = "scalar",
          "minimum" = 0
        },
        "chunks_out" = {
          "cardinality" = "scalar",
          "minimum" = 0
        },
        "end_millis" = {
          "cardinality" = "scalar"
        },
        "end_millis_datetime" = {
          "cardinality" = "scalar"
        },
        "packets_in_ref" = {
          "cardinality" = "scalar"
        },
        "packets_out_ref" = {
          "cardinality" = "scalar"
        },
        "packets_ref" = {
          "cardinality" = "scalar"
        },
        "start_millis" = {
          "cardinality" = "scalar"
        },
        "start_millis_datetime" = {
          "cardinality" = "scalar"
        },
        "timespan" = {
          "any_of" = [["duration_milliseconds"], ["duration_days"], ["duration_hours"], ["duration_minutes"], ["duration_months"], ["duration_seconds"], ["duration_weeks"], ["duration_years"], ["end_millis"], ["start_millis"], ["duration_seconds_decimal"], ["duration_minutes_decimal"], ["duration_hours_decimal"], ["duration_days_decimal"], ["duration_weeks_decimal"], ["duration_months_decimal"], ["duration_years_decimal"]],
          "cardinality" = "scalar",
          "fields" = {
            "duration_days" = {
              "cardinality" = "scalar",
              "minimum" = 0
            },
            "duration_days_decimal" = {
              "cardinality" = "scalar",
              "lexical" = "nonnegative_integer_decimal",
              "max_length" = 128
            },
            "duration_hours" = {
              "cardinality" = "scalar",
              "minimum" = 0
            },
            "duration_hours_decimal" = {
              "cardinality" = "scalar",
              "lexical" = "nonnegative_integer_decimal",
              "max_length" = 128
            },
            "duration_milliseconds" = {
              "cardinality" = "scalar",
              "minimum" = 0
            },
            "duration_minutes" = {
              "cardinality" = "scalar",
              "minimum" = 0
            },
            "duration_minutes_decimal" = {
              "cardinality" = "scalar",
              "lexical" = "nonnegative_integer_decimal",
              "max_length" = 128
            },
            "duration_months" = {
              "cardinality" = "scalar",
              "minimum" = 0
            },
            "duration_months_decimal" = {
              "cardinality" = "scalar",
              "lexical" = "nonnegative_integer_decimal",
              "max_length" = 128
            },
            "duration_seconds" = {
              "cardinality" = "scalar",
              "minimum" = 0
            },
            "duration_seconds_decimal" = {
              "cardinality" = "scalar",
              "lexical" = "nonnegative_integer_decimal",
              "max_length" = 128
            },
            "duration_weeks" = {
              "cardinality" = "scalar",
              "minimum" = 0
            },
            "duration_weeks_decimal" = {
              "cardinality" = "scalar",
              "lexical" = "nonnegative_integer_decimal",
              "max_length" = 128
            },
            "duration_years" = {
              "cardinality" = "scalar",
              "minimum" = 0
            },
            "duration_years_decimal" = {
              "cardinality" = "scalar",
              "lexical" = "nonnegative_integer_decimal",
              "max_length" = 128
            },
            "end_millis" = {
              "cardinality" = "scalar"
            },
            "end_millis_datetime" = {
              "cardinality" = "scalar"
            },
            "span_type" = {
              "allowed_values" = ["milliseconds", "seconds", "minutes", "hours", "days", "weeks", "months", "years", "interval"],
              "cardinality" = "scalar"
            },
            "span_type_label" = {
              "cardinality" = "scalar"
            },
            "span_type_unmapped_code" = {
              "allowed_values" = [0, 99],
              "cardinality" = "scalar"
            },
            "start_millis" = {
              "cardinality" = "scalar"
            },
            "start_millis_datetime" = {
              "cardinality" = "scalar"
            }
          },
          "not_together" = [["span_type", "span_type_unmapped_code"], ["duration_seconds", "duration_seconds_decimal"], ["duration_minutes", "duration_minutes_decimal"], ["duration_hours", "duration_hours_decimal"], ["duration_days", "duration_days_decimal"], ["duration_weeks", "duration_weeks_decimal"], ["duration_months", "duration_months_decimal"], ["duration_years", "duration_years_decimal"]]
        }
      }
    },
    "ecspect.target.event.traffic_ref" = {
      "cardinality" = "scalar"
    },
    "network.bytes" = {
      "cardinality" = "scalar",
      "minimum" = 0
    },
    "network.packets" = {
      "cardinality" = "scalar",
      "minimum" = 0
    },
    "source.bytes" = {
      "cardinality" = "scalar",
      "minimum" = 0
    },
    "source.packets" = {
      "cardinality" = "scalar",
      "minimum" = 0
    },
    "destination.bytes" = {
      "cardinality" = "scalar",
      "minimum" = 0
    },
    "destination.packets" = {
      "cardinality" = "scalar",
      "minimum" = 0
    }
  },
  "record_references" = {
    "traffic_bytes" = {
      "source" = {
        "descend" = [{
          "field" = "bytes_ref"
        }],
        "root" = "event.ecspect.traffic_observation"
      },
      "target" = {
        "root" = "network.bytes",
        "value_type" = "number"
      }
    },
    "traffic_bytes_in" = {
      "source" = {
        "descend" = [{
          "field" = "bytes_in_ref"
        }],
        "root" = "event.ecspect.traffic_observation"
      },
      "target" = {
        "root" = "destination.bytes",
        "value_type" = "number"
      }
    },
    "traffic_bytes_out" = {
      "source" = {
        "descend" = [{
          "field" = "bytes_out_ref"
        }],
        "root" = "event.ecspect.traffic_observation"
      },
      "target" = {
        "root" = "source.bytes",
        "value_type" = "number"
      }
    },
    "traffic_owner" = {
      "source" = "ecspect.target.event.traffic_ref",
      "target" = "event.ecspect.traffic_observation"
    },
    "traffic_packets" = {
      "source" = {
        "descend" = [{
          "field" = "packets_ref"
        }],
        "root" = "event.ecspect.traffic_observation"
      },
      "target" = {
        "root" = "network.packets",
        "value_type" = "number"
      }
    },
    "traffic_packets_in" = {
      "source" = {
        "descend" = [{
          "field" = "packets_in_ref"
        }],
        "root" = "event.ecspect.traffic_observation"
      },
      "target" = {
        "root" = "destination.packets",
        "value_type" = "number"
      }
    },
    "traffic_packets_out" = {
      "source" = {
        "descend" = [{
          "field" = "packets_out_ref"
        }],
        "root" = "event.ecspect.traffic_observation"
      },
      "target" = {
        "root" = "source.packets",
        "value_type" = "number"
      }
    }
  }
}
