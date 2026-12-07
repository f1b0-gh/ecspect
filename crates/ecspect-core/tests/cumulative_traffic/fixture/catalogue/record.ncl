{
  "record" = "unclassified",
  "schema" = {
    "format_version" = 1,
    "fields" = {
      "event.ecspect.traffic_observation" = {
        "cardinality" = "array",
        "fields" = {
          "bytes_ref" = {
            "cardinality" = "scalar"
          },
          "bytes_in_ref" = {
            "cardinality" = "scalar"
          },
          "bytes_out_ref" = {
            "cardinality" = "scalar"
          },
          "packets_ref" = {
            "cardinality" = "scalar"
          },
          "packets_in_ref" = {
            "cardinality" = "scalar"
          },
          "packets_out_ref" = {
            "cardinality" = "scalar"
          },
          "bytes_missed" = {
            "cardinality" = "scalar",
            "minimum" = 0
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
          "start_millis" = {
            "cardinality" = "scalar"
          },
          "start_millis_datetime" = {
            "cardinality" = "scalar"
          },
          "end_millis" = {
            "cardinality" = "scalar"
          },
          "end_millis_datetime" = {
            "cardinality" = "scalar"
          },
          "timespan" = {
            "cardinality" = "scalar",
            "fields" = {
              "duration_milliseconds" = {
                "cardinality" = "scalar",
                "minimum" = 0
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
              "duration_minutes" = {
                "cardinality" = "scalar",
                "minimum" = 0
              },
              "duration_minutes_decimal" = {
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
              "duration_days" = {
                "cardinality" = "scalar",
                "minimum" = 0
              },
              "duration_days_decimal" = {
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
              "duration_months" = {
                "cardinality" = "scalar",
                "minimum" = 0
              },
              "duration_months_decimal" = {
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
              "start_millis" = {
                "cardinality" = "scalar"
              },
              "start_millis_datetime" = {
                "cardinality" = "scalar"
              },
              "end_millis" = {
                "cardinality" = "scalar"
              },
              "end_millis_datetime" = {
                "cardinality" = "scalar"
              },
              "span_type" = {
                "cardinality" = "scalar",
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
              "span_type_label" = {
                "cardinality" = "scalar"
              },
              "span_type_unmapped_code" = {
                "cardinality" = "scalar",
                "allowed_values" = [
                  0,
                  99
                ]
              }
            },
            "any_of" = [
              [
                "duration_milliseconds"
              ],
              [
                "duration_days"
              ],
              [
                "duration_hours"
              ],
              [
                "duration_minutes"
              ],
              [
                "duration_months"
              ],
              [
                "duration_seconds"
              ],
              [
                "duration_weeks"
              ],
              [
                "duration_years"
              ],
              [
                "end_millis"
              ],
              [
                "start_millis"
              ],
              [
                "duration_seconds_decimal"
              ],
              [
                "duration_minutes_decimal"
              ],
              [
                "duration_hours_decimal"
              ],
              [
                "duration_days_decimal"
              ],
              [
                "duration_weeks_decimal"
              ],
              [
                "duration_months_decimal"
              ],
              [
                "duration_years_decimal"
              ]
            ],
            "not_together" = [
              [
                "span_type",
                "span_type_unmapped_code"
              ],
              [
                "duration_seconds",
                "duration_seconds_decimal"
              ],
              [
                "duration_minutes",
                "duration_minutes_decimal"
              ],
              [
                "duration_hours",
                "duration_hours_decimal"
              ],
              [
                "duration_days",
                "duration_days_decimal"
              ],
              [
                "duration_weeks",
                "duration_weeks_decimal"
              ],
              [
                "duration_months",
                "duration_months_decimal"
              ],
              [
                "duration_years",
                "duration_years_decimal"
              ]
            ]
          }
        }
      },
      "event.reference" = {
        "cardinality" = "scalar"
      },
      "network" = {
        "cardinality" = "scalar",
        "fields" = {
          "bytes" = {
            "cardinality" = "scalar",
            "minimum" = 0
          },
          "packets" = {
            "cardinality" = "scalar",
            "minimum" = 0
          }
        }
      },
      "source" = {
        "cardinality" = "scalar",
        "fields" = {
          "ip" = {
            "cardinality" = "scalar"
          },
          "bytes" = {
            "cardinality" = "scalar",
            "minimum" = 0
          },
          "packets" = {
            "cardinality" = "scalar",
            "minimum" = 0
          }
        },
        "any_of" = [
          [
            "ip"
          ]
        ]
      },
      "destination" = {
        "cardinality" = "scalar",
        "fields" = {
          "ip" = {
            "cardinality" = "scalar"
          },
          "bytes" = {
            "cardinality" = "scalar",
            "minimum" = 0
          },
          "packets" = {
            "cardinality" = "scalar",
            "minimum" = 0
          }
        },
        "any_of" = [
          [
            "ip"
          ]
        ]
      },
      "event.ecspect.cumulative_traffic_observation" = {
        "cardinality" = "array",
        "fields" = {
          "bytes_missed" = {
            "cardinality" = "scalar",
            "minimum" = 0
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
          "start_millis" = {
            "cardinality" = "scalar"
          },
          "start_millis_datetime" = {
            "cardinality" = "scalar"
          },
          "end_millis" = {
            "cardinality" = "scalar"
          },
          "end_millis_datetime" = {
            "cardinality" = "scalar"
          },
          "timespan" = {
            "cardinality" = "scalar",
            "fields" = {
              "duration_milliseconds" = {
                "cardinality" = "scalar",
                "minimum" = 0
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
              "duration_minutes" = {
                "cardinality" = "scalar",
                "minimum" = 0
              },
              "duration_minutes_decimal" = {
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
              "duration_days" = {
                "cardinality" = "scalar",
                "minimum" = 0
              },
              "duration_days_decimal" = {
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
              "duration_months" = {
                "cardinality" = "scalar",
                "minimum" = 0
              },
              "duration_months_decimal" = {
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
              "start_millis" = {
                "cardinality" = "scalar"
              },
              "start_millis_datetime" = {
                "cardinality" = "scalar"
              },
              "end_millis" = {
                "cardinality" = "scalar"
              },
              "end_millis_datetime" = {
                "cardinality" = "scalar"
              },
              "span_type" = {
                "cardinality" = "scalar",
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
              "span_type_label" = {
                "cardinality" = "scalar"
              },
              "span_type_unmapped_code" = {
                "cardinality" = "scalar",
                "allowed_values" = [
                  0,
                  99
                ]
              }
            },
            "any_of" = [
              [
                "duration_milliseconds"
              ],
              [
                "duration_days"
              ],
              [
                "duration_hours"
              ],
              [
                "duration_minutes"
              ],
              [
                "duration_months"
              ],
              [
                "duration_seconds"
              ],
              [
                "duration_weeks"
              ],
              [
                "duration_years"
              ],
              [
                "end_millis"
              ],
              [
                "start_millis"
              ],
              [
                "duration_seconds_decimal"
              ],
              [
                "duration_minutes_decimal"
              ],
              [
                "duration_hours_decimal"
              ],
              [
                "duration_days_decimal"
              ],
              [
                "duration_weeks_decimal"
              ],
              [
                "duration_months_decimal"
              ],
              [
                "duration_years_decimal"
              ]
            ],
            "not_together" = [
              [
                "span_type",
                "span_type_unmapped_code"
              ],
              [
                "duration_seconds",
                "duration_seconds_decimal"
              ],
              [
                "duration_minutes",
                "duration_minutes_decimal"
              ],
              [
                "duration_hours",
                "duration_hours_decimal"
              ],
              [
                "duration_days",
                "duration_days_decimal"
              ],
              [
                "duration_weeks",
                "duration_weeks_decimal"
              ],
              [
                "duration_months",
                "duration_months_decimal"
              ],
              [
                "duration_years",
                "duration_years_decimal"
              ]
            ]
          },
          "network" = {
            "cardinality" = "scalar",
            "fields" = {
              "bytes" = {
                "cardinality" = "scalar",
                "minimum" = 0
              },
              "packets" = {
                "cardinality" = "scalar",
                "minimum" = 0
              }
            }
          },
          "source" = {
            "cardinality" = "scalar",
            "fields" = {
              "bytes" = {
                "cardinality" = "scalar",
                "minimum" = 0
              },
              "packets" = {
                "cardinality" = "scalar",
                "minimum" = 0
              }
            }
          },
          "destination" = {
            "cardinality" = "scalar",
            "fields" = {
              "bytes" = {
                "cardinality" = "scalar",
                "minimum" = 0
              },
              "packets" = {
                "cardinality" = "scalar",
                "minimum" = 0
              }
            }
          }
        }
      },
      "ecspect.target.event.cumulative_traffic_ref" = {
        "cardinality" = "scalar"
      },
      "event.ecspect.related_event" = {
        "cardinality" = "array",
        "fields" = {
          "cumulative_traffic_ref" = {
            "cardinality" = "scalar",
            "required" = true
          }
        }
      }
    },
    "record_references" = {
      "traffic_bytes" = {
        "source" = {
          "root" = "event.ecspect.traffic_observation",
          "descend" = [
            {
              "field" = "bytes_ref"
            }
          ]
        },
        "target" = {
          "root" = "network.bytes",
          "value_type" = "number"
        }
      },
      "traffic_bytes_in" = {
        "source" = {
          "root" = "event.ecspect.traffic_observation",
          "descend" = [
            {
              "field" = "bytes_in_ref"
            }
          ]
        },
        "target" = {
          "root" = "destination.bytes",
          "value_type" = "number"
        }
      },
      "traffic_bytes_out" = {
        "source" = {
          "root" = "event.ecspect.traffic_observation",
          "descend" = [
            {
              "field" = "bytes_out_ref"
            }
          ]
        },
        "target" = {
          "root" = "source.bytes",
          "value_type" = "number"
        }
      },
      "traffic_packets" = {
        "source" = {
          "root" = "event.ecspect.traffic_observation",
          "descend" = [
            {
              "field" = "packets_ref"
            }
          ]
        },
        "target" = {
          "root" = "network.packets",
          "value_type" = "number"
        }
      },
      "traffic_packets_in" = {
        "source" = {
          "root" = "event.ecspect.traffic_observation",
          "descend" = [
            {
              "field" = "packets_in_ref"
            }
          ]
        },
        "target" = {
          "root" = "destination.packets",
          "value_type" = "number"
        }
      },
      "traffic_packets_out" = {
        "source" = {
          "root" = "event.ecspect.traffic_observation",
          "descend" = [
            {
              "field" = "packets_out_ref"
            }
          ]
        },
        "target" = {
          "root" = "source.packets",
          "value_type" = "number"
        }
      },
      "traffic_owner" = {
        "source" = "event.reference",
        "target" = "event.ecspect.traffic_observation"
      },
      "cumulative_traffic_owner" = {
        "source" = "ecspect.target.event.cumulative_traffic_ref",
        "target" = "event.ecspect.cumulative_traffic_observation"
      },
      "related_cumulative_traffic_owner" = {
        "source" = {
          "root" = "event.ecspect.related_event",
          "descend" = [
            {
              "field" = "cumulative_traffic_ref"
            }
          ]
        },
        "target" = "event.ecspect.cumulative_traffic_observation"
      }
    }
  }
}
