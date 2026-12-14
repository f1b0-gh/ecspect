# Alternative complete software_info caller for the explicitly reported primary SBOM.
# Original SBOM slots do not imply any application or installed-product role.
let body = import "../../library/catalogue/discovery-bodies/software_sbom_inventory/main.ncl" in
let roots = import "../../library/catalogue/discovery-source/inventory-roots.ncl" in
let selected = roots.select "software_info" body in
let context = selected.fields."event.ecspect.sbom_source_context" in
{
  record = "software_sbom_source_roots",
  schema = (std.record.remove "fields" (std.record.remove "record_references" selected)) & {
    fields = (std.record.remove "event.ecspect.sbom_source_context"
      (std.record.remove "ecspect.target.sbom.created_at" selected.fields)) & {
      "event.ecspect.sbom_source_context" = (std.record.remove "fields" context) & {
        required = true,
        fields = context.fields & {
          uid_ref = {cardinality = "scalar"},
          format_ref = {cardinality = "scalar"},
          unmapped_format_code = {cardinality = "scalar", allowed_values = [0, 99]},
          format_label = {cardinality = "scalar", min_length = 0},
          package_ref = {cardinality = "scalar", required = true},
          component_refs = {cardinality = "array", required = true},
        },
        not_together = [["format_ref", "unmapped_format_code"]],
        dependent_values = [{field = "unmapped_format_code", equals = 99, any_of = [["format_label"]]}],
      },
      "ecspect.target.sbom.created_at" = {cardinality = "scalar", date_encoding = "epoch_millis"},
      "ecspect.target.sbom.created_time_dt_text" = {cardinality = "scalar", lexical = "ocsf_datetime"},
    },
    record_references = selected.record_references & {
      primary_sbom_source_uid = {
        source = {root = "event.ecspect.sbom_source_context", descend = [{field = "uid_ref"}]},
        target = {root = "entity.id", value_type = "string"},
      },
      primary_sbom_source_format = {
        source = {root = "event.ecspect.sbom_source_context", descend = [{field = "format_ref"}]},
        target = {root = "entity.sub_type", value_type = "string"},
      },
      primary_sbom_source_package = {
        source = {root = "event.ecspect.sbom_source_context", descend = [{field = "package_ref"}]},
        target = {root = "package", variant = "subject"},
      },
      primary_sbom_source_components = {
        source = {root = "event.ecspect.sbom_source_context", descend = [{field = "component_refs"}]},
        target = {root = "package", variant = "component"},
      },
    },
  },
}
