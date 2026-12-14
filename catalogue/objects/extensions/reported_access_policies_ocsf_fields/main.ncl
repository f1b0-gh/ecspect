let direct = import "direct-fields.ncl" in
std.record.remove "fields" direct & {
  fields = direct.fields @ [{"path"="ecspect.target.reported_access_policies.group.desc","type"="keyword"},{"path"="ecspect.target.reported_access_policies.group.domain","type"="keyword"},{"path"="ecspect.target.reported_access_policies.group.name","type"="keyword"},{"path"="ecspect.target.reported_access_policies.group.privileges","type"="keyword"},{"path"="ecspect.target.reported_access_policies.group.type","type"="keyword"},{"path"="ecspect.target.reported_access_policies.group.uid","type"="keyword"},{"path"="ecspect.target.reported_access_policies.group.uid_alt","type"="keyword"},{"path"="ecspect.target.reported_access_policies.group.uid_numeric","type"="long"}],
}
