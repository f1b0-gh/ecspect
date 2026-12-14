let direct = import "direct-fields.ncl" in
std.record.remove "fields" direct & {
  fields = direct.fields @ [{"path"="ecspect.target.reported_record_table.groups.desc","type"="keyword"},{"path"="ecspect.target.reported_record_table.groups.domain","type"="keyword"},{"path"="ecspect.target.reported_record_table.groups.name","type"="keyword"},{"path"="ecspect.target.reported_record_table.groups.privileges","type"="keyword"},{"path"="ecspect.target.reported_record_table.groups.type","type"="keyword"},{"path"="ecspect.target.reported_record_table.groups.uid","type"="keyword"},{"path"="ecspect.target.reported_record_table.groups.uid_alt","type"="keyword"},{"path"="ecspect.target.reported_record_table.groups.uid_numeric","type"="long"}],
}
