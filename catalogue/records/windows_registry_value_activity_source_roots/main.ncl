let base = import "../../records/unclassified/main.ncl" in
let native = import "../../events/endpoint/registry/storage/registry.ncl" in
let members = native.fields.registry.fields in
{
  record = "windows_registry_value_activity_source_roots",
  deprecated = true,
  schema = (std.record.remove "fields" base.schema) & {
    fields = (std.record.remove "registry.value" (std.record.remove "registry.path" base.schema.fields)) & {
      registry = {
        cardinality = "scalar",
        required = true,
        fields = {
          path = members.path & {required = true},
          value = members.value & {required = true},
        },
      },
    },
  },
}
