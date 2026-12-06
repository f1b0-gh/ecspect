let base = import "before-device-inline-groups.ncl" in

base & {fields | force = (std.array.map (fun field =>
  field & {allowed_values | force = field.allowed_values @ ["reported_device_group","reported_device_pool"]}
) base.fields) @ [{path = "group.ecspect.context.host_observation_ref", type = "keyword"}]}

