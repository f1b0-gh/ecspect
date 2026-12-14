let direct = import "direct-fields.ncl" in
std.record.remove "fields" direct & {
  fields = direct.fields @ [{"path"="ecspect.target.reported_observation_identity_activity_metrics.programmatic_credentials.last_used_time","type"="long"},{"path"="ecspect.target.reported_observation_identity_activity_metrics.programmatic_credentials.last_used_time_dt","type"="keyword"},{"path"="ecspect.target.reported_observation_identity_activity_metrics.programmatic_credentials.type","type"="keyword"},{"path"="ecspect.target.reported_observation_identity_activity_metrics.programmatic_credentials.uid","type"="keyword"}],
}
