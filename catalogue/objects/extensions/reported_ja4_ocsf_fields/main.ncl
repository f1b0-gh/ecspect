{"name"="reported_ja4_ocsf_fields","instantiated_as"="reported_ja4","roles"=["target"],"state_graph"=false} & {
  fields = []
    @ (std.array.filter (fun field => std.array.elem field.path ["ecspect.target.reported_ja4.section_a","ecspect.target.reported_ja4.section_b","ecspect.target.reported_ja4.section_c","ecspect.target.reported_ja4.section_d","ecspect.target.reported_ja4.type","ecspect.target.reported_ja4.type_id","ecspect.target.reported_ja4.value"]) (import "../ja4_fingerprint/source.ncl").fields),
}
