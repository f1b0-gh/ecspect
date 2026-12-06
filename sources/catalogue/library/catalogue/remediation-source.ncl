# Complete donor with explicit reserved source roots; native roles stay qualified.
let c = import "../composition.ncl" in
let process = import "../process-source-complete.ncl" in
let common = fun class_key donor =>
  let source = donor.fields."event.ecspect.source_schema" in
  (std.record.remove "fields" donor) & {
    fields = donor.fields & {
      "event.ecspect.source_schema" | force = (std.record.remove "fields" source) & {
        required = true,
        fields = source.fields & {classification = {cardinality = "scalar", required = true,
          fields = {schema_class = {cardinality = "scalar", required = true, allowed_values = [class_key]}},
        }},
      },
      "ecspect.normalization.unmapped" | force = donor.fields."ecspect.normalization.unmapped" & {
        required = true, min_items = 1,
      },
      "event.ecspect.remediation_command.uid" | force = {cardinality = "scalar", required = true, min_length = 0},
    },
  }
in
let file_root = fun selected =>
  let prior = selected.fields.file in
  let reported_file = prior.variant.cases.source_file in
  let file_case = fun old =>
    (std.record.remove "fields" (if std.record.has_field "variant" old then std.record.remove "variant" old else old)) & {
      fields = old.fields & {
        name | force = {cardinality = "scalar", required = true, min_length = 0},
        type | force = reported_file.fields.type,
      },
      variant = reported_file.variant,
    }
  in
  (std.record.remove "fields" selected) & {fields = (std.record.remove "file" selected.fields) & {
    file = (std.record.remove "fields" (std.record.remove "variant" prior)) & {
      required = true,
      fields = (std.record.remove "ecspect.kind" prior.fields) & {
        "ecspect.kind" = prior.fields."ecspect.kind" & {
          dependent_values = [{field = "unmapped_code", equals = 99, any_of = [["label"]]}],
        },
      },
      variant = (std.record.remove "untagged" (std.record.remove "cases" prior.variant)) & {
        untagged = file_case prior.variant.untagged,
        cases = (std.record.remove "source_file" prior.variant.cases) & {
          source_file = file_case reported_file,
        },
      },
    },
  }}
in
let process_root = fun selected =>
  (std.record.remove "record_references" (std.record.remove "fields" selected)) & {
    fields = (std.record.remove "event.ecspect.process_relationships.primary_ref" selected.fields) & {
      "event.ecspect.process_relationships.primary_ref" = {cardinality = "scalar", required = true},
    },
    record_references = c.fields {
      donor = selected.record_references,
      identity = {
        remediation_process_uid_slot = process.record_references.finding_process_occurrence_uid_slot,
        remediation_process_cpid_slot = process.record_references.finding_process_occurrence_cpid_slot,
      },
    },
  }
in
let connection_root = fun selected =>
  let native_network = selected.fields.network in
  (std.record.remove "fields" selected) & {
    fields = (std.record.remove "ecspect.target.network.direction_unmapped_code" selected.fields) & {
      network | force = (std.record.remove "fields" native_network) & {
        fields = std.record.remove "direction" native_network.fields,
      },
      "network.direction" = native_network.fields.direction,
      "ecspect.target.network.direction_unmapped_code" = {cardinality = "scalar", allowed_values = [0, 4, 99]},
    },
    one_of = [["network.direction"], ["ecspect.target.network.direction_unmapped_code"]],
    dependent_values = [{field = "ecspect.target.network.direction_unmapped_code", equals = 99,
      any_of = [["ecspect.target.network.direction_label"]]}],
  }
in
{
  select = fun class_key donor =>
    let selected = common class_key donor in
    (match {
      "remediation_activity" => fun value => value,
      "file_remediation_activity" => file_root,
      "process_remediation_activity" => process_root,
      "network_remediation_activity" => connection_root,
    }) class_key selected,
}
