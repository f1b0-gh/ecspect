let ownership = import "detection_finding_observation_counts.ncl" in
let pattern_rules = import "finding-anomaly-pattern-fields.ncl" in
let timespan_rules = import "finding-anomaly-timespan-fields.ncl" in
{
  format_version = ownership.format_version,
  id = "ocsf.detection_finding.reported_anomaly_analysis",
  source = ownership.source,
  routes = ownership.routes,
  rules = [],
  fresh_records = {
    id = "reported_finding_anomaly_analysis",
    meaning = "Append each independently reported analysis to its identified Finding, retaining target, anomaly, baseline, observation and timespan occurrence ancestry.",
    records = {
      reported_finding_anomaly_analysis = {
        patterns = pattern_rules,
        timespan = timespan_rules,
        ownership = {
          source_identity = "finding_info.uid",
          native_identity = "entity.id",
          native_role = "entity.sub_type",
          binding = "anomaly_analysis_finding",
          native_reference = "event.ecspect.anomaly_analysis.finding_ref",
        },
      },
    },
  },
}
