let base = import "../../records/unclassified/main.ncl" in
let event = import "../../events/endpoint/kernel/source-body.ncl" in
let kernel = event.fields."ecspect.target.kernel" in
{
  record = "reported_kernel_activity_source_context",
  deprecated = true,
  schema = base.schema & {
    fields."ecspect.target.kernel" = (std.record.remove "fields" kernel) & {
      cardinality = "scalar",
      required = true,
      fields = (std.record.remove "name" kernel.fields) & {
        name = kernel.fields.name & {required = true},
      },
      one_of = [["kind"], ["unmapped_type_code"]],
      dependent_values = [{field = "unmapped_type_code", equals = 99, any_of = [["type_label"]]}],
    },
  },
}
