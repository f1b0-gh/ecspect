let body = (import "../../../library/requested-device/organization.ncl").body in
{name = "managed_entity_result_organization", instantiated_as = "organization", within = ["managed_entity_source_context", "managed_user_result_parent"], roles = ["target"], state_graph = false,
 fields = std.array.map (fun leaf => {path = "event.ecspect.managed_entity.result.organization.%{leaf}", type = if leaf == "desired_numeric_uid" then "long" else "keyword"}) (std.record.fields body.fields),
}
