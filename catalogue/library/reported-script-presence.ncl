# The event validates the same type alternatives once the script owner exists.
fun event =>
let previous = event.schema in
let owner = "ecspect.target.script" in
let dependencies = previous.dependent_any_of in
(std.record.remove "schema" event) & {
  schema = (std.record.remove "any_of" (std.record.remove "dependent_any_of" previous)) & {
    any_of = [[owner]],
    dependent_any_of = dependencies & {"%{owner}" = previous.any_of},
  },
}
