let direct = import "direct-fields.ncl" in
std.record.remove "fields" direct & {
  fields = direct.fields @ [{"path"="ecspect.target.reported_record_module.function_invocation.error","type"="keyword"},{"path"="ecspect.target.reported_record_module.function_invocation.parameters.name","type"="keyword"},{"path"="ecspect.target.reported_record_module.function_invocation.parameters.post_value","type"="keyword"},{"path"="ecspect.target.reported_record_module.function_invocation.parameters.pre_value","type"="keyword"},{"path"="ecspect.target.reported_record_module.function_invocation.return_value","type"="keyword"}],
}
