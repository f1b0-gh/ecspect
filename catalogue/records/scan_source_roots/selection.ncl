# Complete Scan, with the finite reported identity/type/schema-class selection.
let source = import "../../library/catalogue/finding-source-selections.ncl" in
fun body =>
(std.record.remove "variant" body) & {
  variant = {
    field = body.variant.field,
    cases = {
      reported = (std.record.remove "fields" body.variant.cases.reported) & {
        fields = body.variant.cases.reported.fields & {
          "event.ecspect.source_schema.classification.schema_class" = {cardinality = "scalar"},
          "ecspect.target.scan.trigger_type" = body.fields."ecspect.target.scan.trigger_type",
          "ecspect.target.scan.trigger_type_unmapped_code" = body.fields."ecspect.target.scan.trigger_type_unmapped_code",
          "ecspect.target.scan.trigger_type_label" = body.fields."ecspect.target.scan.trigger_type_label",
        }, one_of = source.scan_one_of, dependent_values = source.scan_other_label,
        variant = {field = "event.ecspect.source_schema.classification.schema_class", cases = {scan_activity = {}}},
      },
    },
  },
}
