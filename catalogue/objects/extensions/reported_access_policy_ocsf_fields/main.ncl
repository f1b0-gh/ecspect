let direct = import "direct-fields.ncl" in
std.record.remove "fields" direct & {
  fields = direct.fields @ [{"path"="ecspect.target.reported_access_policy.group.desc","type"="keyword"},{"path"="ecspect.target.reported_access_policy.group.domain","type"="keyword"},{"path"="ecspect.target.reported_access_policy.group.name","type"="keyword"},{"path"="ecspect.target.reported_access_policy.group.privileges","type"="keyword"},{"path"="ecspect.target.reported_access_policy.group.type","type"="keyword"},{"path"="ecspect.target.reported_access_policy.group.uid","type"="keyword"},{"path"="ecspect.target.reported_access_policy.group.uid_alt","type"="keyword"},{"path"="ecspect.target.reported_access_policy.group.uid_numeric","type"="long"}],
}
