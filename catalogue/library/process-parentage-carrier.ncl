# Project ordered source observations under the scalar Process owner.
let prefix = "process.ecspect" in
let ancestors = "%{prefix}.ancestors" in
let scalar = {cardinality = "scalar"} in
let members = [
  {source = "cmd_line", target = "command_line", kind = "wildcard", ecs = "process.command_line", rule = scalar, qualifies = true},
  {source = "cpid", target = "cpid", kind = "keyword", rule = scalar & {lexical = "uuid"}, qualifies = true},
  {source = "created_time", target = "start_epoch_ms", kind = "long", rule = scalar, qualifies = false},
  {source = "created_time_dt", target = "start_reported", kind = "keyword", rule = scalar & {lexical = "ocsf_datetime"}, qualifies = false},
  {source = "name", target = "name", kind = "keyword", ecs = "process.name", rule = scalar, qualifies = true},
  {source = "path", target = "executable", kind = "keyword", ecs = "process.executable", rule = scalar, qualifies = true},
  {source = "pid", target = "pid_decimal", kind = "keyword", rule = scalar & {lexical = "integer_decimal"}, qualifies = true},
  {source = "uid", target = "uid", kind = "keyword", rule = scalar, qualifies = true},
  {source = "uid_numeric", target = "uid_numeric", kind = "long", rule = scalar, qualifies = false},
] in
let reused_members = std.array.filter (fun member => std.record.has_field "ecs" member) members in
{
  extensions = {
    process_parentage = {
      name = "process_parentage",
      instantiated_as = "parentage",
      roles = ["target"],
      fields = [{
        path = "%{prefix}.parentage.lineage_paths",
        type = "keyword",
        description = "Ordered executable paths reported through the legacy process lineage attribute.",
      }],
    },
    process_reported_ancestor = {
      name = "process_reported_ancestor",
      instantiated_as = "ancestors",
      roles = ["target"],
      fields = std.array.map (fun member => {
        path = "%{ancestors}.%{member.target}",
        type = member.kind,
      } & (if std.record.has_field "ecs" member then {
        ecs_reuse = member.ecs,
        substring_searchable = member.kind == "wildcard",
      } else {})) members,
    },
  },
  owner_fields = {
    "ecspect.ancestors" = {
      cardinality = "array",
      fields = std.record.from_array (std.array.map (fun member => {field = member.target, value = member.rule}) members),
      any_of = std.array.map (fun member => [member.target]) (std.array.filter (fun member => member.qualifies) members),
    },
    "ecspect.parentage.lineage_paths" = {cardinality = "array"},
  },
  ecs_reuse = std.record.from_array (std.array.map (fun member => {
    field = "%{ancestors}.%{member.target}",
    value = {source = member.ecs, entity = "ancestors", role = "target"},
  }) reused_members),
  ancestry_members = members,
}
