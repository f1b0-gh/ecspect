# Authoring-parameter contracts, not a replacement for the Rust ECS resolver.
# The evaluator supplies types and role paths from pinned, trusted inputs.
let has_type = fun types expected path =>
  std.is_string path
  && std.record.has_field path types
  && std.record.get path types == expected
in
{
  ecs_field = fun types => std.contract.from_predicate (fun path =>
    std.is_string path && std.record.has_field path types),

  ecs_field_of_type = fun types expected =>
    std.contract.from_predicate (has_type types expected),

  role_field_of_type = fun types approved role expected =>
    std.contract.from_predicate (fun path =>
      has_type types expected path
      && std.record.has_field role approved
      && std.array.elem path (std.record.get role approved)),
}
