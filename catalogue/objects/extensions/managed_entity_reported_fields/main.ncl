let previous = (

let project = import "../../../library/reported-managed-entity-schema.ncl" in
project.object

) in
std.record.remove "instantiated_as" previous & {instantiated_as = "managed_entity"}
