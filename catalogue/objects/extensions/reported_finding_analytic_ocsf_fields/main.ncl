let direct = import "direct-fields.ncl" in
std.record.remove "fields" direct & {
  fields = direct.fields @ [{"path"="ecspect.target.reported_finding_analytic.sensor_info_list.name","type"="keyword"},{"path"="ecspect.target.reported_finding_analytic.sensor_info_list.sensor_layer","type"="keyword"},{"path"="ecspect.target.reported_finding_analytic.sensor_info_list.sensor_layer_id","type"="long"},{"path"="ecspect.target.reported_finding_analytic.sensor_info_list.uid","type"="keyword"},{"path"="ecspect.target.reported_finding_analytic.sensor_info_list.uid_numeric","type"="long"}],
}
