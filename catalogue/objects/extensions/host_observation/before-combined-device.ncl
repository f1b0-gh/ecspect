let base = import "before-device-inline-groups.ncl" in
base & {fields | force = base.fields @ [{"path"="ecspect.target.host_observation.reported_group_refs","type"="keyword"},{"path"="ecspect.target.host_observation.reported_pool_ref","type"="keyword"}]}
