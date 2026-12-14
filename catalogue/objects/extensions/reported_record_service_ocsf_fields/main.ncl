let direct = import "direct-fields.ncl" in
std.record.remove "fields" direct & {
  fields = direct.fields @ [{"path"="ecspect.target.reported_record_service.tags.name","type"="keyword"},{"path"="ecspect.target.reported_record_service.tags.value","type"="keyword"},{"path"="ecspect.target.reported_record_service.tags.values","type"="keyword"}],
}
