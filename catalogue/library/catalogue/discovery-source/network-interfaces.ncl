# The root list selects ordered occurrences independently of optional device data.
let c = import "../../composition.ncl" in
{
  select = fun body =>
    let targets = body.fields."entity.target" in
    (std.record.remove "fields" (std.record.remove "not_together" (std.record.remove "record_references" body))) & {
      fields = (std.record.remove "entity.target" body.fields) & {
        "entity.target" = std.record.remove "required" (std.record.remove "presence" targets),
        "ecspect.target.query.network_interface_refs" = {cardinality = "array", required = true, min_items = 0},
      },
      not_together = body.not_together @ [["ecspect.target.query.network_interface_refs", "ecspect.target.context.entity_subject_presence"]],
      record_references = c.fields {
        retained = body.record_references,
        source_interfaces = {discovery_root_network_interfaces = {
          source = "ecspect.target.query.network_interface_refs",
          target = {root = "entity.target", variant = "network_interface"},
        }},
      },
    },
}
