# Anomaly and baseline share fields but retain different occurrence owners.
let direct_text = {
  observation_parameter = "parameter_label",
  observation_type = "analysis_method",
  observed_pattern = "pattern_label",
} in
let pattern = fun object_name => {
  source_object = object_name,
  text = direct_text,
  observations = {
    source_object = "observation",
    value = "observed_value",
    count = {
      signed_long = "observation_count",
      exact_decimal = "observation_count_decimal",
    },
  },
} in
{
  source = "anomaly_analyses",
  target = "event.ecspect.anomaly_analysis",
  patterns = {
    anomalies = pattern "anomaly",
    baselines = pattern "baseline",
  },
}
