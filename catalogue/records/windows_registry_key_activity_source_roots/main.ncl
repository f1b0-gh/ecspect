let base = import "../../records/unclassified/main.ncl" in
let native = import "../../events/endpoint/registry/storage/registry.ncl" in
let path = native.fields.registry.fields.path in
{
  record = "windows_registry_key_activity_source_roots",
  deprecated = true,
  schema = (std.record.remove "fields" base.schema) & {
    fields = (std.record.remove "registry.path" base.schema.fields) & {
      registry = {
        cardinality = "scalar",
        required = true,
        fields.path = path & {required = true},
      },
    },
  },
}
