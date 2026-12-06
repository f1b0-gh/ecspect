# Keep ownership evidence separate from the native Orchestrator fields.
let container_root = "ecspect.target.container_observation" in
let witness_root = "ecspect.target.proxy_orchestrator_observation" in
let to_witness = "proxy_orchestrator_ref" in
let scalar = {cardinality = "scalar"} in
let required = scalar & {required = true} in
let container_row = {root = container_root} in
let witness_row = {root = witness_root} in
let orchestrator_row = {root = "orchestrator"} in
let leaf = fun field_path => witness_row & {descend = [{field = field_path}]} in
let owned_field = fun target => {
  kind = "source_ancestor_reference", depth = 0, field = "native_ref", target_field = target,
} in
{
  schema = fun schema =>
    let rows = std.record.get container_root schema.fields in
    (std.record.remove "fields" (std.record.remove "record_references" schema)) & {
      fields = (std.record.remove container_root schema.fields) & {
        "%{container_root}" = (std.record.remove "fields" rows) & {
          fields = rows.fields & {"%{to_witness}" = scalar},
        },
        "%{witness_root}" = {
          cardinality = "array",
          fields = {container_ref = required, native_ref = required, type_ref = scalar, execution_unit_ref = scalar},
          any_of = [["type_ref"], ["execution_unit_ref"]],
        },
      },
      record_references = schema.record_references & {
        proxy_container_orchestrator = {
          source = container_row & {descend = [{field = to_witness}]},
          target = witness_row,
          within = {kind = "target_reference", field = "container_ref"},
        },
        proxy_orchestrator_container = {
          source = leaf "container_ref",
          target = container_row,
          within = {kind = "target_reference", field = to_witness},
        },
        proxy_container_native_orchestrator = {source = leaf "native_ref", target = orchestrator_row},
        proxy_container_orchestrator_type = {
          source = leaf "type_ref",
          target = orchestrator_row & {descend = [{field = "type"}], value_type = "string"},
          within = owned_field "type",
        },
        proxy_container_execution_unit = {
          source = leaf "execution_unit_ref",
          target = orchestrator_row & {descend = [{field = "resource"}, {field = "id"}],
            value_type = "string", predicates = {lexical = "uuid"}},
          within = owned_field "resource.id",
        },
      },
    },
  container_authority = fun definition =>
    (std.record.remove "fields" definition) & {fields = definition.fields @ [
      {path = "%{container_root}.%{to_witness}", type = "keyword",
        description = "Pointer to the Orchestrator observation for this Proxy container."},
    ]},
  orchestrator_authority = {
    name = "proxy_orchestrator_observation",
    instantiated_as = "proxy_orchestrator_observation",
    roles = ["target"],
    state_graph = false,
    fields = std.array.map (fun member => {path = "%{witness_root}.%{member}", type = "keyword"})
      ["container_ref", "native_ref", "type_ref", "execution_unit_ref"],
  },
}
