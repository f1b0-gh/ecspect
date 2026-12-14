let body = (import "../../../library/requested-device/groups.ncl").pool_body in
{name = "managed_entity_result_group", instantiated_as = "group", within = ["managed_entity_source_context", "managed_user_result_parent"], roles = ["target"], state_graph = false,
 fields = std.array.map (fun leaf => {path = "event.ecspect.managed_entity.result.group.%{leaf}", type = if leaf == "desired_numeric_identifier" then "long" else "keyword"}) (std.record.fields body.fields),
}
