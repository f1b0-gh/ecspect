{"name"="reported_delegation_ocsf_fields","instantiated_as"="reported_delegation","roles"=["target"],"state_graph"=false} & {
  fields = []
    @ (std.array.filter (fun field => std.array.elem field.path ["ecspect.target.reported_delegation.created_time","ecspect.target.reported_delegation.created_time_dt","ecspect.target.reported_delegation.issuer_uid","ecspect.target.reported_delegation.parent_uid","ecspect.target.reported_delegation.uid"]) (import "../delegation_context/source.ncl").fields),
}
